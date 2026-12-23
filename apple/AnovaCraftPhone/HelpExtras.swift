// Help ▸ Crash reports (engine `crash_reports` / `remove_crash_reports`:
// the reports written when a step stopped with an internal error) and
// "AI and Shortcuts", the iPhone's page on using AnovaCraft with Shortcuts,
// Siri and AI assistants.

import SwiftUI

private struct CrashReport: Decodable, Identifiable, Hashable {
    let name: String
    let path: String
    let text: String
    var id: String { name }
}

private struct CrashReports: Decodable {
    let reports: [CrashReport]
}

/// The Help rows for crash reports and AI.
struct HelpExtrasSection: View {
    var body: some View {
        Section {
            NavigationLink { AIHelpScreen() } label: { RowLabel("AI and Shortcuts", icon: "bot") }
            NavigationLink { CrashReportsScreen() } label: { RowLabel("Crash reports", icon: "bug") }
        }
    }
}

struct CrashReportsScreen: View {
    @EnvironmentObject private var library: Library
    @State private var reports: [CrashReport]?
    @State private var clearing = false

    var body: some View {
        List {
            if let reports {
                if reports.isEmpty {
                    Text("No crash reports.").foregroundStyle(Color.secondary)
                }
                ForEach(reports) { report in
                    NavigationLink {
                        CrashReportScreen(report: report)
                    } label: {
                        Text(report.name).font(.body.monospaced())
                    }
                    .swipeActions {
                        Button("Delete", role: .destructive) { Task { await remove(report.name) } }
                    }
                }
            } else {
                ProgressView()
            }
        }
        .navigationTitle("Crash reports")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button { clearing = true } label: { Icon(name: "trash-2", size: 20) }
                    .accessibilityLabel("Delete all")
                    .disabled(reports?.isEmpty ?? true)
            }
        }
        .confirmationDialog("Delete all crash reports?", isPresented: $clearing, titleVisibility: .visible) {
            Button("Delete all", role: .destructive) { Task { await remove(nil) } }
        }
        .task { await load() }
    }

    private func load() async {
        do {
            let r: CrashReports = try await Engine.call("crash_reports", [:])
            reports = r.reports
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func remove(_ name: String?) async {
        var args: [String: Any] = [:]
        if let name { args["name"] = name }
        do {
            try await Engine.run("remove_crash_reports", args)
        } catch {
            library.failure = error.localizedDescription
        }
        await load()
    }
}

private struct CrashReportScreen: View {
    let report: CrashReport

    var body: some View {
        ScrollView {
            Text(report.text)
                .font(.footnote.monospaced())
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(16)
        }
        .navigationTitle(report.name)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                ShareLink(item: URL(fileURLWithPath: report.path)) { Icon(name: "share", size: 22) }
            }
        }
    }
}

/// Using AnovaCraft with Shortcuts, Siri and AI assistants.
struct AIHelpScreen: View {
    var body: some View {
        List {
            Section("Shortcuts and Siri") {
                Text("AnovaCraft adds nine actions to the Shortcuts app: Describe Data, Summarize Column, Fit Linear Model, Compare Groups, Check Process Stability, Correlate Columns, Run Analysis, Create Experiment Design and Ask the AnovaCraft Manual. The analysis actions take a data file from Files and give back the result as text (Run Analysis also gives back a project file). Create Experiment Design takes your factors and gives back the design as a file, and Ask the AnovaCraft Manual takes a question.")
                Text("In Shortcuts, tap + to make a shortcut, then search for AnovaCraft to add its actions. Chain them with other actions, for example to send a summary to Notes or to an AI assistant's own Shortcuts action, such as Claude's or ChatGPT's, and ask it to explain the result.")
                Text("Ask Siri: “Describe data with AnovaCraft”, “Design an experiment with AnovaCraft” or “Ask the AnovaCraft manual”.")
            }
            Section("AI assistants such as Claude") {
                Text("Assistants that work inside AnovaCraft (reading your open tables, running analyses, editing data) connect to the Mac, Windows or Linux version: there, turn on Settings ▸ AI agents. Projects saved on the iPhone open there with all their reports.")
            }
        }
        .navigationTitle("AI and Shortcuts")
        .navigationBarTitleDisplayMode(.inline)
    }
}
