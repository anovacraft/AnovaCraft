// A column's editor (name, data type, measurement level, formula, value
// labels, delete) and the sheet that adds a formula column (both open the
// formula editor of FormulaEditorView.swift). Each change is
// its own step on the Undo list, as on the desktop.

import SwiftUI

struct ColumnEditor: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    let table: String
    let index: Int
    /// Called after the column changed.
    let changed: () async -> Void

    @State private var original: ColumnDetail?
    @State private var name = ""
    @State private var kind = ColumnKind.numeric
    @State private var level = ColumnLevel.continuous
    @State private var formula = ""
    @State private var labels: [LabelRow] = []
    @State private var display = DateDisplay(digits: 0, offset: 0)
    @State private var saving = false
    @State private var confirmDelete = false
    @State private var lost: Int?
    @State private var problem: String?

    struct LabelRow: Identifiable, Equatable {
        let id = UUID()
        var value: String
        var label: String
    }

    var body: some View {
        NavigationStack {
            Form {
                if original != nil {
                    Section("Name") {
                        TextField("Name", text: $name)
                            .autocorrectionDisabled()
                    }
                    Section {
                        Picker("Data type", selection: $kind) {
                            ForEach(ColumnKind.allCases) { Text($0.label).tag($0) }
                        }
                        Picker("Measurement level", selection: $level) {
                            ForEach(ColumnLevel.allCases) { l in
                                Label { Text(l.label) } icon: { LevelIcon(level: l.rawValue) }.tag(l)
                            }
                        }
                    }
                    if let shown = original?.display, kind.rawValue == original?.kind {
                        Section("Display") {
                            if kind != .date {
                                Picker("Decimal places of seconds", selection: $display.digits) {
                                    ForEach([0, 1, 2, 3, 6], id: \.self) { Text("\($0)").tag($0) }
                                }
                            }
                            if kind == .date || kind == .datetime {
                                Picker("Shown at", selection: $display.offset) {
                                    ForEach(DateDisplay.offsets, id: \.self) { Text(DateDisplay.offsetLabel($0)).tag($0) }
                                }
                                Button("Swap day and month") { Task { await swapDayMonth() } }
                                    .tint(Color.primary)
                                    .disabled(display != shown)
                            }
                        }
                    }
                    Section {
                        TextField("Formula", text: $formula, axis: .vertical)
                            .font(.body.monospaced())
                            .autocorrectionDisabled()
                            .textInputAutocapitalization(.never)
                            .lineLimit(1...6)
                        if let original, let info = library.owner(of: table)?.table(table) {
                            NavigationLink("Formula editor") {
                                FormulaEditorScreen(table: info, column: original.name, formula: formula) {
                                    await changed()
                                    await readFormula()
                                }
                            }
                        }
                        if original?.formula != nil {
                            Button("Keep values, remove formula") { formula = "" }.tint(Color.primary)
                                .disabled(formula.isEmpty)
                        }
                    } header: {
                        Text("Formula")
                    } footer: {
                        if original?.formula != nil && formula.isEmpty {
                            Text("The column keeps its current values.")
                        }
                    }
                    Section("Value labels") {
                        ForEach($labels) { $row in
                            HStack {
                                TextField("Value", text: $row.value)
                                    .autocorrectionDisabled()
                                    .textInputAutocapitalization(.never)
                                    .frame(maxWidth: 100)
                                Divider()
                                TextField("Label", text: $row.label)
                            }
                        }
                        .onDelete { labels.remove(atOffsets: $0) }
                        Button {
                            labels.append(LabelRow(value: "", label: ""))
                        } label: {
                            RowLabel("Add label", icon: "plus", size: 18)
                        }
                    }
                    Section {
                        Button("Delete column", role: .destructive) { confirmDelete = true }
                    } footer: {
                        if let used = original?.usedBy, !used.isEmpty {
                            Text("Used by \(used.joined(separator: ", ")).")
                        }
                    }
                } else {
                    ProgressView()
                }
            }
            .navigationTitle(original?.name ?? "Column")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { Task { await save() } }
                        .disabled(original == nil || saving || name.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
            .confirmationDialog("Delete column \(original?.name ?? "")?", isPresented: $confirmDelete,
                                titleVisibility: .visible) {
                Button("Delete column", role: .destructive) { Task { await delete() } }
            }
            .alert(lostMessage, isPresented: Binding(get: { lost != nil }, set: { if !$0 { lost = nil; dismiss() } })) {
                Button("Undo") {
                    Task {
                        _ = try? await DataEditing.run("undo", table: table)
                        await changed()
                        dismiss()
                    }
                }
                Button("Keep", role: .cancel) { dismiss() }
            }
            .task { if original == nil { await load() } }
            .alert("Something went wrong", isPresented: Binding(get: { problem != nil }, set: { if !$0 { problem = nil } })) {
                Button("OK", role: .cancel) {}
            } message: {
                Text(problem ?? "")
            }
        }
    }

    private var lostMessage: String {
        let n = lost ?? 0
        return "\(n) value\(n == 1 ? "" : "s") could not be converted and \(n == 1 ? "is" : "are") now missing."
    }

    private func load() async {
        do {
            let c = try await DataEditing.column(table: table, index: index)
            original = c
            name = c.name
            kind = ColumnKind(rawValue: c.kind) ?? .numeric
            level = ColumnLevel(rawValue: c.level) ?? .continuous
            formula = c.formula ?? ""
            display = c.display ?? DateDisplay(digits: 0, offset: 0)
            labels = c.labels.sorted { $0.key.localizedStandardCompare($1.key) == .orderedAscending }
                .map { LabelRow(value: $0.key, label: $0.value) }
        } catch {
            library.failure = error.localizedDescription
            dismiss()
        }
    }

    /// After the formula editor set the formula: take it over, and the type
    /// it gave the column, leaving the rest as typed here.
    private func readFormula() async {
        guard let before = original, let c = try? await DataEditing.column(table: table, index: index) else { return }
        if kind.rawValue == before.kind { kind = ColumnKind(rawValue: c.kind) ?? kind }
        if level.rawValue == before.level { level = ColumnLevel(rawValue: c.level) ?? level }
        if before.display == nil, let d = c.display { display = d }
        formula = c.formula ?? ""
        original = c
    }

    /// Apply each setting that changed, in order; stop at the first the
    /// engine refuses (the ones before it stay applied and can be undone).
    private func save() async {
        guard let original else { return }
        saving = true
        defer { saving = false }
        var converted = 0
        do {
            let newName = name.trimmingCharacters(in: .whitespaces)
            if newName != original.name {
                try await DataEditing.run("rename_column", table: table, ["column": index, "name": newName])
            }
            let newFormula = formula.trimmingCharacters(in: .whitespacesAndNewlines)
            if newFormula != (original.formula ?? "") {
                if newFormula.isEmpty {
                    try await DataEditing.run("set_formula", table: table, ["column": index, "formula": NSNull()])
                } else {
                    try await DataEditing.run("set_formula", table: table, ["column": index, "formula": newFormula])
                }
            }
            let current = try await DataEditing.column(table: table, index: index)
            if kind.rawValue != current.kind {
                let r = try await DataEditing.run("set_type", table: table, ["column": index, "kind": kind.rawValue])
                converted = r.lost ?? 0
            }
            if let shown = current.display, kind.rawValue == current.kind, display != shown {
                try await DataEditing.run("date_display", table: table,
                                          ["column": index, "digits": display.digits, "offset": display.offset])
            }
            if level.rawValue != current.level {
                try await DataEditing.run("set_level", table: table, ["column": index, "level": level.rawValue])
            }
            var map: [String: String] = [:]
            for row in labels {
                let v = row.value.trimmingCharacters(in: .whitespaces)
                let l = row.label.trimmingCharacters(in: .whitespaces)
                if !v.isEmpty && !l.isEmpty { map[v] = l }
            }
            if map != current.labels {
                try await DataEditing.run("set_value_labels", table: table, ["column": index, "labels": map])
            }
        } catch {
            problem = error.localizedDescription
            await changed()
            return
        }
        await changed()
        if converted > 0 { lost = converted } else { dismiss() }
    }

    /// Read the column's dates the other way round (day first ↔ month first).
    private func swapDayMonth() async {
        do {
            let r: GridReply = try await DataEditing.grid("swap_day_month", table: table, ["column": index])
            await changed()
            if let n = r.lost, n > 0 { lost = n } else { await load() }
        } catch {
            problem = error.localizedDescription
        }
    }

    private func delete() async {
        do {
            try await DataEditing.run("delete_column", table: table, ["column": index])
            await changed()
            dismiss()
        } catch {
            problem = error.localizedDescription
        }
    }
}

/// A new column computed by a formula, in the formula editor.
struct FormulaColumnEditor: View {
    @EnvironmentObject private var library: Library
    let table: String
    let columns: [String]
    /// Where the new column goes.
    var at: Int?
    let changed: () async -> Void

    var body: some View {
        NavigationStack {
            if let info = library.owner(of: table)?.table(table) {
                FormulaEditorScreen(table: info, column: nil, at: at, changed: changed)
            } else {
                Gone()
            }
        }
    }
}
