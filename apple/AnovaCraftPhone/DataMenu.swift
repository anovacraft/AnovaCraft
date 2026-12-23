// The Data menu on the phone: row states and subsets, the table operations
// (rows, reshape, merge, summarize), recoding, imputing, new rank and random
// columns, and for a table made by an operation, where it came from with
// Update. The same items as the desktop's Data menu, in its order.

import SwiftUI

// MARK: - What the engine answers

struct DataOperationList: Decodable { let operations: [AnalysisForm] }

struct DataRun: Decodable {
    let table: TableInfo
    let created: Bool?
    let message: String
}

struct DataPreview: Decodable {
    let columns: [String]
    let rows: [[String]]
    let total_rows: Int
    let message: String
}

struct Lineage: Decodable {
    struct SourceInfo: Decodable, Hashable { let name: String; let open: Bool }
    let derived: Bool
    let description: String?
    let sources: [SourceInfo]?
    let stale: [String]?
}

struct SubsetInfo: Decodable, Hashable { let name: String; let rows: Int }

struct SubsetState: Decodable {
    let subsets: [SubsetInfo]
    let active: Int?
}

/// A subset command's answer: the subsets and the row states.
struct SubsetReply: Decodable {
    let subsets: [SubsetInfo]
    let active: Int?
    let total: Int
    let selected: [Int]
    let excluded: [Int]
    let hidden: [Int]
    let reports_changed: Bool?
}

/// The Data menu's operations, read once.
@MainActor
final class DataOperations: ObservableObject {
    static let shared = DataOperations()
    @Published private(set) var list: [AnalysisForm] = []

    func load() async {
        guard list.isEmpty else { return }
        if let l: DataOperationList = try? await Engine.call("data_forms") { list = l.operations }
    }

    func form(_ key: String) -> AnalysisForm? { list.first { $0.analysis == key } }
}

/// Run a row command of the Data menu and bring every view of the table up
/// to date (plots ring the new selection; reports follow new exclusions).
@MainActor
func rowCommand(_ command: String, _ args: [String: Any], rows: TableRows) async throws {
    let reply: RowStatesReply = try await Engine.call(command, args)
    rows.adopt(reply)
}

// MARK: - The menu

/// The Data menu for one table, as a sheet.
struct DataMenuSheet: View {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo

    var body: some View {
        DataMenu(doc: doc, table: table, rows: RowStore.shared.rows(table.id))
    }
}

private struct DataMenu: View {
    @EnvironmentObject private var library: Library
    @Environment(\.tabPages) private var pages
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    @ObservedObject var rows: TableRows
    @StateObject private var operations = DataOperations.shared
    @State private var lineage: Lineage?
    @State private var subsets = SubsetState(subsets: [], active: nil)
    @State private var message: String?
    @State private var failure: String?
    @State private var working = false
    @State private var naming: NameRequest?
    @State private var renaming = false
    @State private var newName = ""
    @State private var imputation: AnalysisForm?

    private var info: TableInfo { doc.table(table.id) ?? table }

    var body: some View {
        NavigationStack {
            List {
                if let message {
                    Section { Text(message) }
                }
                if let failure {
                    Section { Text(failure).foregroundStyle(.red) }
                }
                if let lineage, lineage.derived {
                    derivedSection(lineage)
                }
                if info.source != nil {
                    Section { RefreshSourceRow(doc: doc, table: info) }
                }
                Section {
                    Button("Rename table") {
                        newName = info.name
                        renaming = true
                    }
                }
                rowStates
                rowSubsets
                operationSection("Rows", ["sort", "remove-duplicates", "subset"]) {
                    Button("Use row as column names") { Task { await useRowAsNames() } }
                        .disabled(rows.selected.count != 1)
                }
                operationSection("Reshape", ["stack", "unstack", "transpose", "distance-matrix"]) { EmptyView() }
                operationSection("Merge", ["combine-rows", "join"]) { EmptyView() }
                Section {
                    operationLink("summarize")
                    NavigationLink("Recode values") { RecodeView(doc: doc, table: info, done: finished) }
                        .disabled(info.columns.isEmpty)
                    NavigationLink("Value labels") { ValueLabelsView(doc: doc, table: info) }
                        .disabled(info.columns.isEmpty)
                    Button("Impute missing values") { Task { await openImputation() } }
                        .disabled(info.columns.isEmpty)
                    operationLink("random-column")
                    operationLink("rank-column")
                }
            }
            .tint(Color.primary)
            .navigationTitle("Data")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
            }
            .overlay { if working { ProgressView().controlSize(.large) } }
            .task {
                await operations.load()
                await reload()
            }
            .alert("Rename table", isPresented: $renaming) {
                TextField("Name", text: $newName)
                Button("Cancel", role: .cancel) {}
                Button("Rename") { Task { await rename() } }
            }
            .alert(naming?.title ?? "", isPresented: Binding(get: { naming != nil }, set: { if !$0 { naming = nil } })) {
                TextField("Name", text: Binding(get: { naming?.text ?? "" }, set: { naming?.text = $0 }))
                Button("Cancel", role: .cancel) { naming = nil }
                Button(naming?.action ?? "Save") {
                    if let n = naming { Task { await subsetAction(n.command, ["name": n.text]) } }
                    naming = nil
                }
            }
            .navigationDestination(isPresented: Binding(get: { imputation != nil }, set: { if !$0 { imputation = nil } })) {
                if let form = imputation {
                    AnalysisFormView(doc: doc, table: info, form: form) { index in
                        dismiss()
                        library.push(Route.report(doc.id, table.id, index), on: pages)
                    }
                }
            }
        }
    }

    private func rename() async {
        do {
            try await Engine.run("rename_table", ["table": table.id, "name": newName])
            failure = nil
            await doc.refresh(table.id)
        } catch {
            failure = error.localizedDescription
        }
    }

    // MARK: Sections

    private func derivedSection(_ l: Lineage) -> some View {
        Section {
            if let d = l.description { Text(d) }
            let stale = l.stale ?? []
            if !stale.isEmpty {
                Text("Changed since: \(stale.joined(separator: ", "))").foregroundStyle(Color.secondary)
            }
            Button {
                Task { await update() }
            } label: {
                RowLabel("Update from sources", icon: "refresh-cw")
            }
            .disabled(!(l.sources ?? []).allSatisfy(\.open))
        } header: {
            Text("Made from")
        }
    }

    private var rowStates: some View {
        Section {
            let none = rows.selected.isEmpty
            Button("Select all rows") { Task { await rowAction("select_all") } }
            Button("Clear selection") { Task { await rows.clear() } }.disabled(none)
            Button("Invert selection") { Task { await rows.invert() } }
            NavigationLink("Select rows where") { SelectWhereView(table: info, rows: rows) }
            Button("Exclude selected rows from analyses") { Task { await rows.excludeSelected() } }.disabled(none)
            Button("Include selected rows in analyses") { Task { await rowAction("include_selected") } }.disabled(none)
            Button("Include all rows in analyses") { Task { await rows.includeAll() } }.disabled(rows.excluded.isEmpty)
            Button("Select excluded rows") { Task { await rowAction("select_excluded") } }.disabled(rows.excluded.isEmpty)
            Button("Hide selected rows in plots") { Task { await rows.hideSelected() } }.disabled(none)
            Button("Show selected rows in plots") { Task { await rowAction("show_selected") } }.disabled(none)
            Button("Show all rows in plots") { Task { await rows.unhideAll() } }.disabled(rows.hidden.isEmpty)
            NavigationLink("Colour and marker by column") { ColorByView(table: info, rows: rows) }
                .disabled(info.columns.isEmpty)
        } header: {
            Text("Row states")
        } footer: {
            Text("\(rows.total) rows · \(rows.selected.count) selected · \(rows.excluded.count) excluded · \(rows.hidden.count) hidden")
        }
    }

    private var rowSubsets: some View {
        Section {
            Picker("Analyses use", selection: Binding(get: { subsets.active ?? -1 }, set: { i in
                Task { await subsetAction("use", ["subset": i < 0 ? NSNull() : i]) }
            })) {
                Text("All rows").tag(-1)
                ForEach(Array(subsets.subsets.enumerated()), id: \.offset) { i, s in
                    Text("\(s.name) (\(s.rows) rows)").tag(i)
                }
            }
            .pickerStyle(.navigationLink)
            Button("Save selection as subset") {
                naming = NameRequest(title: "Save selection as subset", action: "Save", command: "save",
                                     text: "Subset \(subsets.subsets.count + 1)")
            }
            .disabled(rows.selected.isEmpty)
            if let active = subsets.active, active < subsets.subsets.count {
                Button("Select the subset's rows") { Task { await subsetAction("select") } }
                Button("Replace with the selection") { Task { await subsetAction("replace") } }
                    .disabled(rows.selected.isEmpty)
                Button("Rename subset") {
                    naming = NameRequest(title: "Rename subset", action: "Rename", command: "rename",
                                         text: subsets.subsets[active].name)
                }
                Button("Delete subset", role: .destructive) { Task { await subsetAction("delete") } }
            }
        } header: {
            Text("Row subsets")
        }
    }

    private func operationSection<Extra: View>(_ title: String, _ keys: [String],
                                               @ViewBuilder extra: () -> Extra) -> some View {
        Section(title) {
            ForEach(keys, id: \.self) { operationLink($0) }
            extra()
        }
    }

    @ViewBuilder
    private func operationLink(_ key: String) -> some View {
        if let form = operations.form(key) {
            let others = library.allTables.filter { $0.1.id != table.id }
            NavigationLink(form.title) {
                DataOperationView(doc: doc, table: info, form: form, done: finished)
            }
            .disabled((key == "join" || key == "combine-rows") && others.isEmpty)
        }
    }

    // MARK: Actions

    /// After an operation: a new table opens beside its source; an edit
    /// shows its message here.
    private func finished(_ run: DataRun) {
        message = run.message
        failure = nil
        if run.created == true {
            Task {
                do {
                    try await doc.adopt([run.table])
                    dismiss()
                    library.push(Route.table(doc.id, run.table.id), on: pages)
                } catch {
                    failure = error.localizedDescription
                }
            }
        } else if let i = doc.tables.firstIndex(where: { $0.id == run.table.id }) {
            doc.tables[i] = run.table
            Task { await rows.load() }
        }
    }

    private func reload() async {
        lineage = try? await Engine.call("lineage", ["table": table.id])
        if let s: SubsetState = try? await Engine.call("subsets", ["table": table.id]) { subsets = s }
        await rows.load()
    }

    private func rowAction(_ action: String) async {
        do {
            try await rowCommand("row_action", ["table": table.id, "action": action], rows: rows)
            failure = nil
        } catch {
            failure = error.localizedDescription
        }
    }

    private func subsetAction(_ action: String, _ extra: [String: Any] = [:]) async {
        var args: [String: Any] = ["table": table.id, "action": action]
        args.merge(extra) { _, new in new }
        do {
            let s: SubsetReply = try await Engine.call("subset_action", args)
            subsets = SubsetState(subsets: s.subsets, active: s.active)
            rows.adopt(RowStatesReply(total: s.total, selected: s.selected, excluded: s.excluded, hidden: s.hidden,
                                      reports_changed: s.reports_changed))
            failure = nil
        } catch {
            failure = error.localizedDescription
        }
    }

    private func useRowAsNames() async {
        guard let row = rows.selected.first else { return }
        await perform("use_row_as_names", ["table": table.id, "row": row])
    }

    private func update() async {
        await perform("update_table", ["table": table.id])
        await reload()
    }

    private func perform(_ command: String, _ args: [String: Any]) async {
        working = true
        defer { working = false }
        do {
            let run: DataRun = try await Engine.call(command, args)
            finished(run)
        } catch {
            failure = error.localizedDescription
        }
    }

    private func openImputation() async {
        if let list: FormList = try? await Engine.call("forms"),
           let form = list.analyses.first(where: { $0.analysis == "imputation" }) {
            imputation = form
        }
    }
}

/// A name the menu asks for (a subset's).
struct NameRequest {
    let title: String
    let action: String
    let command: String
    var text: String
}
