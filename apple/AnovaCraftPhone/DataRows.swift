// Data menu screens that work on a table's values and rows: Recode values,
// Select rows where (conditions or a formula), and Colour and marker by
// column with its key.

import SwiftUI

// MARK: - Recode

struct ValueCount: Decodable, Hashable { let text: String; let count: Int }
struct ValueCounts: Decodable { let values: [ValueCount] }

/// Give each distinct value of a column a new one, in place or into a new
/// column, as the desktop's Recode dialog does.
struct RecodeView: View {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    let done: (DataRun) -> Void
    @State private var column = ""
    @State private var values: [ValueCount] = []
    @State private var new: [String: String] = [:]
    @State private var inPlace = false
    @State private var newName = ""
    @State private var running = false
    @State private var failure: String?

    var body: some View {
        Form {
            Section {
                Picker("Column", selection: $column) {
                    Text("Choose").tag("")
                    ForEach(table.columns, id: \.name) { Text($0.name).tag($0.name) }
                }
                .pickerStyle(.navigationLink)
            }
            if !values.isEmpty {
                Section {
                    ForEach(values, id: \.self) { v in
                        HStack {
                            VStack(alignment: .leading, spacing: 2) {
                                Text(v.text.isEmpty ? "(missing)" : v.text.replacingOccurrences(of: " ", with: "·"))
                                    .italic(v.text.isEmpty)
                                    .foregroundStyle(v.text.isEmpty ? .secondary : .primary)
                                Text("\(v.count) rows").font(.caption).foregroundStyle(Color.secondary)
                            }
                            Spacer()
                            TextField("New value", text: Binding(get: { new[v.text] ?? v.text }, set: { new[v.text] = $0 }))
                                .multilineTextAlignment(.trailing)
                                .frame(maxWidth: 170)
                                .accessibilityLabel("New value for \(v.text.isEmpty ? "missing" : v.text)")
                        }
                    }
                } header: {
                    Text("New values")
                } footer: {
                    Text("Values given the same new value are merged; a blank new value makes them missing.")
                }
                Section {
                    Menu("Change all new values") {
                        Button("Trim spaces") { transform { $0.split(whereSeparator: \.isWhitespace).joined(separator: " ") } }
                        Button("lower case") { transform { $0.lowercased() } }
                        Button("UPPER CASE") { transform { $0.uppercased() } }
                        Button("Title Case") { transform(titleCase) }
                        Button("Reset") { new = [:] }
                    }
                }
                Section {
                    Toggle("Replace the values in place", isOn: $inPlace)
                    if !inPlace {
                        TextField("New column name", text: $newName)
                    }
                }
            }
            if let failure {
                Section { Text(failure).foregroundStyle(.red) }
            }
            Section {
                Button {
                    Task { await run() }
                } label: {
                    HStack {
                        Spacer()
                        if running { ProgressView() } else { Text("Recode").fontWeight(.semibold) }
                        Spacer()
                    }
                }
                .tint(Color.primary)
                .disabled(running || column.isEmpty || (!inPlace && newName.trimmingCharacters(in: .whitespaces).isEmpty))
            }
        }
        .navigationTitle("Recode values")
        .navigationBarTitleDisplayMode(.inline)
        .onChange(of: column) { c in Task { await load(c) } }
    }

    private func transform(_ f: (String) -> String) {
        for v in values { new[v.text] = f(new[v.text] ?? v.text) }
    }

    private func titleCase(_ text: String) -> String {
        var out = ""
        var start = true
        for c in text {
            if c.isLetter || c.isNumber {
                out += start ? c.uppercased() : c.lowercased()
                start = false
            } else {
                out.append(c)
                start = true
            }
        }
        return out
    }

    private func load(_ c: String) async {
        new = [:]
        values = []
        guard !c.isEmpty else { return }
        newName = "\(c) recoded"
        do {
            let list: ValueCounts = try await Engine.call("distinct_values", ["table": table.id, "column": c])
            values = list.values
        } catch {
            failure = error.localizedDescription
        }
    }

    private func run() async {
        running = true
        defer { running = false }
        var map: [String: String] = [:]
        for v in values { if let n = new[v.text], n != v.text { map[v.text] = n } }
        var args: [String: Any] = ["table": table.id, "column": column, "map": map]
        if !inPlace { args["to"] = newName }
        do {
            let result: DataRun = try await Engine.call("recode", args)
            failure = nil
            done(result)
            await load(column)
        } catch {
            failure = error.localizedDescription
        }
    }
}

// MARK: - Select rows where

/// Select the rows meeting conditions on columns, or where a formula is
/// true, replacing, adding to or taking from the selection.
struct SelectWhereView: View {
    let table: TableInfo
    @ObservedObject var rows: TableRows
    @StateObject private var operations = DataOperations.shared
    @State private var values: [String: JSONValue] = [:]
    @State private var byFormula = false
    @State private var formula = ""
    @State private var mode = "replace"
    @State private var failure: String?
    @State private var chosen: Int?

    /// The condition rows of Subset and sample, so both read alike.
    private var conditionField: FieldSpec? {
        operations.form("subset")?.fields.first { $0.key == "conditions" }
    }

    var body: some View {
        Form {
            Section {
                Picker("Choose rows by", selection: $byFormula) {
                    Text("Conditions").tag(false)
                    Text("Formula").tag(true)
                }
                .pickerStyle(.segmented)
                if byFormula {
                    TextField("Height > 10 && Group == \"A\"", text: $formula, axis: .vertical)
                        .font(.body.monospaced())
                        .autocorrectionDisabled()
                        .textInputAutocapitalization(.never)
                } else if let f = conditionField {
                    FieldRow(field: f, table: table, values: $values)
                }
                Picker("Selection", selection: $mode) {
                    Text("Replace").tag("replace")
                    Text("Add to").tag("extend")
                    Text("Take from").tag("subtract")
                }
            }
            if let failure {
                Section { Text(failure).foregroundStyle(.red) }
            }
            if let chosen {
                Section { Text("\(chosen) rows selected") }
            }
            Section {
                Button {
                    Task { await select() }
                } label: {
                    HStack { Spacer(); Text("Select").fontWeight(.semibold); Spacer() }
                }
                .tint(Color.primary)
                .disabled(byFormula ? formula.trimmingCharacters(in: .whitespaces).isEmpty
                          : (values["conditions"] ?? .null).isEmpty)
            }
        }
        .navigationTitle("Select rows where")
        .navigationBarTitleDisplayMode(.inline)
        .task { await operations.load() }
    }

    private func select() async {
        var args: [String: Any] = ["table": table.id, "action": "select_where", "mode": mode]
        if byFormula {
            args["formula"] = formula
        } else if let f = conditionField {
            args["conditions"] = nested([f], values)["conditions"] ?? []
        }
        do {
            try await rowCommand("row_action", args, rows: rows)
            chosen = rows.selected.count
            failure = nil
        } catch {
            failure = error.localizedDescription
        }
    }
}

// MARK: - Colour and marker by column

struct RowStyleKey: Decodable {
    struct Level: Decodable, Hashable { let name: String; let color: String; let marker: String }
    let levels: [Level]?
    let min: Double?
    let max: Double?
    let colors: [String]?
}

struct RowStyles: Decodable {
    let column: String?
    let key: RowStyleKey?
}

/// Give every row a colour, and for a categorical column a marker, from its
/// value in a column; plots without a grouping of their own draw them.
struct ColorByView: View {
    let table: TableInfo
    @ObservedObject var rows: TableRows
    @State private var styles: RowStyles?
    @State private var failure: String?

    var body: some View {
        Form {
            Section {
                Picker("Column", selection: Binding(get: { styles?.column ?? "" }, set: { c in
                    Task { await act(c.isEmpty ? "clear_styles" : "color_by", column: c) }
                })) {
                    Text("None").tag("")
                    ForEach(table.columns, id: \.name) { c in Text(c.name).tag(c.name) }
                }
                .pickerStyle(.navigationLink)
            }
            if let key = styles?.key {
                Section("Key") {
                    if let levels = key.levels {
                        ForEach(levels, id: \.self) { l in
                            HStack(spacing: 12) {
                                MarkerSwatch(color: Color(hex: l.color), marker: l.marker)
                                Text(l.name)
                            }
                            .accessibilityElement(children: .combine)
                            .accessibilityLabel("\(l.name): \(l.marker)")
                        }
                    } else if let lo = key.min, let hi = key.max, let colors = key.colors {
                        HStack {
                            Text(FieldSpec.format(lo)).font(.caption.monospacedDigit())
                            LinearGradient(colors: colors.map { Color(hex: $0) }, startPoint: .leading, endPoint: .trailing)
                                .frame(height: 12)
                                .clipShape(Capsule())
                            Text(FieldSpec.format(hi)).font(.caption.monospacedDigit())
                        }
                        .accessibilityLabel("Colour ramp from \(FieldSpec.format(lo)) to \(FieldSpec.format(hi))")
                    }
                }
                Section {
                    Button("Clear row colours and markers", role: .destructive) {
                        Task { await act("clear_styles", column: "") }
                    }
                }
            }
            if let failure {
                Section { Text(failure).foregroundStyle(.red) }
            }
        }
        .navigationTitle("Colour and marker")
        .navigationBarTitleDisplayMode(.inline)
        .task { await load() }
    }

    private func load() async {
        styles = try? await Engine.call("row_styles", ["table": table.id])
    }

    private func act(_ action: String, column: String) async {
        do {
            try await rowCommand("row_action", ["table": table.id, "action": action, "column": column], rows: rows)
            failure = nil
            await load()
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// A row marker's shape in its colour, as the key of row styles shows it.
struct MarkerSwatch: View {
    let color: Color
    let marker: String

    var body: some View {
        Canvas { ctx, size in
            let r = min(size.width, size.height) / 2 - 1
            let c = CGPoint(x: size.width / 2, y: size.height / 2)
            var p = Path()
            switch marker {
            case "square":
                p.addRect(CGRect(x: c.x - r * 0.85, y: c.y - r * 0.85, width: r * 1.7, height: r * 1.7))
                ctx.fill(p, with: .color(color))
            case "diamond":
                p.move(to: CGPoint(x: c.x, y: c.y - r)); p.addLine(to: CGPoint(x: c.x + r, y: c.y))
                p.addLine(to: CGPoint(x: c.x, y: c.y + r)); p.addLine(to: CGPoint(x: c.x - r, y: c.y)); p.closeSubpath()
                ctx.fill(p, with: .color(color))
            case "triangle", "down triangle":
                let s: CGFloat = marker == "triangle" ? 1 : -1
                p.move(to: CGPoint(x: c.x, y: c.y - s * r)); p.addLine(to: CGPoint(x: c.x + r, y: c.y + s * r * 0.8))
                p.addLine(to: CGPoint(x: c.x - r, y: c.y + s * r * 0.8)); p.closeSubpath()
                ctx.fill(p, with: .color(color))
            case "plus", "cross", "asterisk":
                var lines: [CGFloat] = []
                if marker != "cross" { lines += [0, .pi / 2] }
                if marker != "plus" { lines += [.pi / 4, 3 * .pi / 4] }
                for a in lines {
                    p.move(to: CGPoint(x: c.x - r * cos(a), y: c.y - r * sin(a)))
                    p.addLine(to: CGPoint(x: c.x + r * cos(a), y: c.y + r * sin(a)))
                }
                ctx.stroke(p, with: .color(color), lineWidth: 2)
            default:
                p.addEllipse(in: CGRect(x: c.x - r, y: c.y - r, width: 2 * r, height: 2 * r))
                ctx.fill(p, with: .color(color))
            }
        }
        .frame(width: 16, height: 16)
        .accessibilityHidden(true)
    }
}

extension Color {
    /// A colour from `#rrggbb`.
    init(hex: String) {
        let digits = hex.trimmingCharacters(in: CharacterSet(charactersIn: "#"))
        let v = UInt32(digits, radix: 16) ?? 0
        self.init(red: Double((v >> 16) & 0xff) / 255, green: Double((v >> 8) & 0xff) / 255, blue: Double(v & 0xff) / 255)
    }
}

// MARK: - Value labels

struct ColumnLabels: Decodable { let labels: [String: String] }

/// Name what a column's stored values stand for (1 = Treatment); reports,
/// plots and keys show the names. Saved through the data editor's command,
/// so Undo takes it back.
struct ValueLabelsView: View {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    @State private var column = ""
    @State private var values: [ValueCount] = []
    @State private var labels: [String: String] = [:]
    @State private var saved: [String: String] = [:]
    @State private var failure: String?

    var body: some View {
        Form {
            Section {
                Picker("Column", selection: $column) {
                    Text("Choose").tag("")
                    ForEach(table.columns, id: \.name) { Text($0.name).tag($0.name) }
                }
                .pickerStyle(.navigationLink)
            }
            if !values.isEmpty {
                Section("Labels") {
                    ForEach(values.filter { !$0.text.isEmpty }, id: \.self) { v in
                        HStack {
                            Text(v.text).font(.body.monospacedDigit())
                            Spacer()
                            TextField("Label", text: Binding(get: { labels[v.text] ?? "" }, set: { labels[v.text] = $0 }))
                                .multilineTextAlignment(.trailing)
                                .frame(maxWidth: 190)
                                .accessibilityLabel("Label for \(v.text)")
                        }
                    }
                }
                Section {
                    Button("Save labels") { Task { await save() } }.tint(Color.primary)
                        .disabled(labels.filter { !$0.value.isEmpty } == saved)
                    Button("Remove all labels", role: .destructive) {
                        labels = [:]
                        Task { await save() }
                    }
                    .disabled(saved.isEmpty)
                }
            }
            if let failure {
                Section { Text(failure).foregroundStyle(.red) }
            }
        }
        .navigationTitle("Value labels")
        .navigationBarTitleDisplayMode(.inline)
        .onChange(of: column) { c in Task { await load(c) } }
    }

    private func load(_ c: String) async {
        values = []
        labels = [:]
        saved = [:]
        guard !c.isEmpty else { return }
        do {
            let list: ValueCounts = try await Engine.call("distinct_values", ["table": table.id, "column": c])
            let index = table.columns.firstIndex { $0.name == c } ?? 0
            let current: ColumnLabels = try await Engine.call("column", ["table": table.id, "column": index])
            values = list.values
            labels = current.labels
            saved = current.labels
        } catch {
            failure = error.localizedDescription
        }
    }

    private func save() async {
        do {
            let kept = labels.filter { !$0.value.trimmingCharacters(in: .whitespaces).isEmpty }
            let index = table.columns.firstIndex { $0.name == column } ?? 0
            try await Engine.run("set_value_labels", ["table": table.id, "column": index, "labels": kept])
            saved = kept
            failure = nil
            await doc.refresh(table.id)
        } catch {
            failure = error.localizedDescription
        }
    }
}
