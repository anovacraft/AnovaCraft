// The desktop dialogs' extras on an analysis form: Copy script (the Rhai
// lines the settings make, to run the analysis from a script), the report's
// "Show in report" choices before it runs, and Recode values without
// leaving the form.

import SwiftUI

struct FormScript: Decodable { let script: String }

/// The form's ⋯ menu and its sheets.
struct FormExtras: ViewModifier {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    let form: AnalysisForm
    let values: [String: JSONValue]
    /// The "Show in report" choices made here (switch key → on).
    @Binding var options: [String: Bool]
    let ready: Bool
    @State private var sheet: Sheet?
    @State private var copied = false
    @State private var failure: String?

    enum Sheet: String, Identifiable {
        case show, recode
        var id: String { rawValue }
    }

    func body(content: Content) -> some View {
        content
            .toolbar {
                ToolbarItem(placement: .primaryAction) {
                    Menu {
                        Button("Copy script") { Task { await copyScript() } }.disabled(!ready)
                        Button("Show in report…") { sheet = .show }.disabled(!ready)
                        Button("Recode values…") { sheet = .recode }
                    } label: {
                        Icon(name: "ellipsis", size: 22)
                    }
                    .accessibilityLabel("Form options")
                }
            }
            .sheet(item: $sheet) { s in
                switch s {
                case .show:
                    ShowInReportSheet(table: table.id, analysis: form.analysis, values: nested(form.fields, values),
                                      options: $options)
                case .recode:
                    NavigationStack {
                        RecodeView(doc: doc, table: doc.table(table.id) ?? table) { _ in
                            Task { await doc.refresh(table.id) }
                            sheet = nil
                        }
                        .toolbar {
                            ToolbarItem(placement: .cancellationAction) { Button("Cancel") { sheet = nil } }
                        }
                    }
                }
            }
            .alert("Copied the script.", isPresented: $copied) { Button("OK", role: .cancel) {} }
            .alert(failure ?? "", isPresented: Binding(get: { failure != nil }, set: { if !$0 { failure = nil } })) {
                Button("OK", role: .cancel) {}
            }
            // Choices made for other settings may no longer apply.
            .onChange(of: form.analysis) { _ in options = [:] }
    }

    private func copyScript() async {
        do {
            let s: FormScript = try await Engine.call("form_script", [
                "table": table.id, "analysis": form.analysis, "values": nested(form.fields, values),
            ])
            UIPasteboard.general.string = s.script
            copied = true
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// The report's on/off choices, as they will start for these settings.
private struct ShowInReportSheet: View {
    let table: String
    let analysis: String
    let values: [String: Any]
    @Binding var options: [String: Bool]
    @Environment(\.dismiss) private var dismiss
    @State private var switches: [ReportSwitch] = []
    @State private var failure: String?

    var body: some View {
        NavigationStack {
            Form {
                if let failure {
                    Text(failure).foregroundStyle(Color.secondary)
                } else {
                    ForEach(switches) { s in
                        Toggle(s.label, isOn: Binding(get: { options[s.key] ?? s.on }, set: { on in
                            options[s.key] = on == s.on ? nil : on
                        }))
                    }
                }
            }
            .navigationTitle("Show in report")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
                ToolbarItem(placement: .cancellationAction) {
                    Button("Reset") { options = [:] }.disabled(options.isEmpty)
                }
            }
            .task {
                do {
                    let o: ReportOptions = try await Engine.call("form_switches", [
                        "table": table, "analysis": analysis, "values": values,
                    ])
                    switches = o.switches
                    // Keep only choices this report has.
                    options = options.filter { k, _ in o.switches.contains { $0.key == k } }
                } catch {
                    failure = error.localizedDescription
                }
            }
        }
    }
}
