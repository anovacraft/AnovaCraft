// The Scripts tab: recording actions as a script, the script editor, the
// scripts folder and the scripts kept in open projects, notebooks, and
// formula columns. `scriptsSupport` (on the tab view) shares the notebook
// store, the recording and the tab's navigation, and offers to run the
// scripts a project keeps for when it opens.

import SwiftUI

/// The Scripts tab's navigation, so other places can open a script in it.
@MainActor
final class ScriptsNavigator: ObservableObject {
    @Published var path = NavigationPath()
}

/// A screen the Scripts tab pushes.
enum ScriptRoute: Hashable {
    /// A script, its source, whether to run it at once, and the table it
    /// runs on (nil: the default).
    case editor(ScriptHome, String, Bool, String? = nil)
    case notebook(UUID, String)
    case formula(UUID, String)
    /// Run a script once per data file in a folder.
    case batch
}

struct ScriptsSupport: ViewModifier {
    @EnvironmentObject private var library: Library
    @Binding var tab: Int
    let scriptsTab: Int
    @StateObject private var notebooks = NotebookStore()
    @StateObject private var recording = Recording()
    @StateObject private var navigator = ScriptsNavigator()
    @State private var asked: Set<UUID> = []
    /// Projects just opened whose scripts are offered, one at a time.
    @State private var offers: [(OpenDocument, [KeptScript])] = []
    @State private var offering = false

    func body(content: Content) -> some View {
        content
            .environmentObject(notebooks)
            .environmentObject(recording)
            .environmentObject(navigator)
            .onChange(of: library.documents.map(\.id)) { _ in Task { await checkNewProjects() } }
            .confirmationDialog(offerTitle, isPresented: Binding(get: { offering }, set: { if !$0 { nextOffer() } }),
                                titleVisibility: .visible) {
                if let (doc, scripts) = offers.first {
                    Button("Run") { Task { await run(scripts, on: doc) } }
                    Button("Show in Scripts") {
                        if let first = scripts.first, let url = doc.url {
                            navigator.path = NavigationPath()
                            navigator.path.append(ScriptRoute.editor(.project(url, first.name), first.source, false))
                            tab = scriptsTab
                        }
                    }
                    Button("Don't run", role: .cancel) {}
                }
            } message: {
                if let (_, scripts) = offers.first { Text(scripts.map(\.name).joined(separator: ", ")) }
            }
    }

    private var offerTitle: String {
        guard let (doc, scripts) = offers.first else { return "" }
        return scripts.count == 1 ? "Run the script kept in \(doc.name)?" : "Run the \(scripts.count) scripts kept in \(doc.name)?"
    }

    /// One offer was answered: the next is shown once its dialog has gone.
    private func nextOffer() {
        guard offering else { return }
        offering = false
        Task {
            try? await Task.sleep(nanoseconds: 600_000_000)
            if !offers.isEmpty { offers.removeFirst() }
            offering = !offers.isEmpty
        }
    }

    private func checkNewProjects() async {
        for doc in library.projectDocuments where !asked.contains(doc.id) {
            asked.insert(doc.id)
            guard let url = doc.url,
                  let kept: ProjectScripts = try? await Engine.call("project_scripts", ["path": url.path]) else { continue }
            let onOpen = kept.scripts.filter(\.run_on_open)
            if !onOpen.isEmpty {
                offers.append((doc, onOpen))
                if offers.count == 1 { offering = true }
            }
        }
    }

    private func run(_ scripts: [KeptScript], on doc: OpenDocument) async {
        let runner = ScriptRun()
        for script in scripts {
            var args: [String: Any] = ["source": script.source]
            if let t = doc.tables.first?.id { args["table"] = t }
            do {
                let done = try await runner.start("script_start", args, library: library) { _ in }
                if let e = done.error, !e.stopped {
                    library.failure = "\(script.name): " + (e.line.map { "line \($0): " } ?? "") + e.message
                    return
                }
            } catch {
                library.failure = error.localizedDescription
                return
            }
        }
    }
}

/// The screens of the Scripts tab, which other tabs can push too (Run
/// script on a table's screen).
struct ScriptDestinations: ViewModifier {
    @EnvironmentObject private var library: Library

    func body(content: Content) -> some View {
        content.navigationDestination(for: ScriptRoute.self) { route in
            switch route {
            case .editor(let home, let source, let run, let table):
                ScriptEditorScreen(home: home, source: source, runOnAppear: run, table: table)
            case .notebook(let id, let name):
                if let doc = library.document(id) { NotebookScreen(doc: doc, name: name) } else { Gone() }
            case .formula(let id, let table):
                if let info = library.document(id)?.table(table) {
                    FormulaEditorScreen(table: info, column: nil)
                } else { Gone() }
            case .batch:
                BatchRunScreen()
            }
        }
    }
}

/// The table a script or notebook runs on, always in view under the
/// screen's title: tap to pick another. Tables of documents with several
/// tables, or named unlike their document, show the document's name too.
struct RunsOnMenu: View {
    let title: String
    let tables: [(OpenDocument, TableInfo)]
    let current: TableInfo?
    let pick: (String) -> Void

    static func label(_ doc: OpenDocument, _ table: TableInfo) -> String {
        doc.tables.count == 1 && (table.name == doc.name || doc.name.hasPrefix(table.name)) ? table.name : "\(doc.name) · \(table.name)"
    }

    /// Each table's label; the same file open twice gets (2), (3), … so
    /// the entries can be told apart.
    private var labels: [String: String] {
        var seen: [String: Int] = [:]
        var out: [String: String] = [:]
        for (doc, t) in tables {
            let base = Self.label(doc, t)
            let n = (seen[base] ?? 0) + 1
            seen[base] = n
            out[t.id] = n == 1 ? base : "\(base) (\(n))"
        }
        return out
    }

    private var currentLabel: String {
        guard let current, let label = labels[current.id] else { return "no open table" }
        return label
    }

    var body: some View {
        VStack(spacing: 1) {
            Text(title).font(.headline).lineLimit(1)
            if tables.count < 2 {
                runsOn
            } else {
                Menu {
                    Picker("Runs on", selection: Binding(get: { current?.id ?? "" }, set: pick)) {
                        let names = self.labels
                        ForEach(tables, id: \.1.id) { _, t in Text(names[t.id] ?? t.name).tag(t.id) }
                    }
                } label: {
                    HStack(spacing: 3) {
                        runsOn
                        Icon(name: "chevron-down", size: 10).foregroundStyle(Color.secondary)
                    }
                }
                .accessibilityLabel("Runs on \(currentLabel)")
                .accessibilityHint("Picks the table the script treats as current")
            }
        }
        // Between the toolbar's buttons: long names are shortened in the
        // middle rather than running under them.
        .frame(maxWidth: max(UIScreen.main.bounds.width - 200, 140))
    }

    private var runsOn: some View {
        Text("Runs on \(currentLabel)")
            .font(.caption)
            .foregroundStyle(Color.secondary)
            .lineLimit(1)
            .truncationMode(.middle)
    }
}

extension View {
    func scriptDestinations() -> some View { modifier(ScriptDestinations()) }

    func scriptsSupport(tab: Binding<Int>, scriptsTab: Int) -> some View {
        modifier(ScriptsSupport(tab: tab, scriptsTab: scriptsTab))
    }
}

/// The Scripts tab with its tab-bar item, marked while a recording runs.
struct ScriptsTabEntry: View {
    @EnvironmentObject private var recording: Recording

    var body: some View {
        ScriptsTab()
            .tabItem { Label { Text("Scripts") } icon: { Image("lucide-file-code") } }
            .badge(recording.on ? Text("●") : nil)
    }
}

struct ScriptsTab: View {
    @EnvironmentObject private var library: Library
    @EnvironmentObject private var notebooks: NotebookStore
    @EnvironmentObject private var recording: Recording
    @EnvironmentObject private var navigator: ScriptsNavigator
    @State private var files: [URL] = []
    @State private var kept: [UUID: [KeptScript]] = [:]
    @State private var importing = false
    @State private var removing: URL?
    /// A script to keep in a project that has one of the same name.
    @State private var replacing: Keep?

    private struct Keep {
        let name: String
        let source: String
        let project: URL
    }

    var body: some View {
        NavigationStack(path: $navigator.path) {
            List {
                Section {
                    if recording.on {
                        Button {
                            Task {
                                do {
                                    try await recording.stop()
                                    if let script = recording.finished {
                                        navigator.path.append(ScriptRoute.editor(.new, script, false))
                                    }
                                } catch { library.failure = error.localizedDescription }
                            }
                        } label: {
                            RowLabel("Stop recording", icon: "square")
                        }
                    } else {
                        Button {
                            Task {
                                do { try await recording.start() } catch { library.failure = error.localizedDescription }
                            }
                        } label: {
                            RowLabel("Record actions", icon: "circle-dot")
                        }
                    }
                } footer: {
                    if recording.on { Text("⏺ Recording") }
                }

                Section("Scripts") {
                    NavigationLink(value: ScriptRoute.editor(.new, "", false)) {
                        RowLabel("New script", icon: "plus")
                    }
                    Button { importing = true } label: {
                        RowLabel("Open from Files", icon: "folder-open")
                    }
                    NavigationLink(value: ScriptRoute.batch) {
                        RowLabel("Run script over a folder", icon: "folder")
                    }
                    ForEach(files, id: \.self) { url in
                        let source = ScriptFolder.text(url)
                        NavigationLink(value: ScriptRoute.editor(.file(url), source, false)) {
                            ScriptRow(name: url.deletingPathExtension().lastPathComponent, source: source)
                        }
                        .contextMenu {
                            Button("Run") { navigator.path.append(ScriptRoute.editor(.file(url), source, true)) }
                            if !library.projectDocuments.isEmpty {
                                Menu("Keep in project") {
                                    ForEach(library.projectDocuments) { doc in
                                        Button(doc.name) { keep(url, source: source, in: doc) }
                                    }
                                }
                            }
                        }
                        .swipeActions { Button("Delete", role: .destructive) { removing = url } }
                    }
                }

                ForEach(library.projectDocuments) { doc in
                    if let scripts = kept[doc.id], !scripts.isEmpty, let url = doc.url {
                        Section("Kept in \(doc.name)") {
                            ForEach(scripts) { script in
                                NavigationLink(value: ScriptRoute.editor(.project(url, script.name), script.source, false)) {
                                    ScriptRow(name: script.name, source: script.source, runsOnOpen: script.run_on_open)
                                }
                                .contextMenu {
                                    Button("Run") { navigator.path.append(ScriptRoute.editor(.project(url, script.name), script.source, true)) }
                                    Button(script.run_on_open ? "Don't offer to run on open" : "Offer to run on open") {
                                        Task {
                                            try? await keepScript(url, name: script.name, source: script.source, runOnOpen: !script.run_on_open)
                                            await reloadKept()
                                        }
                                    }
                                }
                                .swipeActions {
                                    Button("Remove", role: .destructive) { remove(script.name, from: url) }
                                }
                            }
                        }
                    }
                }

                if !library.documents.isEmpty {
                    Section("Notebooks") {
                        ForEach(library.documents) { doc in
                            ForEach(notebooks.list(doc), id: \.name) { nb in
                                NavigationLink(value: ScriptRoute.notebook(doc.id, nb.name)) {
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(nb.name).font(.body.weight(.semibold))
                                        Text(doc.isProject ? doc.name : "\(doc.name) · not a project file, not saved")
                                            .font(.subheadline).foregroundStyle(Color.secondary)
                                    }
                                }
                            }
                        }
                        Menu {
                            ForEach(library.documents) { doc in
                                Button(doc.name) {
                                    Task {
                                        let name = await notebooks.add(doc)
                                        navigator.path.append(ScriptRoute.notebook(doc.id, name))
                                    }
                                }
                            }
                        } label: {
                            RowLabel("New notebook", icon: "notebook-pen")
                        }
                    }

                    Section("Formula columns") {
                        Menu {
                            ForEach(library.allTables, id: \.1.id) { doc, t in
                                Button(t.name == doc.name ? t.name : "\(doc.name) · \(t.name)") {
                                    navigator.path.append(ScriptRoute.formula(doc.id, t.id))
                                }
                            }
                        } label: {
                            RowLabel("New formula column", icon: "sigma")
                        }
                    }
                } else {
                    Section("Notebooks") {
                        Text("Open a table to start a notebook.").foregroundStyle(Color.secondary)
                    }
                }
            }
            .navigationTitle("Scripts")
            .routeDestinations()
            .fileImporter(isPresented: $importing, allowedContentTypes: [.rhaiScript, .plainText]) { result in
                guard case let .success(url) = result else { return }
                do {
                    let copy = try ScriptFolder.importFile(url)
                    files = ScriptFolder.list()
                    let source = (try? String(contentsOf: copy, encoding: .utf8)) ?? ""
                    navigator.path.append(ScriptRoute.editor(.file(copy), source, false))
                } catch { library.failure = error.localizedDescription }
            }
            .confirmationDialog("Delete this script?", isPresented: Binding(get: { removing != nil }, set: { if !$0 { removing = nil } }),
                                titleVisibility: .visible) {
                Button("Delete", role: .destructive) {
                    if let removing {
                        try? FileManager.default.removeItem(at: removing)
                        ScriptDrafts.remove(.file(removing))
                    }
                    files = ScriptFolder.list()
                }
            }
            .confirmationDialog("Replace the script “\(replacing?.name ?? "")” in the project?",
                                isPresented: Binding(get: { replacing != nil }, set: { if !$0 { replacing = nil } }),
                                titleVisibility: .visible, presenting: replacing) { r in
                Button("Replace", role: .destructive) { store(r) }
            }
            .task(id: library.documents.map(\.id)) {
                for doc in library.documents { await notebooks.load(doc) }
                await reloadKept()
            }
            .onAppear { files = ScriptFolder.list() }
            .onChange(of: navigator.path.count) { _ in
                files = ScriptFolder.list()
                Task { await reloadKept() }
            }
        }
        .environment(\.tabPages, $navigator.path)
    }

    private func reloadKept() async {
        var found: [UUID: [KeptScript]] = [:]
        for doc in library.projectDocuments {
            guard let url = doc.url, let list: ProjectScripts = try? await Engine.call("project_scripts", ["path": url.path]) else { continue }
            found[doc.id] = list.scripts
        }
        kept = found
    }

    private func keep(_ file: URL, source: String, in doc: OpenDocument) {
        guard let url = doc.url else { return }
        let kept = Keep(name: file.deletingPathExtension().lastPathComponent, source: source, project: url)
        Task {
            if await keptScript(url, named: kept.name) != nil { replacing = kept } else { store(kept) }
        }
    }

    private func store(_ k: Keep) {
        Task {
            do {
                // One it replaces keeps its offer to run on open.
                try await keepScript(k.project, name: k.name, source: k.source, runOnOpen: nil)
                // Text left unsaved in the one it replaced.
                ScriptDrafts.remove(.project(k.project, k.name))
                await reloadKept()
            } catch { library.failure = error.localizedDescription }
        }
    }

    private func remove(_ name: String, from url: URL) {
        let path = url.path
        Task {
            do {
                _ = try await coordinatedWrite(url) {
                    let args = try JSONSerialization.data(withJSONObject: ["path": path, "name": name])
                    return try Engine.callNow("remove_script", String(data: args, encoding: .utf8) ?? "{}")
                }
                ScriptDrafts.remove(.project(url, name))
                await reloadKept()
            } catch { library.failure = error.localizedDescription }
        }
    }
}

struct ScriptRow: View {
    let name: String
    let source: String
    var runsOnOpen = false

    var body: some View {
        HStack(spacing: 12) {
            Icon(name: "file-code", size: 22)
                .foregroundStyle(Palette.accent)
                .frame(width: 36, height: 36)
                .background(Palette.accent.opacity(0.12), in: RoundedRectangle(cornerRadius: 8))
            VStack(alignment: .leading, spacing: 2) {
                Text(name).font(.body.weight(.semibold)).lineLimit(1)
                let lines = source.split(separator: "\n", omittingEmptySubsequences: false).count
                let linesText = lines == 1 ? "1 line" : "\(lines) lines"
                Text(runsOnOpen ? "\(linesText) · offered on open" : linesText)
                    .font(.subheadline).foregroundStyle(Color.secondary)
            }
        }
    }
}
