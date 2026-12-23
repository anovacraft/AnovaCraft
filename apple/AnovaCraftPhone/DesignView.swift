// Making designs: every Design menu dialog that creates a table, and the two
// that work on the design in a table (augment, simulate responses). The engine
// describes each as a form (crates/app-agent/src/phone/design.rs) drawn with
// the analysis forms' field views, previews the design as the settings change,
// and builds the same table the desktop dialog builds.

import SwiftUI

// MARK: - Descriptions

/// One design dialog's form.
struct DesignSpec: Decodable, Hashable, Identifiable {
    let analysis: String
    let title: String
    let section: String
    let summary: String
    let fields: [FieldSpec]
    /// Works on the design in an open table (augment, simulate).
    let needsTable: Bool
    var id: String { analysis }

    enum CodingKeys: String, CodingKey {
        case analysis, title, section, summary, fields
        case needsTable = "needs_table"
    }
}

struct DesignList: Decodable { let designs: [DesignSpec] }

/// Definitive screening designs near the chosen one.
struct DesignComparison: Decodable, Hashable {
    let columns: [String]
    let rows: [[String]]
    let chosen: Int?
}

struct DesignPreview: Decodable, Hashable {
    let summary: String
    let runs: Int
    let notes: [String]
    let comparison: DesignComparison?
}

struct DesignMade: Decodable {
    /// New tables (the design, or the simulated responses' coefficients).
    let tables: [TableInfo]
    /// The table simulated responses were added to.
    let changed: TableInfo?
}

/// The design forms, read from the engine once.
@MainActor
enum DesignCatalog {
    private static var cached: [DesignSpec] = []

    static func load() async -> [DesignSpec] {
        if cached.isEmpty, let list: DesignList = try? await Engine.call("designs") { cached = list.designs }
        return cached
    }
}

private let noTable = TableInfo(id: "", name: "", rows: 0, columns: [], reports: [], added: 0, changed: nil, data: nil, source: nil, source_password: nil)

// MARK: - Entry points

/// The Projects tab's New design row.
struct NewDesignRow: View {
    @State private var picking = false

    /// The design the screenshot tour opens (`-demoScreen design:<design>`).
    /// Read from the launch arguments, not from view state, which the sheet's
    /// content would capture before it was set.
    private static var demo: String? {
        guard let screen = Demo.screen, screen.hasPrefix("design:") else { return nil }
        return String(screen.dropFirst(7))
    }

    var body: some View {
        Button { picking = true } label: {
            RowLabel("New design", icon: "grid-3x3")
        }
        .sheet(isPresented: $picking) { DesignPicker(start: Self.demo) }
        .task {
            if Self.demo != nil { picking = true }
        }
    }
}

/// A table's Augment design and Simulate responses rows.
struct DesignToolsSection: View {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    @State private var tools: [DesignSpec] = []
    @State private var open: DesignSpec?

    var body: some View {
        Section {
            ForEach(tools) { spec in
                Button { open = spec } label: {
                    RowLabel(spec.title, icon: "grid-3x3")
                }
            }
        } header: {
            if !tools.isEmpty { Text("Design") }
        }
        .task { tools = await DesignCatalog.load().filter(\.needsTable) }
        .sheet(item: $open) { spec in
            NavigationStack {
                DesignFormView(spec: spec, doc: doc, table: table)
            }
        }
    }
}

/// The design dialogs by section, then the chosen one's form.
struct DesignPicker: View {
    /// A design to open straight away (screenshot tour).
    var start: String?
    @Environment(\.dismiss) private var dismiss
    @State private var designs: [DesignSpec] = []
    @State private var path = NavigationPath()

    var body: some View {
        let sections = designs.reduce(into: [String]()) { if !$0.contains($1.section) { $0.append($1.section) } }
        NavigationStack(path: $path) {
            List {
                ForEach(sections, id: \.self) { section in
                    Section {
                        ForEach(designs.filter { $0.section == section }) { d in
                            NavigationLink(value: d) {
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(d.title)
                                    Text(d.summary).font(.subheadline).foregroundStyle(Color.secondary).lineLimit(2)
                                }
                            }
                        }
                    } header: {
                        if !section.isEmpty { Text(section) }
                    }
                }
            }
            .navigationTitle("New design")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            }
            .navigationDestination(for: DesignSpec.self) { spec in
                DesignFormView(spec: spec, doc: nil, table: nil)
            }
            .task {
                designs = await DesignCatalog.load().filter { !$0.needsTable }
                if let start, let d = designs.first(where: { $0.analysis == start }), path.isEmpty { path.append(d) }
            }
        }
    }
}

// MARK: - The form

/// One design dialog: its settings, a preview of the design, and Create.
struct DesignFormView: View {
    let spec: DesignSpec
    /// The table augment and simulate work on, and its document.
    let doc: OpenDocument?
    let table: TableInfo?
    @EnvironmentObject private var library: Library
    @Environment(\.tabPages) private var pages
    @Environment(\.dismiss) private var dismiss
    @State private var values: [String: JSONValue] = [:]
    @State private var preview: DesignPreview?
    @State private var problem: String?
    @State private var previewing = false
    @State private var creating = false

    private var action: String {
        switch spec.analysis {
        case "simulate-responses": return "Add columns"
        default: return "Create"
        }
    }

    var body: some View {
        Form {
            FieldSections(fields: spec.fields, table: table ?? noTable, values: $values)
            Section {
                if let preview {
                    Text(preview.summary).font(.body.weight(.semibold))
                    ForEach(Array(preview.notes.enumerated()), id: \.offset) { _, note in
                        Text(note).font(.footnote.monospaced()).foregroundStyle(Color.secondary)
                    }
                    if let comparison = preview.comparison {
                        DisclosureGroup("Compare run sizes") { ComparisonGrid(comparison: comparison) }
                    }
                } else if let problem {
                    Text(problem).foregroundStyle(.red)
                } else if previewing || ready {
                    ProgressView()
                }
            } header: {
                Text(spec.needsTable ? "Result" : "Design")
            }
            Section {
                Button {
                    Task { await create() }
                } label: {
                    HStack {
                        Spacer()
                        if creating { ProgressView() } else { Text(action).fontWeight(.semibold) }
                        Spacer()
                    }
                }
                .tint(Color.primary)
                .disabled(creating || preview == nil)
            }
        }
        .navigationTitle(spec.title)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            if spec.needsTable {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            }
        }
        .modifier(SharedKeys(fields: spec.fields, values: $values))
        .onAppear {
            for f in spec.fields where values[f.key] == nil && shows(f, in: values, among: spec.fields) {
                values[f.key] = f.start ?? f.default
            }
        }
        .task(id: values) { await refreshPreview() }
    }

    /// Every shown required field has a value.
    private var ready: Bool {
        spec.fields.allSatisfy { f in
            !f.required || !shows(f, in: values, among: spec.fields) || !(values[f.key] ?? .null).isEmpty
        }
    }

    private var args: [String: Any] {
        var a: [String: Any] = ["design": spec.analysis, "values": nested(spec.fields, values)]
        if let table { a["table"] = table.id }
        return a
    }

    /// The design as now set up, a moment after the last change.
    @MainActor
    private func refreshPreview() async {
        guard ready, !values.isEmpty else {
            preview = nil
            problem = nil
            return
        }
        try? await Task.sleep(nanoseconds: 350_000_000)
        if Task.isCancelled { return }
        previewing = true
        defer { previewing = false }
        do {
            let p: DesignPreview = try await Engine.call("preview_design", args)
            if Task.isCancelled { return }
            preview = p
            problem = nil
        } catch {
            if Task.isCancelled { return }
            preview = nil
            problem = error.localizedDescription
        }
    }

    @MainActor
    private func create() async {
        creating = true
        defer { creating = false }
        do {
            let made: DesignMade = try await Engine.call("create_design", args)
            if let changed = made.changed { await doc?.refresh(changed.id) }
            var opened: [OpenDocument] = []
            for t in made.tables {
                let d = OpenDocument(name: t.name, url: nil, isProject: false, tables: [t], scoped: false)
                library.documents.append(d)
                opened.append(d)
            }
            dismiss()
            // A new design is shown; simulated responses stay on their table.
            if made.changed == nil, let first = opened.first {
                if spec.needsTable {
                    library.push(Route.document(first.id), on: pages)
                } else {
                    var p = NavigationPath()
                    p.append(Route.document(first.id))
                    library.path = p
                }
            }
        } catch {
            problem = error.localizedDescription
            preview = nil
        }
    }
}

/// The definitive screening comparison, the chosen design in bold.
struct ComparisonGrid: View {
    let comparison: DesignComparison

    var body: some View {
        ScrollView(.horizontal) {
            Grid(alignment: .trailing, horizontalSpacing: 14, verticalSpacing: 4) {
                GridRow {
                    ForEach(Array(comparison.columns.enumerated()), id: \.offset) { _, c in
                        Text(c).font(.caption.weight(.semibold)).multilineTextAlignment(.trailing)
                    }
                }
                ForEach(Array(comparison.rows.enumerated()), id: \.offset) { i, row in
                    GridRow {
                        ForEach(Array(row.enumerated()), id: \.offset) { _, cell in
                            Text(cell)
                                .font(.footnote.monospacedDigit().weight(i == comparison.chosen ? .bold : .regular))
                        }
                    }
                    .accessibilityElement(children: .combine)
                    .accessibilityAddTraits(i == comparison.chosen ? .isSelected : [])
                }
            }
            .padding(.vertical, 4)
        }
    }
}
