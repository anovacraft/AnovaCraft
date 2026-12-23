// Autosave on the iPhone: a few seconds after each change, and whenever the
// app leaves the screen, every open document is written to a copy in
// Application Support/Autosave, with a list of what was open. If the app is
// closed or crashes, the next launch opens them again as they were, each
// still belonging to its own file and still marked unsaved.

import SwiftUI

/// One open document as the autosave list records it.
private struct AutosaveEntry: Codable {
    /// The copy's file name in the autosave folder (nil: reopen the
    /// document's own file, which holds everything).
    var copy: String?
    var name: String
    /// A bookmark to the document's own file, if it came from one.
    var bookmark: Data?
    var isProject: Bool
    /// Something in it was not saved to its own file.
    var changed: Bool
    /// The choices a data file was opened with (`OpenDocument.openChoices`).
    var choices: Data?
}

private struct AutosaveResult: Decodable {
    let path: String
    let changed: Bool
}

@MainActor
final class Autosaver {
    static let shared = Autosaver()

    /// The open documents.
    weak var library: Library?
    private var pending: Task<Void, Never>?
    private var saving = false
    private var again = false
    private var restoring = false
    private var restored = false

    /// Engine commands that only read, which need no autosave.
    nonisolated static let reads: Set<String> = [
        "rows", "table", "project", "plot", "report", "samples", "forms",
        "levels", "script_functions", "figure_page", "distinct_values", "column", "surface", "subsets",
        "row_styles", "row_states", "report_options", "report_columns", "report_actions", "report_script", "duplicate_needs",
        "sample_projects", "sample_project", "preview_design", "preview_data", "prefill_form",
        "lineage", "image_range", "image_columns", "graph_picture", "graph_open", "formula_preview",
        "formula_functions", "explorer", "designs", "database_tables", "database_kinds", "data_forms",
        "dashboard_plot", "dashboard", "bootstrap_choices", "script_poll", "open_preview", "template_info",
        "project_scripts", "autosave_project", "project_copy", "project_relink", "export_report", "export_reports",
        "export_data", "export_image", "graph_export", "dashboard_export", "notebook_as_script",
        "explain_options", "several", "several_best", "several_figure", "explorer_figure", "scene_figure",
        "image_preview", "report_scope", "curve_templates", "project_folders", "crash_reports",
        "remove_crash_reports", "form_script", "form_switches", "batch_stop", "dashboard_publish",
        "copy_cells", "find_cell", "heading_charts", "heading_rows",
        "plot_settings", "copy_plot_style", "point_info", "hover_columns",
        "graph_hit", "graph_pipeline_save", "graph_pipeline_open", "scatter3d", "contour_style",
        "report_settings_kinds", "report_settings", "edit_analysis",
    ]

    private var folder: URL {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        let dir = base.appendingPathComponent("Autosave", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    private var listURL: URL { folder.appendingPathComponent("open-documents.json") }

    /// Called after an engine command that may have changed something:
    /// save a few seconds later, once changes pause.
    nonisolated static func changed(by command: String) {
        guard !reads.contains(command) else { return }
        Task { @MainActor in shared.schedule() }
    }

    func schedule() {
        guard restored else { return }
        pending?.cancel()
        pending = Task { [weak self] in
            try? await Task.sleep(nanoseconds: 3_000_000_000)
            guard !Task.isCancelled else { return }
            await self?.saveNow()
        }
    }

    /// Write every open document now (also when the app leaves the screen).
    func saveNow() async {
        guard restored, let library else { return }
        if saving { again = true; return }
        saving = true
        defer { saving = false }
        repeat {
            again = false
            await save(library)
        } while again
    }

    private func save(_ library: Library) async {
        var entries: [AutosaveEntry] = []
        for doc in library.documents {
            await doc.attach()
            await doc.reloadProject()
            let changed = doc.hasUnsaved
            var entry = AutosaveEntry(copy: nil, name: doc.name,
                                      bookmark: doc.url.flatMap { try? $0.bookmarkData() },
                                      isProject: doc.isProject, changed: changed, choices: doc.openChoices)
            if (changed || doc.url == nil), let key = doc.projectKey {
                let file = "\(doc.id.uuidString).acraft"
                let path = folder.appendingPathComponent(file).path
                if let result: AutosaveResult = try? await Engine.call("autosave_project", ["project": key, "path": path]) {
                    entry.copy = file
                    entry.changed = result.changed
                } else if FileManager.default.fileExists(atPath: path) {
                    // This copy could not be written: the last one stays.
                    entry.copy = file
                }
            }
            if entry.copy != nil || entry.bookmark != nil { entries.append(entry) }
        }
        guard let data = try? JSONEncoder().encode(entries),
              (try? data.write(to: listURL, options: .atomic)) != nil else { return }
        // Copies of documents no longer open go.
        let keep = Set(entries.compactMap(\.copy) + [listURL.lastPathComponent])
        for name in (try? FileManager.default.contentsOfDirectory(atPath: folder.path)) ?? [] where !keep.contains(name) {
            try? FileManager.default.removeItem(at: folder.appendingPathComponent(name))
        }
    }

    /// Wait until the documents of the last time are open again.
    func finishRestoring() async {
        while !restored && Demo.screen == nil { try? await Task.sleep(nanoseconds: 50_000_000) }
    }

    /// At launch: open again what was open when the app last stopped.
    func restore(into library: Library) async {
        guard !restored, !restoring else { return }
        restoring = true
        self.library = library
        defer { restored = true; restoring = false }
        guard let data = try? Data(contentsOf: listURL),
              let entries = try? JSONDecoder().decode([AutosaveEntry].self, from: data) else { return }
        var failed: [String] = []
        var lost: [String] = []
        var gone: [String] = []
        for entry in entries {
            var stale = false
            let own = entry.bookmark.flatMap { try? URL(resolvingBookmarkData: $0, bookmarkDataIsStale: &stale) }
            if let copy = entry.copy {
                let file = folder.appendingPathComponent(copy)
                if await !library.reopen(copy: file, name: entry.name, own: own,
                                         isProject: entry.isProject, changed: entry.changed) {
                    if setAside(file, named: entry.name) { failed.append("“\(entry.name)”") } else { lost.append("“\(entry.name)”") }
                }
            } else if own == nil {
                gone.append("“\(entry.name)”")
            } else if let own, await !library.reopen(file: own, choices: entry.isProject ? nil : entry.choices) {
                gone.append("“\(entry.name)”")
            }
        }
        var messages: [String] = []
        if !failed.isEmpty {
            messages.append("\(failed.joined(separator: ", ")) could not be reopened. The autosaved copies are in the Files app, in AnovaCraft ▸ Recovered.")
        }
        if !lost.isEmpty { messages.append("The autosaved copy of \(lost.joined(separator: ", ")) could not be found.") }
        if !gone.isEmpty { messages.append("\(gone.joined(separator: ", ")) could not be opened again. The file may have been moved or deleted.") }
        if !messages.isEmpty { library.failure = messages.joined(separator: "\n") }
    }

    /// Move a copy that did not reopen to Documents/Recovered, which the
    /// Files app shows, before the next save clears the autosave folder.
    private func setAside(_ copy: URL, named name: String) -> Bool {
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let dir = docs.appendingPathComponent("Recovered", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let base = fileName((name as NSString).deletingPathExtension)
        var target = dir.appendingPathComponent(base).appendingPathExtension("acraft")
        var n = 2
        while FileManager.default.fileExists(atPath: target.path) {
            target = dir.appendingPathComponent("\(base) \(n)").appendingPathExtension("acraft")
            n += 1
        }
        return (try? FileManager.default.moveItem(at: copy, to: target)) != nil
    }
}

extension Library {
    /// Open an unchanged document's own file again, with the choices it was
    /// opened with. False when it cannot be read.
    func reopen(file url: URL, choices: Data?) async -> Bool {
        let scoped = url.startAccessingSecurityScopedResource()
        let options = choices.flatMap { try? JSONSerialization.jsonObject(with: $0) }
        let opened: Opened?
        if let options {
            opened = try? await Engine.call("open_with", ["path": url.path, "options": options])
        } else {
            opened = try? await Engine.call("open", ["path": url.path])
        }
        guard let opened, !opened.tables.isEmpty else {
            if scoped { url.stopAccessingSecurityScopedResource() }
            return false
        }
        let doc = OpenDocument(name: url.lastPathComponent, url: url, isProject: opened.project ?? false,
                               tables: opened.tables, scoped: scoped)
        doc.openChoices = choices
        documents.append(doc)
        await doc.attach()
        return true
    }

    /// Open an autosaved copy as the document it was: its own file (if
    /// any), its name, and whether it held unsaved work. False when the copy
    /// cannot be read.
    func reopen(copy: URL, name: String, own: URL?, isProject: Bool, changed: Bool) async -> Bool {
        guard let opened: Opened = try? await Engine.call("open", ["path": copy.path]), !opened.tables.isEmpty else { return false }
        // A project whose file can no longer be found needs a new place.
        let isProject = isProject && own != nil
        let scoped = own?.startAccessingSecurityScopedResource() ?? false
        let doc = OpenDocument(name: name, url: own, isProject: isProject, tables: opened.tables, scoped: scoped)
        documents.append(doc)
        if let attached: Attached = try? await Engine.call("project_attach", ["tables": opened.tables.map(\.id), "path": copy.path]) {
            doc.projectKey = attached.project
            var args: [String: Any] = ["project": attached.project, "changed": changed]
            args["path"] = (isProject ? own?.path : nil) ?? NSNull()
            doc.project = (try? await Engine.call("project_relink", args)) ?? attached.info
        }
        return true
    }
}

/// Saves when the app leaves the screen, and reopens autosaved work at launch.
struct AutosaveSupport: ViewModifier {
    @EnvironmentObject private var library: Library
    @Environment(\.scenePhase) private var phase

    func body(content: Content) -> some View {
        content
            .task {
                if Demo.screen == nil { await Autosaver.shared.restore(into: library) }
            }
            .onChange(of: phase) { now in
                guard now != .active else { return }
                let time = BackgroundTime()
                Task {
                    await Autosaver.shared.saveNow()
                    time.end()
                }
            }
    }
}

/// Time asked of iOS to finish saving once the app has left the screen,
/// given back when done or when iOS wants it back (it ends an app that
/// keeps it).
@MainActor
private final class BackgroundTime {
    private var task = UIBackgroundTaskIdentifier.invalid

    init() {
        task = UIApplication.shared.beginBackgroundTask(withName: "Autosave") { [weak self] in
            MainActor.assumeIsolated { self?.end() }
        }
    }

    func end() {
        guard task != .invalid else { return }
        UIApplication.shared.endBackgroundTask(task)
        task = .invalid
    }
}
