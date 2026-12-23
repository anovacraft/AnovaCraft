// Scripts ▸ Run script over a folder: one script run once per data file in
// a folder the user picks (engine `batch_start`, polled with `batch_poll`),
// what each run printed shown as it comes, and what the runs returned
// opened as a new table.

import SwiftUI
import UniformTypeIdentifiers

private struct BatchStarted: Decodable {
    let run: Int
    let files: Int
}

private struct BatchError: Decodable {
    let message: String
    let line: Int?
    let stopped: Bool?
}

private struct BatchPoll: Decodable {
    let lines: [String]
    let done: Bool
    let seconds: Double?
    let files: Int?
    let failed: Int?
    let skipped: Int?
    let table: TableInfo?
    let error: BatchError?
}

struct BatchRunScreen: View {
    @EnvironmentObject private var library: Library
    @EnvironmentObject private var navigator: ScriptsNavigator
    @State private var scripts: [URL] = []
    @State private var script: URL?
    @State private var folder: URL?
    @State private var pattern = ""
    @State private var picking = false
    @State private var run: Int?
    @State private var total = 0
    @State private var lines: [String] = []
    @State private var summary: String?
    @State private var results: TableInfo?
    @State private var failure: String?

    var body: some View {
        Form {
            Section {
                Picker("Script", selection: $script) {
                    Text("Choose…").tag(URL?.none)
                    ForEach(scripts, id: \.self) { url in
                        Text(url.deletingPathExtension().lastPathComponent).tag(URL?.some(url))
                    }
                }
                Button { picking = true } label: {
                    HStack {
                        RowLabel("Folder", icon: "folder")
                        Spacer()
                        Text(folder?.lastPathComponent ?? "Choose…").foregroundStyle(Color.secondary)
                    }
                }
                .tint(Color.primary)
                TextField("Files matching (e.g. *.csv)", text: $pattern)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
            }

            Section {
                if run != nil {
                    Button(role: .destructive) { Task { await stop() } } label: {
                        RowLabel("Stop after this file", icon: "square")
                    }
                } else {
                    Button { Task { await start() } } label: {
                        RowLabel("Run", icon: "play")
                    }
                    .disabled(script == nil || folder == nil)
                }
                if let summary { Text(summary).foregroundStyle(Color.secondary) }
                if let failure { Text(failure).foregroundStyle(Color.red) }
                if let results, let doc = library.owner(of: results.id) {
                    Button {
                        navigator.path.append(Route.table(doc.id, results.id))
                    } label: {
                        RowLabel("Open \(results.name)", icon: "table")
                    }
                    .tint(Color.primary)
                }
            }

            if !lines.isEmpty {
                Section("Output") {
                    ForEach(Array(lines.enumerated()), id: \.offset) { _, line in
                        Text(line).font(.footnote.monospaced()).textSelection(.enabled)
                    }
                }
            }
        }
        .navigationTitle("Run over a folder")
        .navigationBarTitleDisplayMode(.inline)
        .fileImporter(isPresented: $picking, allowedContentTypes: [.folder]) { result in
            guard case .success(let url) = result else { return }
            folder = url
        }
        .onAppear {
            scripts = ScriptFolder.list()
            if script == nil { script = scripts.first }
        }
    }

    private func start() async {
        guard let script, let folder else { return }
        let source = (try? String(contentsOf: script, encoding: .utf8)) ?? ""
        lines = []
        summary = nil
        failure = nil
        results = nil
        var args: [String: Any] = ["source": source, "folder": folder.path]
        let p = pattern.trimmingCharacters(in: .whitespaces)
        if !p.isEmpty { args["pattern"] = p }
        // The run reads the folder whether or not this screen is still shown.
        let scoped = folder.startAccessingSecurityScopedResource()
        defer { if scoped { folder.stopAccessingSecurityScopedResource() } }
        do {
            let started: BatchStarted = try await Engine.call("batch_start", args)
            run = started.run
            total = started.files
            summary = started.files == 1 ? "1 file" : "\(started.files) files"
            await poll(started.run)
        } catch {
            failure = error.localizedDescription
        }
    }

    private func poll(_ id: Int) async {
        while true {
            do {
                let p: BatchPoll = try await Engine.call("batch_poll", ["run": id])
                lines.append(contentsOf: p.lines)
                if p.done {
                    run = nil
                    finish(p)
                    return
                }
            } catch {
                run = nil
                failure = error.localizedDescription
                return
            }
            try? await Task.sleep(nanoseconds: 250_000_000)
        }
    }

    private func finish(_ p: BatchPoll) {
        if let e = p.error {
            if e.stopped == true {
                summary = "Stopped"
            } else {
                failure = (e.line.map { "Line \($0): " } ?? "") + e.message
            }
            return
        }
        var parts = ["\(p.files ?? total) files", String(format: "%.1f s", p.seconds ?? 0)]
        if let failed = p.failed, failed > 0 { parts.append("\(failed) failed") }
        if let skipped = p.skipped, skipped > 0 { parts.append("\(skipped) skipped") }
        summary = parts.joined(separator: " · ")
        if let table = p.table {
            library.merge(changed: [], new: [table])
            results = table
        }
    }

    private func stop() async {
        guard let run else { return }
        try? await Engine.run("batch_stop", ["run": run])
    }
}
