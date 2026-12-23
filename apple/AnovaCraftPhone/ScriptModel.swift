// Scripts on the iPhone: what the engine answers about script runs, notebook
// cells, recordings and project files (crates/app-agent/src/phone/scripts.rs
// and recording.rs), the runner that polls a run and merges its result into
// the open documents, and the scripts folder.

import Foundation
import SwiftUI
import UniformTypeIdentifiers

extension UTType {
    /// A Rhai script (`.rhai`).
    static var rhaiScript: UTType { UTType(filenameExtension: "rhai", conformingTo: .plainText) ?? .plainText }
}

struct ScriptRunError: Decodable, Hashable {
    let message: String
    let line: Int?
    let column: Int?
    let stopped: Bool
}

/// One output of a notebook cell, in the project file's saved form.
struct CellOutput: Codable, Hashable {
    /// "printed", "error", "value", "table", "report" or "note".
    var kind: String
    var text: String?
    var line: Int?
    var title: String?
    var columns: [String]?
    var rows: [[String]]?
    var table: String?
}

struct RunStarted: Decodable { let run: Int }

/// What `script_poll` answers.
struct RunPoll: Decodable {
    let lines: [String]
    let done: Bool
    let error: ScriptRunError?
    let notes: [String]?
    let seconds: Double?
    let changed: [TableInfo]?
    let new_tables: [TableInfo]?
    let outputs: [CellOutput]?
    let variables: [String]?
}

struct ApiFunction: Decodable, Hashable {
    let name: String
    let signatures: [String]
}

struct ApiFunctionList: Decodable { let functions: [ApiFunction] }

struct KeptScript: Decodable, Hashable, Identifiable {
    let name: String
    let source: String
    let run_on_open: Bool
    var id: String { name }
}

struct ProjectScripts: Decodable {
    let scripts: [KeptScript]
    let notebooks: [NotebookDoc]
}

struct RecordStatus: Decodable {
    let recording: Bool
    let lines: Int
}

struct RecordedScript: Decodable { let script: String }

/// One line of a run's output log.
struct LogLine: Identifiable, Hashable {
    enum Kind { case printed, note, error }
    let id = UUID()
    let text: String
    let kind: Kind
    /// The script line an error points at.
    var line: Int?
}

/// Runs a script or a notebook cell: polls the engine for printed lines,
/// and when it has finished refreshes the tables it changed and opens the
/// tables it made.
@MainActor
final class ScriptRun: ObservableObject {
    @Published private(set) var running = false
    @Published private(set) var current: Int?

    /// Start a run; `onLine` gets each printed line as it arrives, and the
    /// finished poll is returned.
    func start(_ command: String, _ args: [String: Any], library: Library,
               onLine: @escaping (String) -> Void) async throws -> RunPoll {
        let started: RunStarted = try await Engine.call(command, args)
        running = true
        current = started.run
        defer { running = false; current = nil }
        while true {
            let poll: RunPoll = try await Engine.call("script_poll", ["run": started.run])
            poll.lines.forEach(onLine)
            if poll.done {
                library.merge(changed: poll.changed ?? [], new: poll.new_tables ?? [])
                // The last poll brought the script's changes into the tables.
                Autosaver.shared.schedule()
                return poll
            }
            try? await Task.sleep(nanoseconds: 80_000_000)
        }
    }

    func stop() {
        guard let current else { return }
        Task { try? await Engine.run("script_stop", ["run": current]) }
    }
}

extension Library {
    /// Show what a script did: changed tables read again, new tables opened
    /// as documents of their own.
    func merge(changed: [TableInfo], new: [TableInfo]) {
        for info in changed {
            for doc in documents {
                if let i = doc.tables.firstIndex(where: { $0.id == info.id }) { doc.tables[i] = info }
            }
            Task { await RowStore.shared.changed(info.id) }
        }
        for info in new {
            documents.append(OpenDocument(name: info.name, url: nil, isProject: false, tables: [info], scoped: false))
        }
    }

    /// The table a script should treat as current: the most recently opened.
    var lastTable: TableInfo? { documents.last?.tables.first }
}

/// The scripts folder: `.rhai` files in the app's Documents/Scripts, which
/// the Files app shows.
enum ScriptFolder {
    static var url: URL {
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let url = docs.appendingPathComponent("Scripts", isDirectory: true)
        try? FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    static func list() -> [URL] {
        let files = (try? FileManager.default.contentsOfDirectory(at: url, includingPropertiesForKeys: [.contentModificationDateKey])) ?? []
        return files.filter { $0.pathExtension.lowercased() == "rhai" }
            .sorted { $0.lastPathComponent.localizedStandardCompare($1.lastPathComponent) == .orderedAscending }
    }

    @MainActor private static var read: [URL: (date: Date?, size: Int?, text: String)] = [:]

    /// The script's text, read again only when the file changed.
    @MainActor
    static func text(_ file: URL) -> String {
        // A new URL, for one keeps the values it read before.
        let now = try? URL(fileURLWithPath: file.path).resourceValues(forKeys: [.contentModificationDateKey, .fileSizeKey])
        if let kept = read[file], kept.date == now?.contentModificationDate, kept.size == now?.fileSize { return kept.text }
        let text = (try? String(contentsOf: file, encoding: .utf8)) ?? ""
        read[file] = (now?.contentModificationDate, now?.fileSize, text)
        return text
    }

    /// A file name in the folder not yet used, from `name`.
    static func freeURL(_ name: String) -> URL {
        let base = name.trimmingCharacters(in: .whitespaces).isEmpty ? "Script" : fileName(name)
        var candidate = url.appendingPathComponent(base).appendingPathExtension("rhai")
        var n = 2
        while FileManager.default.fileExists(atPath: candidate.path) {
            candidate = url.appendingPathComponent("\(base) \(n)").appendingPathExtension("rhai")
            n += 1
        }
        return candidate
    }

    /// Copy a script picked in Files into the folder.
    static func importFile(_ picked: URL) throws -> URL {
        let scoped = picked.startAccessingSecurityScopedResource()
        defer { if scoped { picked.stopAccessingSecurityScopedResource() } }
        let text = try String(contentsOf: picked, encoding: .utf8)
        let out = freeURL(picked.deletingPathExtension().lastPathComponent)
        try text.write(to: out, atomically: true, encoding: .utf8)
        return out
    }
}

/// Script text typed and not yet saved, kept from the moment typing pauses:
/// it is back when the script (or New script) is opened again, whatever
/// closed the editor.
@MainActor
enum ScriptDrafts {
    private static let file: URL = {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        try? FileManager.default.createDirectory(at: base, withIntermediateDirectories: true)
        return base.appendingPathComponent("script-drafts.json")
    }()

    private static var drafts: [String: String] = {
        (try? Data(contentsOf: file)).flatMap { try? JSONDecoder().decode([String: String].self, from: $0) } ?? [:]
    }()

    /// A script's name among the drafts. The app's own folder moves with
    /// updates, so its files go by name.
    private static func key(_ home: ScriptHome) -> String {
        switch home {
        case .new: return "new"
        case .file(let url): return "file/\(url.lastPathComponent)"
        case .project(let url, let name): return "project/\(url.path)/\(name)"
        }
    }

    static func text(_ home: ScriptHome) -> String? { drafts[key(home)] }

    static func keep(_ home: ScriptHome, _ text: String) {
        guard drafts[key(home)] != text else { return }
        drafts[key(home)] = text
        write()
    }

    static func remove(_ home: ScriptHome) {
        if drafts.removeValue(forKey: key(home)) != nil { write() }
    }

    /// A new script that starts with text of its own takes the draft's
    /// place: what was typed before becomes a script in the folder.
    static func setAsideNew() {
        guard let text = drafts["new"] else { return }
        if (try? text.write(to: ScriptFolder.freeURL("Unsaved script"), atomically: true, encoding: .utf8)) != nil { remove(.new) }
    }

    private static func write() {
        if let data = try? JSONEncoder().encode(drafts) { try? data.write(to: file, options: .atomic) }
    }
}

/// Whether a recording runs, shared by the Scripts tab and its badge.
@MainActor
final class Recording: ObservableObject {
    @Published var on = false
    /// The script of the last recording, to open in the editor.
    @Published var finished: String?

    func start() async throws {
        try await Engine.run("record_start")
        on = true
    }

    func stop() async throws {
        let recorded: RecordedScript = try await Engine.call("record_stop")
        on = false
        finished = recorded.script
    }
}
