// The formula editor: give a column (or a new one) a formula computed per
// row. Column and function browsers insert at the cursor, the first rows
// preview the result as you type, errors are marked at their place, and the
// formula is set out as mathematics under the text. The stored type can be
// the result's own, numbers, text or a date or time type.

import SwiftUI

struct FormulaFunction: Decodable, Hashable {
    let category: String
    let template: String
    let help: String
}

struct FormulaFunctionList: Decodable { let functions: [FormulaFunction] }

struct FormulaPreview: Decodable {
    struct Problem: Decodable { let message: String; let line: Int?; let column: Int? }
    struct Row: Decodable, Hashable { let row: Int; let cells: [String]; let value: String; let failure: String? }
    let error: Problem?
    let columns: [String]?
    let rows: [Row]?
    let math: [MathPiece]?
}

/// One piece of a typeset formula.
indirect enum MathPiece: Decodable, Hashable {
    case text(String)
    case sub([MathPiece])
    case sup([MathPiece])
    case frac([MathPiece], [MathPiece])
    case root([MathPiece])

    private enum Keys: String, CodingKey { case text, sub, sup, frac, root }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: Keys.self)
        if let t = try c.decodeIfPresent(String.self, forKey: .text) { self = .text(t) }
        else if let s = try c.decodeIfPresent([MathPiece].self, forKey: .sub) { self = .sub(s) }
        else if let s = try c.decodeIfPresent([MathPiece].self, forKey: .sup) { self = .sup(s) }
        else if let f = try c.decodeIfPresent([[MathPiece]].self, forKey: .frac), f.count == 2 { self = .frac(f[0], f[1]) }
        else { self = .root(try c.decode([MathPiece].self, forKey: .root)) }
    }
}

/// A typeset formula: fractions stacked over a rule, scripts raised and
/// lowered, roots under a radical sign.
struct MathView: View {
    let pieces: [MathPiece]
    var size: CGFloat = 17

    var body: some View {
        HStack(alignment: .center, spacing: 0) {
            ForEach(Array(pieces.enumerated()), id: \.offset) { _, piece in pieceView(piece) }
        }
    }

    @ViewBuilder private func pieceView(_ piece: MathPiece) -> some View {
        switch piece {
        case .text(let t):
            Text(t).font(.system(size: size, design: .serif)).italic(t.count == 1 && t.first!.isLetter)
        case .sub(let inner):
            MathView(pieces: inner, size: size * 0.7).offset(y: size * 0.3)
        case .sup(let inner):
            MathView(pieces: inner, size: size * 0.7).offset(y: -size * 0.45)
        case .frac(let top, let bottom):
            VStack(spacing: 2) {
                MathView(pieces: top, size: size * 0.85)
                Rectangle().frame(height: 1)
                MathView(pieces: bottom, size: size * 0.85)
            }
            .fixedSize()
            .padding(.horizontal, 2)
        case .root(let inner):
            HStack(spacing: 0) {
                Text("√").font(.system(size: size * 1.2, design: .serif))
                MathView(pieces: inner, size: size)
                    .padding(.top, 3)
                    .overlay(alignment: .top) { Rectangle().frame(height: 1) }
            }
            .fixedSize()
        }
    }
}

struct FormulaEditorScreen: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    let table: TableInfo
    /// The column given a formula; nil for a new column.
    let column: String?
    @State private var name = ""
    @State private var formula = ""
    @State private var type = ""
    @StateObject private var control = CodeEditorControl()
    @State private var preview: FormulaPreview?
    @State private var functions: [FormulaFunction] = []
    @State private var browsing: Browser?
    @State private var applying = false

    enum Browser: Int, Identifiable { case columns, functions; var id: Int { rawValue } }

    static let types: [(String, String)] = [
        ("", "Type of the result"), ("numeric", "Numbers"), ("text", "Text"), ("date", "Date"),
        ("datetime", "Date and time"), ("time", "Time of day"), ("duration", "Duration"),
    ]

    /// Called after the formula was set.
    let changed: (() async -> Void)?
    /// Where a new column goes (nil: after the last one).
    let at: Int?

    init(table: TableInfo, column: String?, formula: String = "", at: Int? = nil,
         changed: (() async -> Void)? = nil) {
        self.table = table
        self.changed = changed
        self.at = at
        self.column = column
        _formula = State(initialValue: formula)
        _name = State(initialValue: column ?? FormulaEditorScreen.freeName(table))
    }

    static func freeName(_ table: TableInfo) -> String {
        let names = Set(table.columns.map(\.name))
        var name = "Formula"
        var n = 2
        while names.contains(name) { name = "Formula \(n)"; n += 1 }
        return name
    }

    var body: some View {
        Form {
            if column == nil {
                Section("Column") {
                    TextField("Name", text: $name)
                }
            }
            Section {
                CodeEditor(text: $formula, control: control, errorLine: preview?.error?.line,
                           functions: [], columns: table.columns.map(\.name), lineNumbers: false,
                           fitsText: true, accessibilityName: "Formula")
                    .frame(minHeight: 60)
                HStack {
                    Button { browsing = .columns } label: { RowLabel("Columns", icon: "table", size: 16) }
                    Spacer()
                    Button { browsing = .functions } label: { RowLabel("Functions", icon: "sigma", size: 16) }
                }
                .buttonStyle(.borderless)
            } header: {
                Text("Formula")
            } footer: {
                if let e = preview?.error {
                    Text((e.line.map { "Line \($0), column \(e.column ?? 1): " } ?? "") + e.message)
                        .foregroundStyle(.red)
                }
            }
            if let math = preview?.math, !math.isEmpty {
                Section("Reads as") {
                    ScrollView(.horizontal, showsIndicators: false) { MathView(pieces: math).padding(.vertical, 6) }
                        .accessibilityLabel(formula)
                }
            }
            if let rows = preview?.rows, !rows.isEmpty {
                Section("Preview") {
                    OutputTable(columns: ["Row"] + (preview?.columns ?? []) + [name.isEmpty ? "Result" : name],
                                rows: rows.map { [String($0.row)] + $0.cells + [$0.failure == nil ? $0.value : "⚠ \($0.failure!)"] })
                }
            }
            Section {
                Picker("Store as", selection: $type) {
                    ForEach(Self.types, id: \.0) { key, label in Text(label).tag(key) }
                }
            }
        }
        .navigationTitle(column.map { "Formula of \($0)" } ?? "New formula column")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            ToolbarItem(placement: .confirmationAction) {
                Button(column == nil ? "Add" : "Set") { apply() }
                    .disabled(applying || formula.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
                              || name.trimmingCharacters(in: .whitespaces).isEmpty || preview?.error != nil)
            }
        }
        .task(id: formula) {
            try? await Task.sleep(nanoseconds: 150_000_000)
            // Typed on: the next task asks instead.
            guard !Task.isCancelled else { return }
            var args: [String: Any] = ["table": table.id, "formula": formula]
            if let column { args["column"] = column }
            let answer: FormulaPreview? = try? await Engine.call("formula_preview", args)
            if !Task.isCancelled { preview = answer }
        }
        .task {
            if functions.isEmpty, let list: FormulaFunctionList = try? await Engine.call("formula_functions") {
                functions = list.functions
            }
        }
        .sheet(item: $browsing) { which in
            NavigationStack {
                Group {
                    if which == .columns {
                        ColumnBrowser(table: table, except: column) { insert($0); browsing = nil }
                    } else {
                        FunctionBrowser(functions: functions) { insert($0); browsing = nil }
                    }
                }
                .toolbar { ToolbarItem(placement: .cancellationAction) { Button("Cancel") { browsing = nil } } }
            }
        }
    }

    private func insert(_ text: String) {
        if control.selection.text.isEmpty && formula.isEmpty {
            formula = text
        } else {
            control.insert(text)
        }
    }

    private func apply() {
        applying = true
        var args: [String: Any] = ["formula": formula.trimmingCharacters(in: .whitespacesAndNewlines)]
        if let column, let index = table.columns.firstIndex(where: { $0.name == column }) {
            args["column"] = index
        } else {
            args["name"] = name.trimmingCharacters(in: .whitespaces)
            args["at"] = at ?? table.columns.count
        }
        if !type.isEmpty { args["kind"] = type }
        Task {
            defer { applying = false }
            do {
                _ = try await DataEditing.run("set_formula", table: table.id, args)
                await library.owner(of: table.id)?.refresh(table.id)
                await changed?()
                dismiss()
            } catch {
                library.failure = error.localizedDescription
            }
        }
    }
}

/// Columns to insert, searchable; a name that is not a plain identifier is
/// inserted as `col("…")`.
struct ColumnBrowser: View {
    let table: TableInfo
    let except: String?
    let pick: (String) -> Void
    @State private var search = ""

    var body: some View {
        List(table.columns.filter { $0.name != except && (search.isEmpty || $0.name.localizedCaseInsensitiveContains(search)) }, id: \.name) { c in
            Button { pick(DataEditing.reference(to: c.name)) } label: {
                HStack { LevelIcon(level: c.level); Text(c.name) }
            }
            .foregroundStyle(Color.primary)
        }
        .searchable(text: $search)
        .navigationTitle("Columns")
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// The formula library by category, searchable, with what each does.
struct FunctionBrowser: View {
    let functions: [FormulaFunction]
    let pick: (String) -> Void
    @State private var search = ""

    private var shown: [FormulaFunction] {
        search.isEmpty ? functions : functions.filter {
            $0.template.localizedCaseInsensitiveContains(search) || $0.help.localizedCaseInsensitiveContains(search)
        }
    }

    private var categories: [String] {
        var seen: [String] = []
        for f in shown where !seen.contains(f.category) { seen.append(f.category) }
        return seen
    }

    var body: some View {
        List {
            ForEach(categories, id: \.self) { category in
                Section(category) {
                    ForEach(shown.filter { $0.category == category }, id: \.self) { f in
                        Button { pick(f.template) } label: {
                            VStack(alignment: .leading, spacing: 2) {
                                Text(f.template).font(.system(.callout, design: .monospaced))
                                Text(f.help).font(.footnote).foregroundStyle(Color.secondary)
                            }
                        }
                        .foregroundStyle(Color.primary)
                    }
                }
            }
        }
        .searchable(text: $search)
        .navigationTitle("Functions")
        .navigationBarTitleDisplayMode(.inline)
    }
}
