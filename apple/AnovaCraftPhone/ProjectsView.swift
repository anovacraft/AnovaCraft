// The Projects tab: open files, recent files and sample data; a document's
// tables with their reports; saving new reports back.

import SwiftUI
import UniformTypeIdentifiers

struct ProjectsTab: View {
    @EnvironmentObject private var library: Library
    @ObservedObject private var figure = FigurePage.shared
    @State private var picking = false
    @State private var sheet: FileSheet?
    @State private var settings = false
    @AppStorage(PhoneSettings.showTipsKey) private var showTips = true

    var body: some View {
        NavigationStack(path: $library.path) {
            List {
                if showTips { TipCard() }
                if !library.documents.isEmpty {
                    Section("Open") {
                        ForEach(library.documents) { doc in
                            NavigationLink(value: Route.document(doc.id)) {
                                DocumentRow(doc: doc)
                            }
                        }
                    }
                }
                Section {
                    NewMenu(sheet: $sheet, row: true)
                    NewDesignRow()
                }
                Section {
                    NavigationLink(value: Route.samples) {
                        RowLabel("Sample data", icon: "flask-conical")
                    }
                    if !figure.panels.isEmpty {
                        NavigationLink(value: Route.figurePage) {
                            Label {
                                LabeledValue(label: "Figure page", value: "\(figure.panels.count)")
                            } icon: { Icon(name: "layout-grid") }
                        }
                    }
                }
                if !library.recents.isEmpty {
                    Section("Recent") {
                        ForEach(library.recents) { recent in
                            Button {
                                Task { await library.open(recent) }
                            } label: {
                                FileRow(name: recent.name, detail: recent.opened.formatted(date: .abbreviated, time: .shortened))
                            }
                            .foregroundStyle(Color.primary)
                            .swipeActions {
                                Button("Remove", role: .destructive) { library.forget(recent) }
                            }
                        }
                    }
                }
            }
            .navigationTitle("Projects")
            .toolbar {
                ToolbarItem(placement: .navigationBarLeading) {
                    Button { settings = true } label: { Icon(name: "settings", size: 22) }
                        .accessibilityLabel("Settings")
                        .keyboardShortcut(",", modifiers: .command)
                }
                ToolbarItem(placement: .primaryAction) {
                    Button { picking = true } label: { Text("Open") }
                        .keyboardShortcut("o", modifiers: .command)
                }
            }
            .sheet(item: $sheet) { $0.view }
            .sheet(isPresented: $settings) { SettingsScreen() }
            .sheet(item: $library.previewing) { OpenPreviewSheet(request: $0) }
            .sheet(item: $library.picture) { PictureOpenSheet(request: $0) }
            .overlay { if library.busy { ProgressView().controlSize(.large) } }
            .fileImporter(isPresented: $picking, allowedContentTypes: UTType.openable) { result in
                if case let .success(url) = result { Task { await library.open(url) } }
            }
            .routeDestinations()
        }
        .environment(\.tabPages, $library.path)
    }
}

/// Shown when a screen's document was closed meanwhile.
struct Gone: View {
    var body: some View {
        Text("This was closed.").foregroundStyle(Color.secondary)
    }
}

struct FileRow: View {
    let name: String
    let detail: String

    var body: some View {
        HStack(spacing: 12) {
            Icon(name: name.hasSuffix(".acraft") ? "file-text" : "table", size: 22)
                .foregroundStyle(Palette.accent)
                .frame(width: 36, height: 36)
                .background(Palette.accent.opacity(0.12), in: RoundedRectangle(cornerRadius: 8))
            VStack(alignment: .leading, spacing: 2) {
                Text(name).font(.body.weight(.semibold)).lineLimit(2)
                Text(detail).font(.subheadline).foregroundStyle(Color.secondary)
            }
        }
        .padding(.vertical, 2)
    }
}

struct DocumentRow: View {
    @ObservedObject var doc: OpenDocument

    var body: some View {
        let reports = doc.tables.reduce(0) { $0 + $1.reports.count }
        var detail = "\(doc.tables.count) table\(doc.tables.count == 1 ? "" : "s") · \(reports) report\(reports == 1 ? "" : "s")"
        if doc.unsaved > 0 { detail += " · \(doc.unsaved) not saved" }
        return FileRow(name: doc.name, detail: detail)
    }
}

/// A document: its tables (or the one table's contents), dashboards and
/// notes, with the File menu in ⋯.
struct DocumentScreen: View {
    @EnvironmentObject private var library: Library
    @ObservedObject var doc: OpenDocument
    @State private var removing: TableInfo?
    @State private var sheet: FileSheet?
    @State private var pending: PendingExport?

    var body: some View {
        Group {
            if doc.tables.count == 1, let only = doc.tables.first {
                TableContent(doc: doc, table: only, showProject: true)
            } else {
                List {
                    Section("Tables") {
                        ForEach(doc.tables) { t in
                            NavigationLink(value: Route.table(doc.id, t.id)) {
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(t.name).font(.body.weight(.semibold))
                                    Text("\(t.rows) rows · \(t.columns.count) columns · \(t.reports.count) reports")
                                        .font(.subheadline).foregroundStyle(Color.secondary)
                                }
                            }
                            .swipeActions(allowsFullSwipe: false) {
                                Button("Remove") { removing = t }.tint(.red)
                            }
                        }
                    }
                    ProjectSections(doc: doc)
                }
            }
        }
        .navigationTitle(doc.project?.name ?? doc.name)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                DocumentMenu(doc: doc, sheet: $sheet, pending: $pending)
            }
        }
        .confirmationDialog("Remove “\(removing?.name ?? "")” and its reports?",
                            isPresented: Binding(get: { removing != nil }, set: { if !$0 { removing = nil } }),
                            titleVisibility: .visible, presenting: removing) { t in
            Button("Remove", role: .destructive) {
                Task {
                    do { try await doc.removeTable(t.id) } catch { library.failure = error.localizedDescription }
                }
            }
        } message: { _ in
            Text("This cannot be undone.")
        }
        .sheet(item: $sheet) { $0.view }
        .exporting($pending) { url in
            // Save as: the project now belongs to the file placed.
            guard url.pathExtension.lowercased() == "acraft" else { return }
            Task {
                do {
                    try await doc.placed(at: url)
                    library.remember(url)
                } catch {
                    library.failure = error.localizedDescription
                }
            }
        }
        .task { await doc.attach() }
    }
}

/// A document's dashboards and notes.
struct ProjectSections: View {
    @ObservedObject var doc: OpenDocument

    var body: some View {
        DashboardsSection(doc: doc)
        Section {
            FoldersLink(doc: doc)
            NavigationLink(value: Route.notes(doc.id)) {
                Label {
                    VStack(alignment: .leading, spacing: 2) {
                        Text("Notes")
                        if let notes = doc.project?.notes, !notes.isEmpty {
                            Text(notes).font(.subheadline).foregroundStyle(Color.secondary).lineLimit(2)
                        }
                    }
                } icon: { Icon(name: "notebook-pen") }
            }
        }
    }
}

struct TableScreen: View {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo

    var body: some View {
        TableContent(doc: doc, table: doc.table(table.id) ?? table)
            .navigationTitle(table.name)
            .navigationBarTitleDisplayMode(.inline)
    }
}

/// A table's data link, its reports, and New analysis.
struct TableContent: View {
    @EnvironmentObject private var library: Library
    @Environment(\.tabPages) private var pages
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    /// Also list the document's dashboards and notes (a one-table document).
    var showProject = false
    @State private var newAnalysis = false
    @State private var exporting = false

    var body: some View {
        List {
            Section {
                NavigationLink(value: Route.data(table.id)) {
                    Label {
                        VStack(alignment: .leading, spacing: 2) {
                            Text("Data")
                            Text("\(table.rows) rows · \(table.columns.count) columns").font(.subheadline).foregroundStyle(Color.secondary)
                        }
                    } icon: { Icon(name: "table") }
                }
            }
            Section {
                if table.reports.isEmpty {
                    Text("No reports").foregroundStyle(Color.secondary)
                }
                ForEach(Array(table.reports.enumerated()), id: \.element.id) { position, r in
                    NavigationLink(value: r.analysis == "graph" ? Route.graph(doc.id, table.id, r.index)
                                                               : Route.report(doc.id, table.id, r.index)) {
                        HStack {
                            Text(r.title).lineLimit(2)
                            if position < table.added {
                                Spacer()
                                Text("New").font(.caption.weight(.semibold)).foregroundStyle(Palette.accent)
                                    .accessibilityLabel("New, not saved yet")
                            }
                        }
                    }
                    .swipeActions {
                        Button("Remove", role: .destructive) {
                            Task {
                                do {
                                    try await Engine.run("close_report", ["table": table.id, "report": r.index])
                                    await doc.refresh(table.id)
                                } catch {
                                    library.failure = error.localizedDescription
                                }
                            }
                        }
                    }
                }
            } header: {
                HStack {
                    Text("Reports")
                    Spacer()
                    if !table.reports.isEmpty {
                        Button { exporting = true } label: {
                            RowLabel("Export", icon: "share", size: 14)
                                .font(.footnote.weight(.semibold))
                                .textCase(nil)
                        }
                        .accessibilityLabel("Export reports to one file")
                    }
                }
            }
            Section {
                Button { newAnalysis = true } label: {
                    RowLabel("New analysis", icon: "plus")
                }
                Button {
                    library.push(ScriptRoute.editor(.new, "let t = current_table();\n", false, table.id), on: pages)
                } label: {
                    RowLabel("Run script", icon: "file-code")
                }
            }
            DesignToolsSection(doc: doc, table: table)
            if showProject { ProjectSections(doc: doc) }
        }
        .sheet(isPresented: $exporting) { ExportReportsSheet(doc: doc, table: table.id) }
        .sheet(isPresented: $newAnalysis) {
            QuickPicker(doc: doc, table: table) { index in
                library.push(Route.report(doc.id, table.id, index), on: pages)
            }
        }
    }
}

/// The sample catalogue, loaded once.
@MainActor
final class SampleCatalog: ObservableObject {
    static let shared = SampleCatalog()
    @Published private(set) var samples: [SampleInfo] = []
    @Published private(set) var projects: [SampleProjectInfo] = []

    func load() async {
        if samples.isEmpty, let list: SampleList = try? await Engine.call("samples") { samples = list.samples }
        if projects.isEmpty, let list: SampleProjectList = try? await Engine.call("sample_projects") { projects = list.projects }
    }

    /// The topics in catalogue order.
    var topics: [String] {
        samples.reduce(into: [String]()) { if !$0.contains($1.topic) { $0.append($1.topic) } }
    }
}

/// Sample data: one row per topic, each opening its samples; a search
/// looks through all of them.
struct SamplesScreen: View {
    @ObservedObject private var catalog = SampleCatalog.shared
    @State private var search = ""

    var body: some View {
        List {
            if search.isEmpty {
                if !catalog.projects.isEmpty {
                    Section("Projects") {
                        ForEach(catalog.projects) { SampleProjectRow(project: $0) }
                    }
                }
                ForEach(catalog.topics, id: \.self) { topic in
                    NavigationLink(value: Route.sampleTopic(topic)) {
                        LabeledValue(label: topic, value: "\(catalog.samples.filter { $0.topic == topic }.count)")
                    }
                }
            } else {
                let shown = catalog.samples.filter {
                    $0.name.localizedCaseInsensitiveContains(search) || $0.description.localizedCaseInsensitiveContains(search)
                }
                ForEach(catalog.topics.filter { t in shown.contains { $0.topic == t } }, id: \.self) { topic in
                    Section(topic) {
                        ForEach(shown.filter { $0.topic == topic }) { SampleRow(sample: $0) }
                    }
                }
            }
        }
        .searchable(text: $search, prompt: "Search samples")
        .navigationTitle("Sample data")
        .task { await catalog.load() }
    }
}

/// The samples of one topic.
struct SampleTopicScreen: View {
    let topic: String
    @ObservedObject private var catalog = SampleCatalog.shared

    var body: some View {
        List {
            ForEach(catalog.samples.filter { $0.topic == topic }) { SampleRow(sample: $0) }
        }
        .navigationTitle(topic)
        .navigationBarTitleDisplayMode(.inline)
        .task { await catalog.load() }
    }
}

struct SampleRow: View {
    @EnvironmentObject private var library: Library
    let sample: SampleInfo

    var body: some View {
        Button {
            Task { await library.openSample(sample) }
        } label: {
            VStack(alignment: .leading, spacing: 3) {
                Text(sample.name.components(separatedBy: " — ").first ?? sample.name).font(.body.weight(.semibold))
                Text(sample.description).font(.subheadline).foregroundStyle(Color.secondary).lineLimit(3)
            }
        }
        .foregroundStyle(Color.primary)
    }
}

struct SampleProjectInfo: Decodable, Identifiable, Hashable {
    let name: String
    let description: String
    var id: String { name }
}

struct SampleProjectList: Decodable { let projects: [SampleProjectInfo] }

/// A sample project of several tables (with dashboards and reports):
/// opened with no file of its own, so Save asks where to put it.
struct SampleProjectRow: View {
    @EnvironmentObject private var library: Library
    let project: SampleProjectInfo

    var body: some View {
        Button {
            Task {
                do {
                    let written: WrittenPath = try await Engine.call("sample_project", ["name": project.name])
                    try await library.openSampleProject(written.path, name: project.name.components(separatedBy: " — ").first ?? project.name)
                } catch {
                    library.failure = error.localizedDescription
                }
            }
        } label: {
            VStack(alignment: .leading, spacing: 3) {
                Text(project.name.components(separatedBy: " — ").first ?? project.name).font(.body.weight(.semibold))
                Text(project.description).font(.subheadline).foregroundStyle(Color.secondary).lineLimit(3)
            }
        }
        .foregroundStyle(Color.primary)
    }
}

/// Tips for the phone; the card shows one a day, Next moves on.
let phoneTips = [
    "Tap Record actions in the Scripts tab, work as usual, then stop to get a script that repeats what you did.",
    "A report's ⋯ menu switches its parts on and off, including the Response Explorer and the 3-D surface profiler.",
    "Tables made from the Data menu remember their source and can update when the source changes.",
    "Graphs added to the figure page export together as one PNG, SVG, PDF or EPS.",
    "Drag columns onto the graph builder's shelves, or tap a shelf to pick one.",
    "Save a project as a template to start new projects with the same tables and reports.",
    "The Manual tab searches both manuals offline.",
    "Swipe left on a recent file to remove it from the list.",
]

/// The tip of the day at the top of the Projects tab (Settings turns it off).
struct TipCard: View {
    @AppStorage(PhoneSettings.showTipsKey) private var showTips = true
    @State private var index = (Calendar.current.ordinality(of: .day, in: .era, for: Date()) ?? 0) % phoneTips.count

    var body: some View {
        Section {
            HStack(alignment: .top, spacing: 12) {
                Icon(name: "lightbulb").foregroundStyle(Color.accentColor)
                VStack(alignment: .leading, spacing: 8) {
                    Text(phoneTips[index]).font(.subheadline)
                    Button("Next tip") { index = (index + 1) % phoneTips.count }
                        .font(.subheadline.weight(.semibold))
                        .buttonStyle(.borderless)
                }
                Spacer(minLength: 0)
                Button { withAnimation { showTips = false } } label: { Icon(name: "x", size: 16) }
                    .buttonStyle(.borderless)
                    .foregroundStyle(Color.secondary)
                    .accessibilityLabel("Hide tips")
            }
            .padding(.vertical, 4)
        } header: {
            Text("Tip of the day")
        }
    }
}
