// What the iPhone app has open and has opened before: projects and data files
// (by security-scoped bookmark, so iCloud Drive files reopen in place), the
// sample datasets, and the navigation path of the Projects tab.

import Foundation
import SwiftUI
import UniformTypeIdentifiers

extension UTType {
    /// An AnovaCraft project (`.acraft`), declared in Info.plist.
    static let anovaProject = UTType(exportedAs: "org.anovacraft.project")

    /// Everything the Open button offers.
    static var openable: [UTType] {
        var types: [UTType] = [.anovaProject, .commaSeparatedText, .tabSeparatedText, .plainText, .json]
        for id in ["org.openxmlformats.spreadsheetml.sheet", "com.microsoft.excel.xls", "org.oasis-open.opendocument.spreadsheet"] {
            if let t = UTType(id) { types.append(t) }
        }
        return types + moreOpenable
    }
}

/// A file opened before, listed under Recent.
struct RecentFile: Codable, Hashable, Identifiable {
    let name: String
    let bookmark: Data
    var opened: Date
    var id: Data { bookmark }
}

/// Where the Projects tab can go.
enum Route: Hashable {
    case document(UUID)
    case table(UUID, String)
    case report(UUID, String, Int)
    case data(String)
    case samples
    /// The samples of one topic.
    case sampleTopic(String)
    /// A quick analysis form as a pushed screen (the screenshot tour uses it).
    case quickForm(UUID, String, String)
    /// The graph builder on a table: a new graph, or graph report `Int`.
    case graph(UUID, String, Int?)
    case dashboard(UUID, String)
    /// A new dashboard's setup page: pick its reports and texts.
    case newDashboard(UUID)
    case notes(UUID)
    /// A project's folders.
    case folders(UUID)
    case figurePage
}

/// The pages of the tab a view is shown in: reports and tables open under
/// Projects, Analyze and Scripts alike, and what they lead to opens there.
private struct TabPagesKey: EnvironmentKey {
    static let defaultValue: Binding<NavigationPath>? = nil
}

extension EnvironmentValues {
    var tabPages: Binding<NavigationPath>? {
        get { self[TabPagesKey.self] }
        set { self[TabPagesKey.self] = newValue }
    }
}

/// One open project, data file or sample: its tables in the engine.
@MainActor
final class OpenDocument: ObservableObject, Identifiable {
    let id = UUID()
    @Published private(set) var name: String
    /// The file, when it came from one (not for a sample).
    @Published private(set) var url: URL?
    /// A project file, which reports can be saved back into.
    @Published private(set) var isProject: Bool
    @Published var tables: [TableInfo]
    /// The document's project in the engine (ProjectFile.swift).
    var projectKey: String?
    /// Its notes, dashboards and file.
    @Published var project: ProjectInfo?
    /// The choices its data file was opened with (JSON), to open it the
    /// same way at the next launch.
    var openChoices: Data?
    private var scoped = false

    init(name: String, url: URL?, isProject: Bool, tables: [TableInfo], scoped: Bool) {
        self.name = name
        self.url = url
        self.isProject = isProject
        self.tables = tables
        self.scoped = scoped
    }

    /// Reports run here and not yet saved.
    var unsaved: Int { tables.reduce(0) { $0 + $1.added } }

    func table(_ id: String) -> TableInfo? { tables.first { $0.id == id } }

    /// Read a table's list of reports again (after a run).
    func refresh(_ table: String) async {
        do {
            let info: TableInfo = try await Engine.call("table", ["table": table])
            if let i = tables.firstIndex(where: { $0.id == table }) { tables[i] = info }
        } catch {}
    }

    /// Save as: the document now belongs to the project file at `new`.
    func moved(to new: URL) {
        let opened = new.startAccessingSecurityScopedResource()
        if scoped, let url { url.stopAccessingSecurityScopedResource() }
        scoped = opened
        url = new
        name = new.lastPathComponent
        isProject = true
        // They were for the data file it came from.
        openChoices = nil
    }

    /// Release the tables in the engine and the file's access.
    func close() async {
        if let projectKey { try? await Engine.run("detach_project", ["project": projectKey]) }
        try? await Engine.run("close", ["tables": tables.map(\.id)])
        for t in tables {
            RowStore.shared.forget(t.id)
            ColumnStore.shared.clear(t.id)
        }
        if scoped, let url { url.stopAccessingSecurityScopedResource() }
        scoped = false
    }
}

/// Run `body` while the file at `url` is held for writing, so iCloud Drive
/// does not sync it half-written.
func coordinatedWrite<T>(_ url: URL, _ body: @escaping () throws -> T) async throws -> T {
    try await Task.detached(priority: .userInitiated) {
        var coordinationError: NSError?
        var result: Result<T, Error> = .failure(EngineError(message: "The file could not be written."))
        NSFileCoordinator().coordinate(writingItemAt: url, options: .forMerging, error: &coordinationError) { _ in
            result = Result { try body() }
        }
        if let coordinationError { throw coordinationError }
        return try result.get()
    }.value
}

@MainActor
final class Library: ObservableObject {
    @Published var documents: [OpenDocument] = []
    @Published var recents: [RecentFile] = []
    @Published var path = NavigationPath()
    @Published var failure: String?
    @Published var busy = false
    /// A data file waiting for the person's choices (OpenPreview.swift).
    @Published var previewing: PreviewRequest?
    /// A picture to open, waiting for its choices.
    @Published var picture: PictureRequest?

    /// Open `page` on the tab whose pages are `pages` (nil: Projects).
    func push<V: Hashable>(_ page: V, on pages: Binding<NavigationPath>?) {
        if let pages { pages.wrappedValue.append(page) } else { path.append(page) }
    }

    private let recentsKey = "phone.recentFiles"

    init() {
        if let data = UserDefaults.standard.data(forKey: recentsKey),
           let list = try? JSONDecoder().decode([RecentFile].self, from: data) {
            recents = list
        }
    }

    func document(_ id: UUID) -> OpenDocument? { documents.first { $0.id == id } }

    /// The open document holding table `table`.
    func owner(of table: String) -> OpenDocument? { documents.first { $0.table(table) != nil } }

    /// Every open table, for the Analyze tab.
    var allTables: [(OpenDocument, TableInfo)] {
        documents.flatMap { d in d.tables.map { (d, $0) } }
    }

    /// Open a file the person picked or sent to the app, and show it.
    func open(_ url: URL) async {
        // What was open last time comes back first, so a file among it is
        // not opened twice.
        await Autosaver.shared.finishRestoring()
        busy = true
        defer { busy = false }
        let scoped = url.startAccessingSecurityScopedResource()
        do {
            // A file already open is shown, not opened twice.
            if let existing = documents.first(where: { $0.url?.standardizedFileURL == url.standardizedFileURL }) {
                if scoped { url.stopAccessingSecurityScopedResource() }
                show(existing)
                return
            }
            if PictureRequest.isPicture(url) {
                picture = PictureRequest(url: url, scoped: scoped, into: nil)
                return
            }
            if let request = await previewIfNeeded(url, scoped: scoped) {
                previewing = request
                return
            }
            let opened: Opened = try await Engine.call("open", ["path": url.path])
            let doc = OpenDocument(name: url.lastPathComponent, url: url, isProject: opened.project ?? false,
                                   tables: opened.tables, scoped: scoped)
            documents.append(doc)
            await doc.attach()
            remember(url)
            show(doc)
        } catch {
            if scoped { url.stopAccessingSecurityScopedResource() }
            failure = error.localizedDescription
        }
    }

    /// Open a file from the Recent list.
    func open(_ recent: RecentFile) async {
        var stale = false
        guard let url = try? URL(resolvingBookmarkData: recent.bookmark, bookmarkDataIsStale: &stale) else {
            failure = "\(recent.name) can no longer be found. It may have been moved or deleted."
            recents.removeAll { $0 == recent }
            saveRecents()
            return
        }
        await open(url)
    }

    func openSample(_ sample: SampleInfo) async {
        busy = true
        defer { busy = false }
        do {
            let opened: Opened = try await Engine.call("open_sample", ["name": sample.name])
            let short = sample.name.components(separatedBy: " — ").first ?? sample.name
            let doc = OpenDocument(name: short, url: nil, isProject: false, tables: opened.tables, scoped: false)
            documents.append(doc)
            await doc.attach()
            show(doc)
        } catch {
            failure = error.localizedDescription
        }
    }

    /// Open the sample project the engine wrote at `path`.
    func openSampleProject(_ path: String, name: String) async throws {
        busy = true
        defer { busy = false }
        guard await reopen(copy: URL(fileURLWithPath: path), name: name, own: nil, isProject: false, changed: false),
              let doc = documents.last else {
            throw EngineError(message: "The sample project could not be opened.")
        }
        show(doc)
    }

    func close(_ doc: OpenDocument) async {
        await doc.close()
        documents.removeAll { $0.id == doc.id }
        path = NavigationPath()
    }

    /// After Undo or Redo: tables it closed leave their documents (one left
    /// with none closes), tables it opened again come back to theirs, and
    /// the others are read again.
    func follow(tables: [String], closed: [String]) async {
        for doc in documents {
            let before = Set(doc.tables.map(\.id))
            doc.tables.removeAll { closed.contains($0.id) }
            await doc.reloadProject()
            for id in doc.project?.tables ?? [] where doc.table(id) == nil {
                if let info: TableInfo = try? await Engine.call("table", ["table": id]) { doc.tables.append(info) }
            }
            for id in tables where before.contains(id) { await doc.refresh(id) }
        }
        documents.removeAll { $0.tables.isEmpty }
        for id in tables where owner(of: id) == nil {
            guard let info: TableInfo = try? await Engine.call("table", ["table": id]) else { continue }
            let doc = OpenDocument(name: info.name, url: nil, isProject: false, tables: [info], scoped: false)
            documents.append(doc)
            await doc.attach()
        }
    }

    /// Push the document's screen, so it slides in like any other page.
    private func show(_ doc: OpenDocument) {
        withAnimation { path.append(Route.document(doc.id)) }
    }

    func remember(_ url: URL) {
        guard let bookmark = try? url.bookmarkData(options: [], includingResourceValuesForKeys: nil, relativeTo: nil) else { return }
        let file = url.resolvingSymlinksInPath()
        recents.removeAll { old in
            guard old.name == url.lastPathComponent else { return false }
            var stale = false
            let place = try? URL(resolvingBookmarkData: old.bookmark, bookmarkDataIsStale: &stale)
            // One that can no longer be found makes way too.
            return place.map { $0.resolvingSymlinksInPath() == file } ?? true
        }
        recents.insert(RecentFile(name: url.lastPathComponent, bookmark: bookmark, opened: Date()), at: 0)
        recents = Array(recents.prefix(20))
        saveRecents()
    }

    func forget(_ recent: RecentFile) {
        recents.removeAll { $0 == recent }
        saveRecents()
    }

    private func saveRecents() {
        if let data = try? JSONEncoder().encode(recents) {
            UserDefaults.standard.set(data, forKey: recentsKey)
        }
    }
}
