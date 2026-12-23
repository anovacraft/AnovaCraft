// A report's settings beyond its on/off switches, and Edit analysis.
//
// Settings… lists the choices, numbers and lists the desktop changes in place
// from a report's options menu (pairwise method, chart type, run rules,
// tolerance intervals, a comparison's level and alternative, …), drawn with the
// analysis forms' controls; each change runs the report again. Edit analysis…
// reopens the report's form filled from its settings, to update the report
// or run it as a new one. The engine side is crates/app-agent/src/phone/report_settings.rs.

import SwiftUI

/// The kinds of report with a settings sheet, and those Edit analysis reopens.
@MainActor
final class ReportSettingsKinds: ObservableObject {
    static let shared = ReportSettingsKinds()
    @Published private(set) var settings: Set<String> = []
    @Published private(set) var editable: Set<String> = []
    private var loaded = false

    private struct Reply: Decodable {
        let settings: [String]
        let editable: [String]
    }

    func load() async {
        guard !loaded, let reply: Reply = try? await Engine.call("report_settings_kinds") else { return }
        settings = Set(reply.settings)
        editable = Set(reply.editable)
        loaded = true
    }
}

/// Which sheet the report shows.
enum ReportSettingsSheet: String, Identifiable {
    case settings, edit
    var id: String { rawValue }
}

/// The report menu's entries: Edit analysis… and Settings….
struct ReportSettingsMenuItems: View {
    let analysis: String?
    @Binding var sheet: ReportSettingsSheet?
    @ObservedObject private var kinds = ReportSettingsKinds.shared

    var body: some View {
        if let analysis, kinds.editable.contains(analysis) || kinds.settings.contains(analysis) {
            Section {
                if kinds.editable.contains(analysis) {
                    Button("Edit analysis…") { sheet = .edit }
                }
                if kinds.settings.contains(analysis) {
                    Button("Settings…") { sheet = .settings }
                }
            }
        }
    }
}

extension View {
    /// The report's Settings and Edit analysis sheets. `changed` runs after the
    /// report changed in place; a report run as new opens on its own page.
    func reportSettingsSheets(_ sheet: Binding<ReportSettingsSheet?>, doc: OpenDocument, table: String, report: Int,
                              changed: @escaping () -> Void) -> some View {
        modifier(ReportSettingsSheets(sheet: sheet, doc: doc, table: table, report: report, changed: changed))
    }
}

private struct ReportSettingsSheets: ViewModifier {
    @EnvironmentObject private var library: Library
    @Environment(\.tabPages) private var pages
    @Binding var sheet: ReportSettingsSheet?
    let doc: OpenDocument
    let table: String
    let report: Int
    let changed: () -> Void

    func body(content: Content) -> some View {
        content
            .task { await ReportSettingsKinds.shared.load() }
            .sheet(item: $sheet) { which in
                NavigationStack {
                    switch which {
                    case .settings:
                        ReportSettingsView(doc: doc, table: table, report: report, changed: changed)
                    case .edit:
                        EditAnalysisView(doc: doc, table: table, report: report) { replaced in
                            sheet = nil
                            if replaced {
                                changed()
                            } else {
                                let id = doc.id
                                Task {
                                    try? await Task.sleep(nanoseconds: 400_000_000)
                                    library.push(Route.report(id, table, 0), on: pages)
                                }
                            }
                        }
                    }
                }
                .environmentObject(library)
            }
    }
}

// MARK: - Settings

private struct ReportSettingsReply: Decodable {
    let fields: [FieldSpec]
    let values: [String: JSONValue]
}

/// The report's settings; each change runs the report again.
struct ReportSettingsView: View {
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var doc: OpenDocument
    let table: String
    let report: Int
    let changed: () -> Void
    @State private var fields: [FieldSpec] = []
    @State private var values: [String: JSONValue] = [:]
    /// The values the report has now.
    @State private var sent: [String: JSONValue] = [:]
    @State private var loaded = false
    @State private var failure: String?
    @State private var pending: Task<Void, Never>?

    var body: some View {
        Group {
            if loaded, let info = doc.table(table) {
                Form {
                    if fields.isEmpty {
                        Text("No settings for this report")
                            .foregroundStyle(Color.secondary)
                    }
                    FieldSections(fields: fields, table: info, values: $values)
                    if let failure {
                        Section { Text(failure).foregroundStyle(.red) }
                    }
                }
            } else {
                ProgressView()
            }
        }
        .navigationTitle("Settings")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
        }
        .task { await load() }
        .onChange(of: values) { _ in
            guard loaded else { return }
            pending?.cancel()
            // Typing waits for a pause; a choice applies at once.
            let typing = changedKeys().contains { key in
                fields.first { $0.key == key }.map { ["number", "numbers"].contains($0.type) } ?? false
            }
            pending = Task {
                if typing { try? await Task.sleep(nanoseconds: 700_000_000) }
                guard !Task.isCancelled else { return }
                await apply()
            }
        }
    }

    private func changedKeys() -> [String] {
        let keys = Set(fields.map(\.key))
        return values.keys.filter { keys.contains($0) && values[$0] != sent[$0] }
    }

    private func load() async {
        do {
            let reply: ReportSettingsReply = try await Engine.call("report_settings", ["table": table, "report": report])
            fields = reply.fields
            sent = reply.values
            values = reply.values
            loaded = true
        } catch {
            failure = error.localizedDescription
            loaded = true
        }
    }

    private func apply() async {
        let keys = changedKeys()
        guard !keys.isEmpty else { return }
        // What is typed while the report runs is sent next, not lost.
        let asked = values
        var change: [String: Any] = [:]
        for key in keys {
            let value = asked[key] ?? .null
            change[key] = (fields.first { $0.key == key }?.sent(value) ?? value).any
        }
        do {
            try await Engine.run("set_report_settings", ["table": table, "report": report, "values": change])
            for key in keys { sent[key] = asked[key] }
            failure = nil
            await doc.refresh(table)
            changed()
            // A choice can bring other settings with it (a chart type's subgroup size).
            let typed = keys.allSatisfy { key in fields.first { $0.key == key }.map { ["number", "numbers"].contains($0.type) } ?? false }
            if !typed, let reply: ReportSettingsReply = try? await Engine.call("report_settings", ["table": table, "report": report]) {
                fields = reply.fields
                sent = reply.values
                values = reply.values.merging(values.filter { asked[$0.key] != $0.value }) { _, typed in typed }
            }
        } catch {
            failure = error.localizedDescription
        }
    }
}

// MARK: - Edit analysis

private struct EditAnalysisReply: Decodable {
    let form: AnalysisForm
    let values: [String: JSONValue]
}

/// The report's form filled from its settings: Update changes the report,
/// Run as new adds another.
struct EditAnalysisView: View {
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var doc: OpenDocument
    let table: String
    let report: Int
    /// Called with true when the report was updated, false when run as new.
    let done: (Bool) -> Void
    @State private var form: AnalysisForm?
    @State private var values: [String: JSONValue] = [:]
    @State private var running = false
    @State private var failure: String?

    var body: some View {
        Group {
            if let form, let info = doc.table(table) {
                Form {
                    FieldSections(fields: form.fields, table: info, values: $values)
                    if let failure {
                        Section { Text(failure).foregroundStyle(.red) }
                    }
                    Section {
                        Button { Task { await run(replace: true) } } label: {
                            HStack {
                                Spacer()
                                if running { ProgressView() } else { Text("Update").fontWeight(.semibold) }
                                Spacer()
                            }
                        }
                        .tint(Color.primary)
                        .disabled(running || !ready(form))
                        Button { Task { await run(replace: false) } } label: {
                            HStack {
                                Spacer()
                                Text("Run as new")
                                Spacer()
                            }
                        }
                        .tint(Color.primary)
                        .disabled(running || !ready(form))
                    }
                }
                .modifier(SharedKeys(fields: form.fields, values: $values))
                .navigationTitle(form.title)
            } else if let failure {
                Text(failure).foregroundStyle(Color.secondary).padding(32)
            } else {
                ProgressView()
            }
        }
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
        }
        .task { await load() }
    }

    private func ready(_ form: AnalysisForm) -> Bool {
        form.fields.allSatisfy { f in
            !f.required || !shows(f, in: values, among: form.fields) || !(values[f.key] ?? .null).isEmpty
        }
    }

    private func load() async {
        do {
            let reply: EditAnalysisReply = try await Engine.call("edit_analysis", ["table": table, "report": report])
            values = reply.values
            form = reply.form
        } catch {
            failure = error.localizedDescription
        }
    }

    /// The values to send: nested as a new run sends them, with sections
    /// that are off sent as off (one that starts on would otherwise come back on).
    private func payload(_ form: AnalysisForm) -> [String: Any] {
        var out = nested(form.fields, values)
        for f in form.fields where f.type == "section" && values[f.key] != .bool(true)
            && shows(f, in: values, among: form.fields) {
            setPath(&out, f.key.split(separator: ".").map(String.init), false)
        }
        return out
    }

    private func setPath(_ dict: inout [String: Any], _ path: [String], _ value: Any) {
        guard let head = path.first else { return }
        if path.count == 1 { dict[head] = value; return }
        var inner = dict[head] as? [String: Any] ?? [:]
        setPath(&inner, Array(path.dropFirst()), value)
        dict[head] = inner
    }

    private func run(replace: Bool) async {
        guard let form else { return }
        running = true
        failure = nil
        defer { running = false }
        do {
            let _: FormRun = try await Engine.call(
                "rerun_analysis",
                ["table": table, "report": report, "values": payload(form), "replace": replace])
            await doc.refresh(table)
            done(replace)
        } catch {
            failure = error.localizedDescription
        }
    }
}
