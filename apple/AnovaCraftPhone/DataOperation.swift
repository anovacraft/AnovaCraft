// One table operation of the Data menu as a native form: its settings drawn
// from the engine's description, the other tables a merge takes, a preview
// of the result's first rows, and the button that makes it.

import SwiftUI

struct DataOperationView: View {
    @EnvironmentObject private var library: Library
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    let form: AnalysisForm
    let done: (DataRun) -> Void
    @State private var values: [String: JSONValue] = [:]
    @State private var others: [String] = []
    @State private var keys: [KeyPair] = [KeyPair()]
    @State private var joinKind = "inner"
    @State private var relationship = "any"
    @State private var preview: DataPreview?
    @State private var previewing = false
    @State private var running = false
    @State private var failure: String?

    private var isJoin: Bool { form.analysis == "join" }
    private var isCombine: Bool { form.analysis == "combine-rows" }
    /// Every other open table, with the document it belongs to.
    private var candidates: [(OpenDocument, TableInfo)] { library.allTables.filter { $0.1.id != table.id } }
    private var joined: TableInfo? { others.first.flatMap { id in candidates.first { $0.1.id == id }?.1 } }

    var body: some View {
        Form {
            if isCombine { combineTables }
            if isJoin { joinSettings }
            FieldSections(fields: form.fields, table: table, values: $values)
            if let failure {
                Section { Text(failure).foregroundStyle(.red) }
            }
            previewSection
            Section {
                Button {
                    Task { await run() }
                } label: {
                    HStack {
                        Spacer()
                        if running { ProgressView() } else { Text(actionTitle).fontWeight(.semibold) }
                        Spacer()
                    }
                }
                .tint(Color.primary)
                .disabled(running || !ready)
            }
        }
        .navigationTitle(form.title)
        .navigationBarTitleDisplayMode(.inline)
        .modifier(SharedKeys(fields: form.fields, values: $values))
        .modifier(StartFromSelection(table: table.id, form: form.analysis, values: $values))
        .onAppear {
            for f in form.fields where values[f.key] == nil && shows(f, in: values, among: form.fields) {
                values[f.key] = f.start
            }
        }
        .onChange(of: values) { _ in preview = nil }
        .onChange(of: others) { _ in preview = nil }
        .onChange(of: keys) { _ in preview = nil }
    }

    private var actionTitle: String {
        let inPlace = ["sort", "remove-duplicates"].contains(form.analysis) && values["new_table"] != .bool(true)
        switch form.analysis {
        case "rank-column", "random-column": return "Add column"
        case "sort" where inPlace: return "Sort"
        case "remove-duplicates" where inPlace: return "Remove duplicates"
        default: return "Make table"
        }
    }

    /// Every shown required field has a value, and a merge has its tables.
    private var ready: Bool {
        let filled = form.fields.allSatisfy { f in
            !f.required || !shows(f, in: values, among: form.fields) || !(values[f.key] ?? .null).isEmpty
        }
        if isJoin { return filled && others.count == 1 && keys.allSatisfy(\.complete) }
        if isCombine { return filled && !others.isEmpty }
        return filled
    }

    // MARK: Merges

    private var combineTables: some View {
        Section {
            ForEach(candidates, id: \.1.id) { d, t in
                Button {
                    if let i = others.firstIndex(of: t.id) { others.remove(at: i) } else { others.append(t.id) }
                } label: {
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(t.name).foregroundStyle(Color.primary)
                            Text("\(d.name) · \(t.rows) rows").font(.subheadline).foregroundStyle(Color.secondary)
                        }
                        Spacer()
                        if others.contains(t.id) { Icon(name: "check", size: 18).foregroundStyle(Palette.accent) }
                    }
                }
                .accessibilityAddTraits(others.contains(t.id) ? .isSelected : [])
            }
        } header: {
            Text("Append the rows of")
        }
    }

    private var joinSettings: some View {
        Group {
            Section {
                Picker("Join with", selection: Binding(get: { others.first ?? "" }, set: { id in
                    others = id.isEmpty ? [] : [id]
                    keys = [KeyPair()]
                })) {
                    Text("Choose").tag("")
                    ForEach(candidates, id: \.1.id) { d, t in Text("\(t.name) (\(d.name))").tag(t.id) }
                }
                .pickerStyle(.navigationLink)
            }
            if let other = joined {
                Section {
                    ForEach($keys) { $pair in
                        Picker(table.name, selection: $pair.left) {
                            Text("Choose").tag("")
                            ForEach(table.columns, id: \.name) { Text($0.name).tag($0.name) }
                        }
                        .pickerStyle(.navigationLink)
                        Picker(other.name, selection: $pair.right) {
                            Text("Choose").tag("")
                            ForEach(other.columns, id: \.name) { Text($0.name).tag($0.name) }
                        }
                        .pickerStyle(.navigationLink)
                    }
                    .onDelete { if keys.count > 1 { keys.remove(atOffsets: $0) } }
                    Button("Add a key pair") { keys.append(KeyPair()) }.tint(Color.primary)
                } header: {
                    Text("Match rows on")
                }
                Section {
                    Picker("Keep", selection: $joinKind) {
                        Text("Matched rows only").tag("inner")
                        Text("Every row of “\(table.name)”").tag("left")
                        Text("Every row of “\(other.name)”").tag("right")
                        Text("Every row of both").tag("full")
                    }
                    Picker("Check that keys are", selection: $relationship) {
                        Text("Any").tag("any")
                        Text("Many to one").tag("many-to-one")
                        Text("One to one").tag("one-to-one")
                    }
                }
            }
        }
    }

    // MARK: Preview and run

    private var previewSection: some View {
        Section {
            if let preview {
                Text(preview.message).font(.subheadline)
                PreviewGrid(preview: preview)
            } else {
                Button {
                    Task { await showPreview() }
                } label: {
                    if previewing { ProgressView() } else { Text("Preview") }
                }
                .tint(Color.primary)
                .disabled(previewing || !ready)
            }
        } header: {
            Text("Preview")
        }
    }

    private var arguments: [String: Any] {
        var v: [String: Any] = nested(form.fields, values)
        if isJoin {
            v["keys"] = keys.map { [$0.left, $0.right] }
            v["kind"] = joinKind
            v["relationship"] = relationship
        }
        return ["table": table.id, "operation": form.analysis, "values": v, "others": others]
    }

    private func showPreview() async {
        previewing = true
        defer { previewing = false }
        do {
            preview = try await Engine.call("preview_data", arguments)
            failure = nil
        } catch {
            failure = error.localizedDescription
        }
    }

    private func run() async {
        running = true
        defer { running = false }
        do {
            let result: DataRun = try await Engine.call("run_data", arguments)
            failure = nil
            done(result)
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// A pair of key columns of a join, one from each table.
struct KeyPair: Identifiable, Hashable {
    let id = UUID()
    var left = ""
    var right = ""
    var complete: Bool { !left.isEmpty && !right.isEmpty }
}

/// The first rows of a result, scrolling sideways.
struct PreviewGrid: View {
    let preview: DataPreview

    var body: some View {
        ScrollView(.horizontal) {
            Grid(alignment: .leading, horizontalSpacing: 14, verticalSpacing: 4) {
                GridRow {
                    ForEach(Array(preview.columns.enumerated()), id: \.offset) { _, c in
                        Text(c).font(.caption.weight(.semibold)).lineLimit(1)
                    }
                }
                ForEach(Array(preview.rows.enumerated()), id: \.offset) { _, row in
                    GridRow {
                        ForEach(Array(row.enumerated()), id: \.offset) { _, cell in
                            Text(cell).font(.caption.monospacedDigit()).lineLimit(1)
                        }
                    }
                }
            }
            .padding(.vertical, 4)
        }
        if preview.total_rows > preview.rows.count {
            Text("First \(preview.rows.count) of \(preview.total_rows) rows").font(.caption).foregroundStyle(Color.secondary)
        }
    }
}
