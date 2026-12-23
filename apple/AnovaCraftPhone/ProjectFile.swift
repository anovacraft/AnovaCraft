// A document's project in the engine (crates/app-agent/src/phone/project.rs):
// its notes, dashboards and file, and saving the whole project back (every
// table's data, row states and reports, with the dashboards, notes and
// notebooks the file holds).

import Foundation
import SwiftUI
import UniformTypeIdentifiers

struct DashboardSummary: Decodable, Hashable, Identifiable {
    let id: String
    let name: String
    let tiles: Int
}

struct ProjectInfo: Decodable {
    let key: String
    let name: String?
    let path: String?
    let notes: String
    let tables: [String]
    let dashboards: [DashboardSummary]
    let changed: Bool
}

struct Attached: Decodable {
    let project: String
    let info: ProjectInfo
}

struct WrittenPath: Decodable {
    let path: String
    /// A note for each report or dashboard tile a project file could not
    /// hold and left out (project saves only).
    let leftOut: [String]?

    enum CodingKeys: String, CodingKey {
        case path
        case leftOut = "left_out"
    }
}

extension UTType {
    /// An AnovaCraft project template (`.acrafttemplate`).
    static let anovaTemplate = UTType(exportedAs: "org.anovacraft.project-template")
}

extension OpenDocument {
    /// Make the document's tables one project in the engine (once, after
    /// opening), reading a project file's dashboards and notes.
    func attach() async {
        guard projectKey == nil, !tables.isEmpty else { return }
        var args: [String: Any] = ["tables": tables.map(\.id)]
        if let url, isProject { args["path"] = url.path }
        if let attached: Attached = try? await Engine.call("project_attach", args) {
            projectKey = attached.project
            project = attached.info
        }
    }

    /// Read the project's parts again (after a change).
    func reloadProject() async {
        guard let projectKey else { return }
        if let info: ProjectInfo = try? await Engine.call("project", ["project": projectKey]) { project = info }
    }

    /// Something not yet written to the file.
    var hasUnsaved: Bool { unsaved > 0 || (project?.changed ?? false) || tables.contains { $0.changed == true } }

    /// Write the whole project to its file (Save). Returns a note for each
    /// report or dashboard tile the file could not hold and left out.
    func saveProject() async throws -> [String] {
        await attach()
        guard let projectKey else { throw EngineError(message: "The project could not be prepared for saving.") }
        guard isProject, let target = url else { throw EngineError(message: "Choose where to save the project.") }
        let path = target.path
        let written: WrittenPath = try await coordinatedWrite(target) {
            let args = try JSONSerialization.data(withJSONObject: ["project": projectKey, "path": path])
            let data = try Engine.callNow("save_project", String(data: args, encoding: .utf8) ?? "{}")
            return try JSONDecoder().decode(WrittenPath.self, from: data)
        }
        for t in tables { await refresh(t.id) }
        await reloadProject()
        return written.leftOut ?? []
    }

    /// The whole project written to a temporary file named `name`, for the
    /// file exporter (Save as), and a note for each report or dashboard tile
    /// the file could not hold. Nothing counts as saved until `placed(at:)`.
    func projectFileCopy(named name: String) async throws -> (url: URL, leftOut: [String]) {
        await attach()
        guard let projectKey else { throw EngineError(message: "The project could not be prepared for saving.") }
        let out = temporaryFile("\(name).acraft")
        let written: WrittenPath = try await Engine.call("project_copy", ["project": projectKey, "path": out.path])
        return (out, written.leftOut ?? [])
    }

    /// The exporter placed the project's copy at `new`: the document belongs
    /// to that file from now on.
    func placed(at new: URL) async throws {
        guard let projectKey else { return }
        let info: ProjectInfo = try await Engine.call("project_placed", ["project": projectKey, "path": new.path])
        moved(to: new)
        project = info
        for t in tables { await refresh(t.id) }
    }

    /// A template of the project (its reports, graphs, dashboards and
    /// scripts without the data) in a temporary file.
    func templateCopy() async throws -> URL {
        await attach()
        guard let projectKey else { throw EngineError(message: "The project could not be prepared.") }
        let base = (name as NSString).deletingPathExtension
        let out = temporaryFile("\(base).acrafttemplate")
        let _: WrittenPath = try await Engine.call("save_template", ["project": projectKey, "path": out.path])
        return out
    }

    func setNotes(_ text: String) async {
        await attach()
        guard let projectKey else { return }
        if let info: ProjectInfo = try? await Engine.call("set_notes", ["project": projectKey, "text": text]) { project = info }
    }

    /// Add newly opened tables to this project.
    func adopt(_ new: [TableInfo]) async throws {
        await attach()
        guard let projectKey else { return }
        let info: ProjectInfo = try await Engine.call("add_tables", ["project": projectKey, "tables": new.map(\.id)])
        tables.append(contentsOf: new.filter { table($0.id) == nil })
        project = info
    }

    /// Take a table out of the project (and close it).
    func removeTable(_ id: String) async throws {
        await attach()
        guard let projectKey else { return }
        let info: ProjectInfo = try await Engine.call("remove_table", ["project": projectKey, "table": id])
        tables.removeAll { $0.id == id }
        project = info
    }
}

/// A file the exporter writes as it is (any type).
struct ExportedFile: FileDocument {
    static var readableContentTypes: [UTType] { [.data] }
    let url: URL

    init(url: URL) { self.url = url }

    init(configuration: ReadConfiguration) throws {
        throw EngineError(message: "Not used for reading.")
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        try FileWrapper(url: url)
    }
}

/// A file made in the temporary folder, waiting for the exporter.
struct PendingExport: Identifiable {
    let id = UUID()
    let url: URL
    var type: UTType { UTType(filenameExtension: url.pathExtension) ?? .data }
}

extension View {
    /// Show the file exporter for `pending` (set it to export a file).
    func exporting(_ pending: Binding<PendingExport?>, done: @escaping (URL) -> Void = { _ in }) -> some View {
        fileExporter(
            isPresented: Binding(get: { pending.wrappedValue != nil }, set: { if !$0 { pending.wrappedValue = nil } }),
            document: pending.wrappedValue.map { ExportedFile(url: $0.url) },
            contentType: pending.wrappedValue?.type ?? .data,
            defaultFilename: pending.wrappedValue?.url.lastPathComponent
        ) { result in
            if case let .success(url) = result { done(url) }
            pending.wrappedValue = nil
        }
    }
}

/// `name` as a file name: a slash (in a column called "Counts/s", say) would
/// name a folder.
func fileName(_ name: String) -> String { name.replacingOccurrences(of: "/", with: "-") }

/// A temporary file named `name` (any earlier one removed).
func temporaryFile(_ name: String) -> URL {
    let url = FileManager.default.temporaryDirectory.appendingPathComponent(fileName(name))
    try? FileManager.default.removeItem(at: url)
    return url
}
