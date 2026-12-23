// A report's menu beyond its switches, as on the desktop: the models a
// report lists opened as their own reports, proposed runs added to the
// table, forecasts, control limits, a stacked imputation table or a report
// table saved as a data table, Duplicate on another table, Add to
// dashboard, Copy as script, Export as each format, and Remove report.
// Every change is one step of the data grid's Undo.

import SwiftUI

struct ReportAction: Decodable, Hashable, Identifiable {
    let id: String
    let label: String
    /// A submenu's name, or empty for an item of its own.
    let group: String
}

struct ReportActions: Decodable { let actions: [ReportAction] }

struct ReportActionResult: Decodable {
    let report: Int?
    let opened: Int?
    let table: TableInfo?
    let message: String?
}

struct MadeTable: Decodable { let table: TableInfo }

struct ScriptText: Decodable { let script: String }

struct DuplicateNeed: Decodable, Hashable {
    let name: String
    let chosen: String?
}

struct DuplicateNeeds: Decodable {
    let needs: [DuplicateNeed]
    let columns: [String]
}

/// The formats a single report exports to, as the desktop offers them.
enum ReportExportFormat: String, CaseIterable, Identifiable {
    case pdf, docx, pptx, html, md, xlsx
    var id: String { rawValue }
    var label: String {
        switch self {
        case .pdf: return "PDF"
        case .docx: return "Word document"
        case .pptx: return "PowerPoint slides"
        case .html: return "Web page (HTML)"
        case .md: return "Markdown"
        case .xlsx: return "Excel workbook"
        }
    }
}

/// The report's action items, grouped as the engine lists them.
struct ReportActionItems: View {
    let actions: [ReportAction]
    let run: (ReportAction) -> Void

    private var groups: [String] {
        actions.reduce(into: [String]()) { if !$1.group.isEmpty, !$0.contains($1.group) { $0.append($1.group) } }
    }

    var body: some View {
        if !actions.isEmpty {
            Section {
                ForEach(actions.filter { $0.group.isEmpty }) { a in
                    Button(a.label) { run(a) }
                }
                ForEach(groups, id: \.self) { g in
                    Menu(g) {
                        ForEach(actions.filter { $0.group == g }) { a in
                            Button(a.label) { run(a) }
                        }
                    }
                }
            }
        }
    }
}

/// Duplicate on another table: pick the table, then (when names differ)
/// which of its columns stands in for each column the report uses.
struct DuplicateReportSheet: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    let table: String
    let report: Int
    /// Called with the target's document and table once the copy has run.
    let done: (OpenDocument, String) -> Void
    @State private var target: String?
    @State private var needs: DuplicateNeeds?
    @State private var chosen: [String: String] = [:]
    @State private var failure: String?
    @State private var working = false

    private var others: [(OpenDocument, TableInfo)] { library.allTables.filter { $0.1.id != table } }

    var body: some View {
        NavigationStack {
            Form {
                if others.isEmpty {
                    Text("Open another table first.").foregroundStyle(Color.secondary)
                }
                Section("Table") {
                    ForEach(others, id: \.1.id) { doc, t in
                        Button {
                            Task { await pick(t.id) }
                        } label: {
                            HStack {
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(t.name).foregroundStyle(Color.primary)
                                    if doc.name != t.name {
                                        Text(doc.name).font(.subheadline).foregroundStyle(Color.secondary)
                                    }
                                }
                                Spacer()
                                if target == t.id { Icon(name: "check", size: 18).foregroundStyle(Palette.accent) }
                            }
                        }
                    }
                }
                if let needs, needs.needs.contains(where: { $0.chosen != $0.name }) {
                    Section("Columns") {
                        ForEach(needs.needs, id: \.name) { need in
                            Picker(need.name, selection: Binding(
                                get: { chosen[need.name] ?? "" },
                                set: { chosen[need.name] = $0 }
                            )) {
                                Text("Choose").tag("")
                                ForEach(needs.columns, id: \.self) { Text($0).tag($0) }
                            }
                        }
                    }
                }
                if let failure {
                    Section { Text(failure).foregroundStyle(.red) }
                }
            }
            .navigationTitle("Duplicate on another table")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Duplicate") { Task { await duplicate() } }
                        .disabled(target == nil || needs == nil || working || (needs?.needs ?? []).contains { (chosen[$0.name] ?? "").isEmpty })
                }
            }
        }
    }

    private func pick(_ id: String) async {
        target = id
        needs = nil
        chosen = [:]
        failure = nil
        do {
            let n: DuplicateNeeds = try await Engine.call("duplicate_needs", ["table": table, "report": report, "target": id])
            guard target == id else { return }
            needs = n
            chosen = Dictionary(uniqueKeysWithValues: n.needs.map { ($0.name, $0.chosen ?? "") })
        } catch {
            guard target == id else { return }
            failure = error.localizedDescription
        }
    }

    private func duplicate() async {
        guard let target, let doc = library.owner(of: target) else { return }
        working = true
        defer { working = false }
        do {
            let pairs = (needs?.needs ?? []).map { [$0.name, chosen[$0.name] ?? ""] }
            try await Engine.run("duplicate_report", ["table": table, "report": report, "target": target, "pairs": pairs])
            await doc.refresh(target)
            dismiss()
            done(doc, target)
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// Refresh from source, for a table read from a database or the web: one
/// step of Undo. A server database asks for its password first.
struct RefreshSourceRow: View {
    @EnvironmentObject private var library: Library
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    @State private var asking = false
    @State private var password = ""
    @State private var working = false
    @State private var message: String?

    var body: some View {
        if let source = table.source {
            Button {
                if table.source_password == true { asking = true } else { Task { await refresh() } }
            } label: {
                HStack {
                    RowLabel("Refresh from source", icon: "refresh-cw")
                    Spacer()
                    if working { ProgressView() }
                }
            }
            .disabled(working)
            .accessibilityHint(source)
            .alert("Password for the database", isPresented: $asking) {
                SecureField("Password", text: $password)
                Button("Cancel", role: .cancel) { password = "" }
                Button("Refresh") { Task { await refresh() } }
            }
            .alert(message ?? "", isPresented: Binding(get: { message != nil }, set: { if !$0 { message = nil } })) {
                Button("OK", role: .cancel) {}
            }
        }
    }

    private func refresh() async {
        working = true
        defer { working = false; password = "" }
        do {
            let r: ReportActionResult = try await Engine.call("refresh_source", ["table": table.id, "password": password])
            await doc.refresh(table.id)
            await RowStore.shared.rows(table.id).load()
            message = r.message
        } catch {
            library.failure = error.localizedDescription
        }
    }
}
