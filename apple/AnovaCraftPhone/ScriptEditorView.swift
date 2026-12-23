// The script editor: write or open a Rhai script, run it (all of it or the
// selection) on the open tables with one of them current, stop it, and read
// its output log, where an error's line can be tapped to go there. Scripts
// are saved in the scripts folder, shared as .rhai files, or kept in a
// project file (optionally offered to run when the project opens).

import SwiftUI
import UniformTypeIdentifiers

/// Where the script being edited lives.
enum ScriptHome: Hashable {
    /// Not saved yet.
    case new
    /// A file in the scripts folder.
    case file(URL)
    /// Kept in the project file at `project`, under `name`.
    case project(URL, String)
}

struct ScriptEditorScreen: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    @State var home: ScriptHome
    @State var source: String
    @State private var saved: String
    @StateObject private var control = CodeEditorControl()
    @StateObject private var runner = ScriptRun()
    @State private var functions: [ApiFunction] = []
    @State private var log: [LogLine] = []
    @State private var errorLine: Int?
    @State private var tableID: String?
    @State private var finding = false
    @State private var naming: NameRequest?
    @State private var keeping = false
    @State private var sharing: SharedFile?
    @State private var askingToLeave = false
    /// Leaving once the script is saved.
    @State private var leaving = false
    @State private var showLog = true
    /// Left with Don't save: no draft is kept.
    @State private var discarded = false
    @State private var began = false
    @Environment(\.scenePhase) private var phase

    enum NameRequest: Identifiable {
        case save, rename
        var id: Int { self == .save ? 0 : 1 }
    }

    /// Run once when the screen first shows (Run in the Scripts list).
    let runOnAppear: Bool
    @State private var ranOnAppear = false

    init(home: ScriptHome, source: String, runOnAppear: Bool = false, table: String? = nil) {
        self.runOnAppear = runOnAppear
        _tableID = State(initialValue: table)
        _home = State(initialValue: home)
        // Text typed before and never saved comes back.
        let draft = home == .new && !source.isEmpty ? nil : ScriptDrafts.text(home)
        _source = State(initialValue: draft ?? source)
        // A new script counts as changed only when it starts with text of
        // its own (a recording), not the starter line Run script gives.
        _saved = State(initialValue: home == .new && table == nil ? "" : source)
    }

    private var title: String {
        switch home {
        case .new: return "New script"
        case .file(let url): return url.deletingPathExtension().lastPathComponent
        case .project(_, let name): return name
        }
    }

    private var unsaved: Bool { source != saved && !source.isEmpty }

    private var currentTable: TableInfo? {
        if let tableID, let t = library.allTables.first(where: { $0.1.id == tableID }) { return t.1 }
        return library.lastTable
    }

    var body: some View {
        VStack(spacing: 0) {
            if finding { FindBar(control: control, shown: $finding) }
            CodeEditor(text: $source, control: control, errorLine: errorLine, functions: functions,
                       columns: currentTable?.columns.map(\.name) ?? [])
                .onChange(of: source) { _ in errorLine = nil }
            if showLog && !log.isEmpty {
                Divider()
                OutputLog(lines: log) { line in control.go(toLine: line) }
                    .frame(maxHeight: 220)
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
        .navigationBarBackButtonHidden(unsaved)
        .toolbar {
            ToolbarItem(placement: .principal) {
                RunsOnMenu(title: title, tables: library.allTables, current: currentTable) { tableID = $0 }
            }
            if unsaved {
                ToolbarItem(placement: .navigationBarLeading) {
                    Button("Back") { askingToLeave = true }
                }
            }
            ToolbarItemGroup(placement: .primaryAction) {
                if runner.running {
                    Button { runner.stop() } label: { Icon(name: "square") }
                        .accessibilityLabel("Stop")
                } else {
                    Menu {
                        Button("Run") { run(selectionOnly: false) }
                        Button("Run selection") { run(selectionOnly: true) }
                    } label: {
                        Icon(name: "play")
                    } primaryAction: {
                        run(selectionOnly: false)
                    }
                    .accessibilityLabel("Run")
                }
                Menu {
                    Button("Find and replace") { finding = true }
                    Menu("Fold") {
                        Button("Fold all blocks") { control.foldAll() }
                        Button("Unfold all") { control.unfoldAll() }
                    }
                    Button(showLog ? "Hide output" : "Show output") { showLog.toggle() }
                    Button("Clear output") { log = []; errorLine = nil }
                    Divider()
                    Button("Save") { Task { await saveInPlace() } }
                    Button("Save as…") { naming = .save }
                    if !library.projectDocuments.isEmpty { Button("Keep in project…") { keeping = true } }
                    Button("Share…") { share() }
                } label: {
                    Icon(name: "ellipsis")
                }
                .accessibilityLabel("Script options")
            }
        }
        .task(id: source) {
            try? await Task.sleep(nanoseconds: 1_000_000_000)
            if !Task.isCancelled { keepDraft() }
        }
        .onChange(of: phase) { now in if now != .active { keepDraft() } }
        .onDisappear { keepDraft() }
        .task {
            if !began {
                began = true
                if home == .new && ScriptDrafts.text(.new) != source { ScriptDrafts.setAsideNew() }
            }
            if runOnAppear && !ranOnAppear {
                ranOnAppear = true
                run(selectionOnly: false)
            }
            if functions.isEmpty, let list: ApiFunctionList = try? await Engine.call("script_functions") {
                functions = list.functions
            }
        }
        .sheet(item: $naming, onDismiss: {
            // A new script saved on the way out: leave once it has its name.
            if leaving && !unsaved { dismiss() }
            leaving = false
        }) { _ in
            NameSheet(title: "Save script", initial: title == "New script" ? "Script" : title) { name in
                saveAs(name)
            }
            .presentationDetents([.height(200)])
        }
        .sheet(isPresented: $keeping) {
            KeepInProjectSheet(source: source, initial: title == "New script" ? "Script" : title) { url, name in
                ScriptDrafts.remove(home)
                home = .project(url, name)
                saved = source
            }
        }
        .sheet(item: $sharing) { file in ActivityView(items: [file.url]) }
        .confirmationDialog("Save the changes to this script?", isPresented: $askingToLeave, titleVisibility: .visible) {
            Button("Save") {
                leaving = true
                Task { if await saveInPlace() { dismiss() } }
            }
            Button("Don't save", role: .destructive) {
                discarded = true
                dismiss()
            }
            Button("Cancel", role: .cancel) {}
        }
    }

    /// Keep what is typed and not saved; nothing once it is saved.
    private func keepDraft() {
        if unsaved && !discarded { ScriptDrafts.keep(home, source) } else { ScriptDrafts.remove(home) }
    }

    private func run(selectionOnly: Bool) {
        var text = source
        if selectionOnly {
            let picked = control.selection
            guard !picked.text.isEmpty else { return }
            // Blank lines before the selection keep error line numbers right.
            text = String(repeating: "\n", count: picked.firstLine - 1) + picked.text
        }
        errorLine = nil
        showLog = true
        log.append(LogLine(text: selectionOnly ? "Running the selection…" : "Running…", kind: .note))
        var args: [String: Any] = ["source": text]
        if let id = currentTable?.id { args["table"] = id }
        if case .file(let url) = home { args["base_dir"] = url.deletingLastPathComponent().path }
        Task {
            do {
                let done = try await runner.start("script_start", args, library: library) { line in
                    log.append(LogLine(text: line, kind: .printed))
                }
                for note in done.notes ?? [] { log.append(LogLine(text: note, kind: .note)) }
                if let e = done.error {
                    if e.stopped {
                        log.append(LogLine(text: "Stopped.", kind: .note))
                    } else {
                        errorLine = e.line
                        let where_ = e.line.map { "Error on line \($0): " } ?? "Error: "
                        log.append(LogLine(text: where_ + e.message, kind: .error, line: e.line))
                        if let line = e.line { control.go(toLine: line) }
                    }
                } else {
                    log.append(LogLine(text: String(format: "Finished in %.2f s.", done.seconds ?? 0), kind: .note))
                }
            } catch {
                log.append(LogLine(text: error.localizedDescription, kind: .error))
            }
        }
    }

    /// Save where the script is kept; true once it is written. A new script
    /// asks for a name first, and `saveAs` writes it.
    @discardableResult
    private func saveInPlace() async -> Bool {
        let text = source
        do {
            switch home {
            case .new:
                naming = .save
                return false
            case .file(let url): try text.write(to: url, atomically: true, encoding: .utf8)
            case .project(let url, let name): try await keepScript(url, name: name, source: text, runOnOpen: nil)
            }
            saved = text
            keepDraft()
            return true
        } catch {
            leaving = false
            library.failure = error.localizedDescription
            return false
        }
    }

    private func saveAs(_ name: String) {
        let url = ScriptFolder.freeURL(name)
        do {
            try source.write(to: url, atomically: true, encoding: .utf8)
            ScriptDrafts.remove(home)
            home = .file(url)
            saved = source
        } catch { library.failure = error.localizedDescription }
    }

    private func share() {
        let name = title == "New script" ? "Script" : title
        let url = temporaryFile("\(name).rhai")
        do {
            try source.write(to: url, atomically: true, encoding: .utf8)
            sharing = SharedFile(url: url)
        } catch { library.failure = error.localizedDescription }
    }
}

/// The script called `name` in the project file at `url`.
func keptScript(_ url: URL, named name: String) async -> KeptScript? {
    let kept: ProjectScripts? = try? await Engine.call("project_scripts", ["path": url.path])
    return kept?.scripts.first { $0.name == name }
}

/// Keep `source` in the project file at `url` under `name`. `runOnOpen`
/// nil keeps the script's current setting.
func keepScript(_ url: URL, name: String, source: String, runOnOpen: Bool?) async throws {
    var run = runOnOpen ?? false
    if runOnOpen == nil, let old = await keptScript(url, named: name) { run = old.run_on_open }
    let path = url.path
    let flag = run
    _ = try await coordinatedWrite(url) {
        let args = try JSONSerialization.data(withJSONObject: ["path": path, "name": name, "source": source, "run_on_open": flag])
        return try Engine.callNow("keep_script", String(data: args, encoding: .utf8) ?? "{}")
    }
}

extension Library {
    /// Open documents that are project files, which can keep scripts and notebooks.
    var projectDocuments: [OpenDocument] { documents.filter { $0.isProject && $0.url != nil } }
}

/// The output log: printed lines, notes, and errors that go to their line.
struct OutputLog: View {
    let lines: [LogLine]
    let go: (Int) -> Void

    var body: some View {
        ScrollViewReader { proxy in
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 4) {
                    ForEach(lines) { line in
                        if let target = line.line {
                            Button { go(target) } label: { row(line) }
                                .buttonStyle(.plain)
                                .accessibilityHint("Goes to line \(target)")
                        } else {
                            row(line)
                        }
                    }
                }
                .padding(10)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .background(Color(.secondarySystemBackground))
            .onChange(of: lines.count) { _ in
                if let last = lines.last { proxy.scrollTo(last.id, anchor: .bottom) }
            }
        }
    }

    private func row(_ line: LogLine) -> some View {
        Text(line.text)
            .font(line.kind == .printed ? .system(.footnote, design: .monospaced) : .footnote)
            .foregroundStyle(line.kind == .error ? Color.red : line.kind == .note ? Color.secondary : Color.primary)
            .textSelection(.enabled)
            .frame(maxWidth: .infinity, alignment: .leading)
            .id(line.id)
    }
}

/// Ask for a name.
struct NameSheet: View {
    let title: String
    let initial: String
    let done: (String) -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var name = ""

    var body: some View {
        NavigationStack {
            Form {
                TextField("Name", text: $name)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
            }
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { done(name.trimmingCharacters(in: .whitespaces)); dismiss() }
                        .disabled(name.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
            .onAppear { name = initial }
        }
    }
}

/// Keep a script in one of the open project files.
struct KeepInProjectSheet: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    let source: String
    let initial: String
    let kept: (URL, String) -> Void
    @State private var name = ""
    @State private var project: UUID?
    @State private var runOnOpen = false
    @State private var replacing = false

    var body: some View {
        NavigationStack {
            Form {
                TextField("Name", text: $name)
                Picker("Project", selection: $project) {
                    ForEach(library.projectDocuments) { doc in Text(doc.name).tag(Optional(doc.id)) }
                }
                Toggle("Offer to run when the project opens", isOn: $runOnOpen)
            }
            .navigationTitle("Keep in project")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Keep") { Task { await askOrKeep() } }
                        .disabled(name.trimmingCharacters(in: .whitespaces).isEmpty || project == nil)
                }
            }
            .confirmationDialog("Replace the script “\(cleanName)” in the project?", isPresented: $replacing, titleVisibility: .visible) {
                Button("Replace", role: .destructive) { keep() }
            }
            .onAppear {
                name = initial
                project = library.projectDocuments.first?.id
            }
        }
    }

    private var cleanName: String { name.trimmingCharacters(in: .whitespaces) }

    /// A script of the same name is replaced only when asked.
    private func askOrKeep() async {
        guard let url = project.flatMap(library.document)?.url else { return }
        if await keptScript(url, named: cleanName) != nil { replacing = true } else { keep() }
    }

    private func keep() {
        guard let doc = project.flatMap(library.document), let url = doc.url else { return }
        let clean = cleanName
        Task {
            do {
                try await keepScript(url, name: clean, source: source, runOnOpen: runOnOpen)
                kept(url, clean)
                dismiss()
            } catch { library.failure = error.localizedDescription }
        }
    }
}
