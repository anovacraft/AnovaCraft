// Script notebooks: text cells and Rhai code cells kept in a project. Cells
// run on the open tables and share variables and functions until Restart;
// each code cell shows its run number and its outputs (printed lines,
// errors that go to their line, its value as text or a table, the reports
// it added, what it changed). Notebooks of a project file are saved back
// into it; others last while their table is open.

import SwiftUI

/// A notebook in the project file's saved form.
struct NotebookDoc: Codable, Hashable {
    var name: String
    var cells: [NotebookCellDoc]

    static func new(_ name: String) -> NotebookDoc {
        NotebookDoc(name: name, cells: [
            NotebookCellDoc(kind: "text", source: "# \(name)\nNotes about this analysis."),
            NotebookCellDoc(kind: "code", source: "let t = current_table();\nt"),
        ])
    }
}

struct NotebookCellDoc: Codable, Hashable, Identifiable {
    /// "text" or "code".
    var kind: String
    var source: String
    var run: Int?
    var outputs: [CellOutput]?
    /// Not saved: identity on screen.
    var id = UUID()

    enum CodingKeys: String, CodingKey { case kind, source, run, outputs }
}

/// The notebooks of the open documents: read from project files, saved back
/// into them.
@MainActor
final class NotebookStore: ObservableObject {
    /// By document.
    @Published var notebooks: [UUID: [NotebookDoc]] = [:]
    /// The reading of each document's notebooks, done or under way.
    private var reading: [UUID: Task<Void, Never>] = [:]
    /// Engine names for each notebook's variables (kept across renames).
    private var keys: [String: String] = [:]

    func load(_ doc: OpenDocument) async {
        if let under = reading[doc.id] { return await under.value }
        guard doc.isProject, let url = doc.url else { return }
        let id = doc.id
        let task = Task {
            guard let kept: ProjectScripts = try? await Engine.call("project_scripts", ["path": url.path]) else { return }
            // One made before it was saved as a project stays.
            let made = (notebooks[id] ?? []).filter { n in !kept.notebooks.contains { $0.name == n.name } }
            notebooks[id] = kept.notebooks + made
            for n in made { try? await write(doc, n, old: n.name) }
        }
        reading[id] = task
        await task.value
    }

    func list(_ doc: OpenDocument) -> [NotebookDoc] { notebooks[doc.id] ?? [] }

    /// The engine's name for the variables of notebook `name` of `doc`.
    func key(_ doc: OpenDocument, _ name: String) -> String {
        let k = "\(doc.id.uuidString)/\(name)"
        if let existing = keys[k] { return existing }
        keys[k] = UUID().uuidString
        return keys[k]!
    }

    func add(_ doc: OpenDocument) async -> String {
        await load(doc)
        var names = Set(list(doc).map(\.name))
        var name = "Notebook"
        var n = 2
        while names.contains(name) { name = "Notebook \(n)"; n += 1 }
        names.insert(name)
        notebooks[doc.id, default: []].append(.new(name))
        await save(doc, name)
        return name
    }

    /// Store `notebook` (named `old` before a rename) and write it into the
    /// project file.
    func update(_ doc: OpenDocument, _ notebook: NotebookDoc, old: String) async throws {
        if old != notebook.name, list(doc).contains(where: { $0.name == notebook.name }) {
            throw EngineError(message: "There is already a notebook called “\(notebook.name)”.")
        }
        if let i = notebooks[doc.id]?.firstIndex(where: { $0.name == old }) {
            notebooks[doc.id]?[i] = notebook
        }
        if old != notebook.name {
            // The old name is free: a notebook given it gets variables of its own.
            keys["\(doc.id.uuidString)/\(notebook.name)"] = keys.removeValue(forKey: "\(doc.id.uuidString)/\(old)")
        }
        try await write(doc, notebook, old: old)
    }

    func save(_ doc: OpenDocument, _ name: String) async {
        guard let notebook = list(doc).first(where: { $0.name == name }) else { return }
        try? await write(doc, notebook, old: name)
    }

    func delete(_ doc: OpenDocument, _ name: String) async throws {
        notebooks[doc.id]?.removeAll { $0.name == name }
        keys["\(doc.id.uuidString)/\(name)"] = nil
        guard doc.isProject, let url = doc.url else { return }
        let path = url.path
        _ = try await coordinatedWrite(url) {
            let args = try JSONSerialization.data(withJSONObject: ["path": path, "name": name])
            return try Engine.callNow("remove_notebook", String(data: args, encoding: .utf8) ?? "{}")
        }
    }

    private func write(_ doc: OpenDocument, _ notebook: NotebookDoc, old: String) async throws {
        guard doc.isProject, let url = doc.url else { return }
        let path = url.path
        let saved = try JSONSerialization.jsonObject(with: JSONEncoder().encode(notebook))
        _ = try await coordinatedWrite(url) {
            let args = try JSONSerialization.data(withJSONObject: ["path": path, "notebook": saved, "old_name": old])
            return try Engine.callNow("save_notebook", String(data: args, encoding: .utf8) ?? "{}")
        }
    }
}

struct NotebookScreen: View {
    @EnvironmentObject private var library: Library
    @EnvironmentObject private var store: NotebookStore
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var doc: OpenDocument
    @State var name: String
    @State private var notebook = NotebookDoc(name: "", cells: [])
    @StateObject private var runner = ScriptRun()
    @State private var runs = 0
    @State private var runningCell: UUID?
    @State private var queue: [UUID] = []
    @State private var functions: [ApiFunction] = []
    @State private var tableID: String?
    @State private var renaming = false
    @State private var deleting = false
    @State private var deleted = false
    /// The notebook as last stored.
    @State private var stored: NotebookDoc?
    /// Being renamed: stored under neither name until that is done.
    @State private var moving = false
    @Environment(\.scenePhase) private var phase
    @State private var copied = false
    @State private var asScript: String?
    @State private var controls: [UUID: CodeEditorControl] = [:]

    private var currentTable: TableInfo? {
        if let tableID, let t = doc.table(tableID) { return t }
        return doc.tables.first
    }

    var body: some View {
        ScrollViewReader { proxy in
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 12) {
                    ForEach($notebook.cells) { $cell in
                        CellCard(cell: $cell, control: control(cell.id), functions: functions,
                                 columns: currentTable?.columns.map(\.name) ?? [],
                                 running: runningCell == cell.id, queued: queue.contains(cell.id),
                                 doc: doc,
                                 run: { runCells([cell.id]) },
                                 runAndNext: { runAndNext(cell.id) },
                                 menu: { cellMenu(cell.id) })
                            .id(cell.id)
                    }
                    Menu {
                        Button("Code cell") { addCell("code", after: nil) }
                        Button("Text cell") { addCell("text", after: nil) }
                    } label: {
                        RowLabel("Add cell", icon: "plus", size: 16)
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.bordered)
                }
                .padding(12)
            }
            .onChange(of: runningCell) { id in if let id { withAnimation { proxy.scrollTo(id, anchor: .top) } } }
        }
        .background(Color(.systemGroupedBackground))
        .navigationTitle(notebook.name)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .principal) {
                RunsOnMenu(title: notebook.name, tables: doc.tables.map { (doc, $0) }, current: currentTable) { tableID = $0 }
            }
            ToolbarItemGroup(placement: .primaryAction) {
                if runner.running {
                    Button { queue = []; runner.stop() } label: { Icon(name: "square") }
                        .accessibilityLabel("Stop")
                } else {
                    Button { runCells(notebook.cells.filter { $0.kind == "code" }.map(\.id)) } label: { Icon(name: "play") }
                        .accessibilityLabel("Run all")
                }
                Menu {
                    Button("Restart") { restart() }
                    Button("Clear outputs") { clearOutputs() }
                    Button("Copy as one script") { copyAsScript(open: false) }
                    Button("Open as script") { copyAsScript(open: true) }
                    Divider()
                    Button("Rename…") { renaming = true }
                    Button("Delete notebook", role: .destructive) { deleting = true }
                } label: { Icon(name: "ellipsis") }
                .accessibilityLabel("Notebook options")
            }
        }
        .navigationDestination(isPresented: Binding(get: { asScript != nil }, set: { if !$0 { asScript = nil } })) {
            if let asScript { ScriptEditorScreen(home: .new, source: asScript) }
        }
        .sheet(isPresented: $renaming) {
            NameSheet(title: "Rename notebook", initial: notebook.name) { rename($0) }
                .presentationDetents([.height(200)])
        }
        .confirmationDialog("Delete “\(notebook.name)”?", isPresented: $deleting, titleVisibility: .visible) {
            Button("Delete notebook", role: .destructive) {
                Task {
                    // Leaving stores the notebook, which would bring it back.
                    deleted = true
                    do { try await store.delete(doc, notebook.name); dismiss() }
                    catch { deleted = false; library.failure = error.localizedDescription }
                }
            }
        }
        .overlay(alignment: .bottom) {
            if copied {
                Text("Copied").font(.footnote.weight(.semibold)).padding(.horizontal, 14).padding(.vertical, 8)
                    .background(.thinMaterial, in: Capsule()).padding(.bottom, 16)
            }
        }
        .task {
            await store.load(doc)
            if notebook.name.isEmpty, let found = store.list(doc).first(where: { $0.name == name }) {
                stored = found
                notebook = found
            }
            if functions.isEmpty, let list: ApiFunctionList = try? await Engine.call("script_functions") {
                functions = list.functions
            }
        }
        // Typing is stored once it pauses, and when the app leaves the screen.
        .task(id: notebook) {
            try? await Task.sleep(nanoseconds: 2_000_000_000)
            if !Task.isCancelled { persist() }
        }
        .onChange(of: phase) { now in if now != .active { persist() } }
        .onDisappear { persist() }
    }

    private func control(_ id: UUID) -> CodeEditorControl {
        if let c = controls[id] { return c }
        let c = CodeEditorControl()
        DispatchQueue.main.async { controls[id] = c }
        return c
    }

    @ViewBuilder private func cellMenu(_ id: UUID) -> some View {
        if let i = notebook.cells.firstIndex(where: { $0.id == id }) {
            if notebook.cells[i].kind == "code" {
                Button("Run") { runCells([id]) }
                Button("Run and go to next") { runAndNext(id) }
                Button("Change to text") { notebook.cells[i].kind = "text"; notebook.cells[i].outputs = nil; notebook.cells[i].run = nil }
            } else {
                Button("Change to code") { notebook.cells[i].kind = "code" }
            }
            Divider()
            Button("Add code cell below") { addCell("code", after: id) }
            Button("Add text cell below") { addCell("text", after: id) }
            Button("Move up") { move(i, by: -1) }.disabled(i == 0)
            Button("Move down") { move(i, by: 1) }.disabled(i == notebook.cells.count - 1)
            Divider()
            Button("Delete cell", role: .destructive) { notebook.cells.remove(at: i); persist() }
        }
    }

    private func addCell(_ kind: String, after: UUID?) {
        let cell = NotebookCellDoc(kind: kind, source: "")
        if let after, let i = notebook.cells.firstIndex(where: { $0.id == after }) {
            notebook.cells.insert(cell, at: i + 1)
        } else {
            notebook.cells.append(cell)
        }
        persist()
    }

    private func move(_ i: Int, by step: Int) {
        let j = i + step
        guard notebook.cells.indices.contains(j) else { return }
        notebook.cells.swapAt(i, j)
        persist()
    }

    private func runAndNext(_ id: UUID) {
        runCells([id])
        guard let i = notebook.cells.firstIndex(where: { $0.id == id }) else { return }
        if i + 1 == notebook.cells.count { addCell("code", after: id) }
        if let next = notebook.cells.dropFirst(i + 1).first { controls[next.id]?.go(toLine: 1) }
    }

    /// Run the cells `ids` one after another.
    private func runCells(_ ids: [UUID]) {
        queue.append(contentsOf: ids.filter { !queue.contains($0) })
        guard !runner.running, runningCell == nil else { return }
        Task { await drain() }
    }

    private func drain() async {
        while let id = queue.first {
            queue.removeFirst()
            guard let i = notebook.cells.firstIndex(where: { $0.id == id }), notebook.cells[i].kind == "code" else { continue }
            runningCell = id
            notebook.cells[i].outputs = []
            var args: [String: Any] = ["notebook": store.key(doc, notebook.name), "source": notebook.cells[i].source]
            if let t = currentTable?.id { args["table"] = t }
            do {
                let done = try await runner.start("cell_start", args, library: library) { _ in }
                runs += 1
                if let j = notebook.cells.firstIndex(where: { $0.id == id }) {
                    notebook.cells[j].outputs = done.outputs ?? []
                    notebook.cells[j].run = runs
                }
                if done.error != nil { queue = [] }
            } catch {
                if let j = notebook.cells.firstIndex(where: { $0.id == id }) {
                    notebook.cells[j].outputs = [CellOutput(kind: "error", text: error.localizedDescription)]
                }
                queue = []
            }
            runningCell = nil
        }
        persist()
    }

    private func restart() {
        Task {
            try? await Engine.run("notebook_restart", ["notebook": store.key(doc, notebook.name)])
            runs = 0
        }
    }

    private func clearOutputs() {
        for i in notebook.cells.indices {
            notebook.cells[i].outputs = nil
            notebook.cells[i].run = nil
        }
        persist()
    }

    private func copyAsScript(open: Bool) {
        Task {
            do {
                let saved = try JSONSerialization.jsonObject(with: JSONEncoder().encode(notebook))
                let script: RecordedScript = try await Engine.call("notebook_as_script", ["notebook": saved])
                if open {
                    asScript = script.script
                } else {
                    UIPasteboard.general.string = script.script
                    copied = true
                    try? await Task.sleep(nanoseconds: 1_500_000_000)
                    copied = false
                }
            } catch { library.failure = error.localizedDescription }
        }
    }

    private func rename(_ new: String) {
        let old = notebook.name
        var renamed = notebook
        renamed.name = new
        moving = true
        Task {
            do {
                try await store.update(doc, renamed, old: old)
                notebook.name = new
                stored = renamed
                name = new
            } catch { library.failure = error.localizedDescription }
            moving = false
            // What changed meanwhile.
            persist()
        }
    }

    private func persist() {
        let current = notebook
        guard !current.name.isEmpty, !deleted, !moving, current != stored else { return }
        stored = current
        Task {
            do { try await store.update(doc, current, old: current.name) } catch {
                // Tried again at the next pause or on leaving.
                if stored == current { stored = nil }
                library.failure = error.localizedDescription
            }
        }
    }
}

/// One cell: a text cell reads as notes (tap Edit to change it); a code
/// cell is an editor with its run number, a run button and its outputs.
struct CellCard: View {
    @Binding var cell: NotebookCellDoc
    let control: CodeEditorControl
    let functions: [ApiFunction]
    let columns: [String]
    let running: Bool
    let queued: Bool
    let doc: OpenDocument
    let run: () -> Void
    let runAndNext: () -> Void
    let menu: () -> AnyView
    @State private var editingText = false

    init(cell: Binding<NotebookCellDoc>, control: CodeEditorControl, functions: [ApiFunction], columns: [String],
         running: Bool, queued: Bool, doc: OpenDocument, run: @escaping () -> Void, runAndNext: @escaping () -> Void,
         @ViewBuilder menu: @escaping () -> some View) {
        _cell = cell
        self.control = control
        self.functions = functions
        self.columns = columns
        self.running = running
        self.queued = queued
        self.doc = doc
        self.run = run
        self.runAndNext = runAndNext
        self.menu = { AnyView(menu()) }
    }

    private var errorLine: Int? { cell.outputs?.first(where: { $0.kind == "error" })?.line }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                if cell.kind == "code" {
                    Text(running ? "[*]" : queued ? "[ ]" : cell.run.map { "[\($0)]" } ?? "[ ]")
                        .font(.system(.footnote, design: .monospaced))
                        .foregroundStyle(Color.secondary)
                        .accessibilityLabel(running ? "Running" : cell.run.map { "Run \($0)" } ?? "Not run")
                    Spacer()
                    Button(action: run) { Icon(name: "play", size: 16) }
                        .accessibilityLabel("Run cell")
                        .disabled(running)
                } else {
                    Spacer()
                    Button(editingText ? "Done" : "Edit") { editingText.toggle() }
                        .font(.footnote)
                }
                Menu { menu() } label: { Icon(name: "ellipsis", size: 16).frame(width: 32, height: 28) }
                    .accessibilityLabel("Cell options")
            }
            if cell.kind == "code" {
                CodeEditor(text: $cell.source, control: control, errorLine: errorLine, functions: functions,
                           columns: columns, fitsText: true, accessibilityName: "Code cell")
                    .background(Color(.systemBackground), in: RoundedRectangle(cornerRadius: 8))
                if let outputs = cell.outputs, !outputs.isEmpty {
                    VStack(alignment: .leading, spacing: 6) {
                        ForEach(Array(outputs.enumerated()), id: \.offset) { _, output in
                            OutputView(output: output, doc: doc) { line in control.go(toLine: line) }
                        }
                    }
                }
            } else if editingText || cell.source.isEmpty {
                TextEditor(text: $cell.source)
                    .frame(minHeight: 80)
                    .scrollContentBackground(.hidden)
                    .background(Color(.systemBackground), in: RoundedRectangle(cornerRadius: 8))
            } else {
                NotesText(source: cell.source)
                    .onTapGesture(count: 2) { editingText = true }
            }
        }
        .padding(12)
        .background(Color(.secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
    }
}

/// A text cell's notes: lines starting with # as headings.
struct NotesText: View {
    let source: String

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            ForEach(Array(source.components(separatedBy: "\n").enumerated()), id: \.offset) { _, line in
                if line.hasPrefix("#") {
                    let level = line.prefix { $0 == "#" }.count
                    Text(line.dropFirst(level).trimmingCharacters(in: .whitespaces))
                        .font(level == 1 ? .title3.weight(.semibold) : .headline)
                        .accessibilityAddTraits(.isHeader)
                } else if !line.isEmpty {
                    Text(line).font(.body)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// One output of a cell.
struct OutputView: View {
    @EnvironmentObject private var library: Library
    let output: CellOutput
    let doc: OpenDocument
    let go: (Int) -> Void

    var body: some View {
        switch output.kind {
        case "printed":
            Text(output.text ?? "").font(.system(.footnote, design: .monospaced)).textSelection(.enabled)
        case "error":
            if let line = output.line {
                Button { go(line) } label: {
                    Text("Error on line \(line): \(output.text ?? "")").font(.footnote).foregroundStyle(.red)
                        .multilineTextAlignment(.leading)
                }
                .buttonStyle(.plain)
            } else {
                Text("Error: \(output.text ?? "")").font(.footnote).foregroundStyle(.red)
            }
        case "value":
            Text(output.text ?? "").font(.system(.callout, design: .monospaced)).textSelection(.enabled)
        case "table":
            VStack(alignment: .leading, spacing: 4) {
                if let title = output.title, !title.isEmpty { Text(title).font(.footnote.weight(.semibold)) }
                OutputTable(columns: output.columns ?? [], rows: output.rows ?? [])
            }
        case "report":
            if let target = reportRoute {
                NavigationLink(value: target) {
                    RowLabel(output.title ?? "Report", icon: "chart-column", size: 16)
                        .font(.footnote.weight(.semibold))
                }
            } else {
                Text(output.title ?? "Report").font(.footnote.weight(.semibold))
            }
        default:
            Text(output.text ?? "").font(.footnote).foregroundStyle(Color.secondary)
        }
    }

    /// The report a "report" output names, if its table is still open.
    private var reportRoute: Route? {
        for d in library.documents {
            if let t = d.tables.first(where: { $0.name == output.table }),
               let r = t.reports.first(where: { $0.title == output.title }) {
                return Route.report(d.id, t.id, r.index)
            }
        }
        return nil
    }
}

/// A small table of text, scrolling sideways when wide.
struct OutputTable: View {
    let columns: [String]
    let rows: [[String]]

    var body: some View {
        ScrollView(.horizontal, showsIndicators: true) {
            Grid(alignment: .leading, horizontalSpacing: 14, verticalSpacing: 4) {
                if !columns.isEmpty {
                    GridRow {
                        ForEach(Array(columns.enumerated()), id: \.offset) { _, c in
                            Text(c).font(.caption.weight(.semibold)).foregroundStyle(Color.secondary)
                        }
                    }
                    Divider()
                }
                ForEach(Array(rows.enumerated()), id: \.offset) { _, row in
                    GridRow {
                        ForEach(Array(row.enumerated()), id: \.offset) { _, cell in
                            Text(cell).font(.system(.caption, design: .monospaced))
                        }
                    }
                }
            }
            .padding(8)
        }
        .background(Color(.systemBackground), in: RoundedRectangle(cornerRadius: 8))
    }
}
