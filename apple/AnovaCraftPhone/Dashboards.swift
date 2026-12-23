// Dashboards on the iPhone: a project's dashboards with their report, graph
// and text tiles in reading order, shared filters and column switchers that
// drive every tile, and export as a web page. The engine
// (crates/app-agent/src/phone/dashboards.rs) keeps the dashboards in the
// project and computes every tile on the filtered rows.

import SwiftUI

struct TileArea: Decodable, Hashable {
    let column: Int
    let row: Int
    let width: Int
    let height: Int
}

struct DashboardTile: Decodable, Identifiable, Hashable {
    let id: Int
    let area: TileArea
    let kind: String
    let text: String?
    let heading: Bool?
    let title: String?
    let graph: Bool?
    let table: String?
    let meta: String?
    let error: String?
    let switched: [String]?
}

struct DashboardFilter: Decodable, Hashable, Identifiable {
    let column: String
    let kind: String
    let levels: [String]?
    let all: [String]?
    let min: Double?
    let max: Double?
    let lo: Double?
    let hi: Double?
    let text: String
    var id: String { column }
}

struct DashboardSwitcher: Decodable, Hashable, Identifiable {
    let column: String
    let choices: [String]
    let current: String
    var id: String { column }
}

struct DashboardColumn: Decodable, Hashable {
    let name: String
    let continuous: Bool
}

struct DashboardReportChoice: Decodable, Hashable {
    let index: Int
    let title: String
}

struct DashboardTable: Decodable, Hashable {
    let table: String
    let name: String
    let reports: [DashboardReportChoice]
}

struct DashboardState: Decodable {
    let id: String
    let name: String
    let grid_columns: Int
    let tiles: [DashboardTile]
    let filters: [DashboardFilter]
    let switchers: [DashboardSwitcher]
    let columns: [DashboardColumn]
    let tables: [DashboardTable]
    let undo: Bool?
    let redo: Bool?
}

/// The Dashboards section of a document.
struct DashboardsSection: View {
    @EnvironmentObject private var library: Library
    @ObservedObject var doc: OpenDocument

    var body: some View {
        Section("Dashboards") {
            ForEach(doc.project?.dashboards ?? []) { d in
                NavigationLink(value: Route.dashboard(doc.id, d.id)) {
                    LabeledValue(label: d.name, value: d.tiles == 1 ? "1 tile" : "\(d.tiles) tiles")
                }
            }
            NavigationLink(value: Route.newDashboard(doc.id)) {
                RowLabel("New dashboard", icon: "layout-dashboard")
            }
        }
    }
}

/// One tile picked on a new dashboard's setup page. Equal only when every
/// field is, so a row redraws (and keeps) what was typed into it.
private struct PickedTile: Identifiable, Hashable {
    var id = UUID()
    /// A report's table and index (nil for a text tile).
    var table: String?
    var index = 0
    var title = ""
    var text = ""
    var heading = false

    var isReport: Bool { table != nil }
}

/// A new dashboard's setup page: its name, the reports and texts to show
/// (in order), then Create dashboard makes the editable dashboard.
struct DashboardSetupScreen: View {
    @EnvironmentObject private var library: Library
    @Environment(\.tabPages) private var pages
    @ObservedObject var doc: OpenDocument
    @State private var name = ""
    @State private var picks: [PickedTile] = []
    @State private var creating = false

    private var defaultName: String { "Dashboard \((doc.project?.dashboards.count ?? 0) + 1)" }

    var body: some View {
        List {
            Section {
                TextField(defaultName, text: $name)
            } header: {
                Text("Name")
            }
            ForEach(doc.tables) { table in
                Section {
                    if table.reports.isEmpty {
                        Text("No reports").foregroundStyle(Color.secondary)
                    }
                    ForEach(table.reports) { r in
                        Button { toggle(table.id, r) } label: {
                            HStack {
                                Text(r.title).foregroundStyle(Color.primary).lineLimit(2)
                                Spacer()
                                if picked(table.id, r.index) { Icon(name: "check", size: 18).foregroundStyle(Palette.accent) }
                            }
                        }
                        .accessibilityAddTraits(picked(table.id, r.index) ? .isSelected : [])
                    }
                } header: {
                    Text(doc.tables.count > 1 ? "Reports: \(table.name)" : "Reports")
                }
            }
            Section {
                ForEach(picks) { pick in
                    if pick.isReport {
                        RowLabel(pick.title, icon: "chart-column", size: 18, lines: 2)
                    } else {
                        VStack(alignment: .leading, spacing: 6) {
                            TextField("Text", text: field(pick.id, \.text), axis: .vertical)
                                .font(pick.heading ? .headline : .body)
                            Toggle("Heading", isOn: field(pick.id, \.heading)).font(.subheadline)
                        }
                    }
                }
                .onMove { picks.move(fromOffsets: $0, toOffset: $1) }
                .onDelete { picks.remove(atOffsets: $0) }
                Button {
                    picks.append(PickedTile())
                } label: {
                    RowLabel("Add text", icon: "plus")
                }
            } header: {
                Text("Tiles")
            }
            Section {
                Button {
                    Task { await create() }
                } label: {
                    Text("Create dashboard").font(.body.weight(.semibold)).frame(maxWidth: .infinity)
                }
                .tint(Color.primary)
                .disabled(creating)
            }
        }
        .toolbar {
            if picks.count > 1 { ToolbarItem(placement: .primaryAction) { EditButton() } }
        }
        .navigationTitle("New dashboard")
        .navigationBarTitleDisplayMode(.inline)
        .task { await doc.attach() }
    }

    /// A binding to one tile's field, found by id rather than position, so a
    /// row being deleted never reads past the end of `picks`.
    private func field<T>(_ id: UUID, _ key: WritableKeyPath<PickedTile, T>) -> Binding<T> {
        let fallback = PickedTile()[keyPath: key]
        return Binding(
            get: { picks.first { $0.id == id }?[keyPath: key] ?? fallback },
            set: { value in
                if let i = picks.firstIndex(where: { $0.id == id }) { picks[i][keyPath: key] = value }
            }
        )
    }

    private func picked(_ table: String, _ index: Int) -> Bool {
        picks.contains { $0.table == table && $0.index == index }
    }

    private func toggle(_ table: String, _ report: ReportInfo) {
        if let i = picks.firstIndex(where: { $0.table == table && $0.index == report.index }) {
            picks.remove(at: i)
        } else {
            picks.append(PickedTile(table: table, index: report.index, title: report.title))
        }
    }

    private func create() async {
        creating = true
        defer { creating = false }
        await doc.attach()
        guard let key = doc.projectKey else { return }
        let tiles: [[String: Any]] = picks.compactMap { p -> [String: Any]? in
            if let table = p.table { return ["op": "add_report", "table": table, "report": p.index] }
            let text = p.text.trimmingCharacters(in: .whitespacesAndNewlines)
            return text.isEmpty ? nil : ["op": "add_text", "text": text, "heading": p.heading]
        }
        do {
            let state: DashboardState = try await Engine.call("dashboard_new", ["project": key, "name": name, "tiles": tiles])
            await doc.reloadProject()
            // The setup page gives way to the dashboard.
            let shown = pages ?? $library.path
            if !shown.wrappedValue.isEmpty { shown.wrappedValue.removeLast() }
            shown.wrappedValue.append(Route.dashboard(doc.id, state.id))
        } catch {
            library.failure = error.localizedDescription
        }
    }
}

/// What a dashboard sheet is showing.
private enum DashboardSheet: Identifiable {
    case addReport, addGraph, addText, editText(DashboardTile), filter(String?), switcher, rename
    var id: String {
        switch self {
        case .addReport: "report"
        case .addGraph: "graph"
        case .addText: "text"
        case .editText(let t): "edit\(t.id)"
        case .filter(let c): "filter\(c ?? "")"
        case .switcher: "switcher"
        case .rename: "rename"
        }
    }
}

struct DashboardScreen: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var doc: OpenDocument
    let id: String
    @State private var state: DashboardState?
    @State private var failure: String?
    @State private var sheet: DashboardSheet?
    @State private var pending: PendingExport?
    @State private var confirmDelete = false
    /// Bumped after each change so tile plots redraw.
    @State private var revision = 0
    /// A graph canvas tile open in the graph builder.
    @State private var editing: TileGraph?
    @State private var publishing = false
    @State private var published: String?

    var body: some View {
        ScrollView {
            if let state {
                VStack(alignment: .leading, spacing: 12) {
                    if !state.filters.isEmpty || !state.switchers.isEmpty { controls(state) }
                    if state.tiles.isEmpty {
                        Text("Add a report or text from the ⋯ menu.")
                            .foregroundStyle(Color.secondary).padding(.vertical, 24)
                    }
                    ForEach(state.tiles) { tile in
                        TileCard(tile: tile, state: state, project: doc.projectKey ?? "", revision: revision) {
                            tileMenu(tile, state)
                        }
                    }
                }
                .padding(16)
            } else if let failure {
                Text(failure).foregroundStyle(Color.secondary).padding(32)
            } else {
                ProgressView().padding(48)
            }
        }
        .pausesForPlotDrags()
        .background(Color(.systemGroupedBackground))
        .navigationTitle(state?.name ?? "Dashboard")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                Button { Task { await step("dashboard_undo") } } label: { Icon(name: "undo-2", size: 20) }
                    .accessibilityLabel("Undo")
                    .disabled(state?.undo != true)
                    .keyboardShortcut("z", modifiers: .command)
                Button { Task { await step("dashboard_redo") } } label: { Icon(name: "redo-2", size: 20) }
                    .accessibilityLabel("Redo")
                    .disabled(state?.redo != true)
                    .keyboardShortcut("z", modifiers: [.command, .shift])
                Menu {
                    Button("Add report…") { sheet = .addReport }
                    Button("Add graph canvas…") { sheet = .addGraph }
                    Button("Add text…") { sheet = .addText }
                    Divider()
                    Button("Add filter…") { sheet = .filter(nil) }
                    Button("Add column switcher…") { sheet = .switcher }
                    Divider()
                    Button("Rename…") { sheet = .rename }
                    Button("Export as web page…") { Task { await export() } }
                    Button("Publish as web app…") { publishing = true }
                    Button("Delete dashboard", role: .destructive) { confirmDelete = true }
                } label: {
                    Icon(name: "ellipsis", size: 22)
                }
                .accessibilityLabel("Dashboard")
                .disabled(state == nil)
            }
        }
        .sheet(item: $sheet) { s in
            if let state { sheetView(s, state) }
        }
        .exporting($pending)
        .fileImporter(isPresented: $publishing, allowedContentTypes: [.folder]) { result in
            if case .success(let url) = result { Task { await publish(url) } }
        }
        .alert("Published", isPresented: Binding(get: { published != nil }, set: { if !$0 { published = nil } })) {
            Button("OK", role: .cancel) {}
        } message: {
            Text(published ?? "")
        }
        .sheet(item: $editing) { target in
            NavigationStack {
                GraphBuilderScreen(doc: doc, table: target.table, report: 0) {
                    await storeGraph(target.tile)
                }
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) { Button("Cancel") { editing = nil } }
                }
            }
            .environmentObject(library)
        }
        .confirmationDialog("Delete \(state?.name ?? "this dashboard")?", isPresented: $confirmDelete, titleVisibility: .visible) {
            Button("Delete", role: .destructive) { Task { await remove() } }
        }
        .task { await load() }
    }

    // MARK: Filters and switchers

    private func controls(_ state: DashboardState) -> some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                ForEach(state.filters) { f in
                    Menu {
                        Button("Change…") { sheet = .filter(f.column) }
                        Button("Remove filter", role: .destructive) {
                            Task { await edit(["op": "remove_filter", "column": f.column]) }
                        }
                    } label: {
                        Chip(icon: "funnel", text: f.text)
                    }
                }
                ForEach(state.switchers) { s in
                    Menu {
                        Picker(s.column, selection: Binding(get: { s.current }, set: { value in
                            Task { await edit(["op": "switcher", "column": s.column, "choices": s.choices, "current": value]) }
                        })) {
                            ForEach(s.choices, id: \.self) { Text($0).tag($0) }
                        }
                        Button("Remove switcher", role: .destructive) {
                            Task { await edit(["op": "remove_switcher", "column": s.column]) }
                        }
                    } label: {
                        Chip(icon: "arrow-left-right", text: "\(s.column): \(s.current)")
                    }
                }
            }
        }
    }

    // MARK: Tiles

    @ViewBuilder
    private func tileMenu(_ tile: DashboardTile, _ state: DashboardState) -> some View {
        if tile.kind == "text" {
            Button("Edit text…") { sheet = .editText(tile) }
        }
        if tile.graph == true {
            Button("Edit graph…") { Task { await editGraph(tile.id) } }
        }
        Button("Move up") { Task { await edit(["op": "move", "tile": tile.id, "up": true]) } }
        Button("Move down") { Task { await edit(["op": "move", "tile": tile.id, "up": false]) } }
        Menu("Width") {
            ForEach(1...max(1, state.grid_columns), id: \.self) { n in
                Button(n == state.grid_columns ? "Full width" : "\(n) of \(state.grid_columns) columns") {
                    Task { await edit(["op": "width", "tile": tile.id, "columns": n]) }
                }
            }
        }
        Button("Remove", role: .destructive) { Task { await edit(["op": "remove_tile", "tile": tile.id]) } }
    }

    @ViewBuilder
    private func sheetView(_ s: DashboardSheet, _ state: DashboardState) -> some View {
        switch s {
        case .addReport:
            AddReportSheet(tables: state.tables) { table, report in
                Task { await edit(["op": "add_report", "table": table, "report": report]) }
            }
        case .addGraph:
            GraphTableSheet(tables: state.tables) { table in
                Task { await edit(["op": "add_graph", "table": table]) }
            }
        case .addText:
            TextTileSheet(title: "Add text", text: "", heading: false) { text, heading in
                Task { await edit(["op": "add_text", "text": text, "heading": heading]) }
            }
        case .editText(let tile):
            TextTileSheet(title: "Edit text", text: tile.text ?? "", heading: tile.heading ?? false) { text, heading in
                Task { await edit(["op": "set_text", "tile": tile.id, "text": text, "heading": heading]) }
            }
        case .filter(let column):
            FilterSheet(state: state, column: column) { edit in
                Task { await self.edit(edit) }
            }
        case .switcher:
            SwitcherSheet(columns: state.columns.map(\.name)) { column, choices in
                Task { await edit(["op": "switcher", "column": column, "choices": choices]) }
            }
        case .rename:
            RenameSheet(name: state.name) { name in
                Task { await edit(["op": "rename", "name": name]) }
            }
        }
    }

    // MARK: Engine

    private func load() async {
        await doc.attach()
        guard let key = doc.projectKey else { failure = "This dashboard could not be read."; return }
        do {
            state = try await Engine.call("dashboard", ["project": key, "dashboard": id])
        } catch {
            failure = error.localizedDescription
        }
    }

    private func edit(_ edit: [String: Any]) async {
        guard let key = doc.projectKey else { return }
        do {
            state = try await Engine.call("dashboard_edit", ["project": key, "dashboard": id, "edit": edit])
            revision += 1
            await doc.reloadProject()
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func step(_ command: String) async {
        guard let key = doc.projectKey else { return }
        do {
            state = try await Engine.call(command, ["project": key, "dashboard": id])
            revision += 1
            await doc.reloadProject()
        } catch {
            library.failure = error.localizedDescription
        }
    }

    /// Open a graph canvas tile's graph (as the dashboard shows it) in the
    /// graph builder.
    private func editGraph(_ tile: Int) async {
        guard let key = doc.projectKey else { return }
        do {
            let t: LiveTile = try await Engine.call("dashboard_tile", ["project": key, "dashboard": id, "tile": tile])
            editing = TileGraph(tile: tile, table: t.table)
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func storeGraph(_ tile: Int) async {
        guard let key = doc.projectKey else { return }
        do {
            state = try await Engine.call("dashboard_tile_store", ["project": key, "dashboard": id, "tile": tile])
            revision += 1
            await doc.reloadProject()
        } catch {
            library.failure = error.localizedDescription
        }
    }

    /// Write the dashboard as a web app (page, viewer and project) into a
    /// folder the user picked.
    private func publish(_ folder: URL) async {
        guard let key = doc.projectKey else { return }
        let scoped = folder.startAccessingSecurityScopedResource()
        defer { if scoped { folder.stopAccessingSecurityScopedResource() } }
        var args: [String: Any] = ["project": key, "dashboard": id, "folder": folder.path]
        if let viewer = Bundle.main.url(forResource: "web-viewer", withExtension: nil) { args["viewer"] = viewer.path }
        if let notices = Bundle.main.url(forResource: "THIRD-PARTY-NOTICES", withExtension: "txt") { args["notices"] = notices.path }
        do {
            let _: PublishedFolder = try await Engine.call("dashboard_publish", args)
            published = "Open index.html in \(folder.lastPathComponent) from a web server."
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func export() async {
        guard let key = doc.projectKey, let state else { return }
        let out = temporaryFile("\(state.name).html")
        do {
            let _: WrittenPath = try await Engine.call("dashboard_export", ["project": key, "dashboard": id, "path": out.path])
            pending = PendingExport(url: out)
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func remove() async {
        guard let key = doc.projectKey else { return }
        do {
            let info: ProjectInfo = try await Engine.call("dashboard_remove", ["project": key, "dashboard": id])
            doc.project = info
            dismiss()
        } catch {
            library.failure = error.localizedDescription
        }
    }
}

/// A filter or switcher shown above the tiles.
struct Chip: View {
    let icon: String
    let text: String

    var body: some View {
        HStack(spacing: 6) {
            Icon(name: icon, size: 14)
            Text(text).font(.subheadline).lineLimit(1)
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 7)
        .background(Palette.accent.opacity(0.12), in: Capsule())
        .foregroundStyle(Palette.accent)
    }
}

/// One tile: a text block, a graph, or a report drawn live as the report
/// screen draws it. Its menu (move, width, remove…) is on the header's ⋯
/// and a long press of the header, so presses on plots stay theirs.
struct TileCard<MenuItems: View>: View {
    let tile: DashboardTile
    let state: DashboardState
    let project: String
    let revision: Int
    @ViewBuilder let menu: () -> MenuItems

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if tile.kind == "text" {
                HStack(alignment: .firstTextBaseline) {
                    Text(tile.text ?? "")
                        .font((tile.heading ?? false) ? .title3.weight(.bold) : .body)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    menuButton
                }
                .contentShape(Rectangle())
                .contextMenu { menu() }
            } else {
                HStack(alignment: .top) {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(tile.title ?? "").font(.headline)
                        if let meta = tile.meta, !meta.isEmpty {
                            Text(meta).font(.caption).foregroundStyle(Color.secondary)
                        }
                        ForEach(tile.switched ?? [], id: \.self) {
                            Text($0).font(.caption).foregroundStyle(Color.secondary)
                        }
                    }
                    Spacer(minLength: 8)
                    menuButton
                }
                .contentShape(Rectangle())
                .contextMenu { menu() }
                if let error = tile.error {
                    Text(error).font(.subheadline).foregroundStyle(Color.secondary)
                } else if tile.graph ?? false {
                    TilePlot(project: project, dashboard: state.id, tile: tile.id, section: "", revision: revision)
                } else {
                    LiveReportTile(project: project, dashboard: state.id, tile: tile.id, revision: revision)
                }
            }
        }
        .padding(14)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color(.secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
    }

    private var menuButton: some View {
        Menu { menu() } label: {
            Icon(name: "ellipsis", size: 18)
                .foregroundStyle(Color.secondary)
                .frame(width: 32, height: 30)
                .contentShape(Rectangle())
        }
        .accessibilityLabel("Tile options")
    }
}

/// A report tile with everything its report screen has: tables, every plot
/// drawn natively with its gestures and linked selection, the Response
/// Explorer and the 3-D surface, on the dashboard's filtered rows. The
/// engine holds the tile as a working table (`dashboard_tile`), opened
/// again whenever the dashboard changes.
struct LiveReportTile: View {
    let project: String
    let dashboard: String
    let tile: Int
    let revision: Int
    @State private var table: String?
    @State private var rows: TableRows?
    @State private var content: ReportContent?
    @State private var failure: String?
    /// Moves on each time the tile is opened again, so the explorer and
    /// surface fit again.
    @State private var opened = 0
    /// By section key (SectionKeys), which lasts while the rows change.
    @State private var viewports: [String: [Int: Viewport]] = [:]
    @State private var collapsed: [String: [Int]] = [:]
    @State private var fullScreen: String?
    @State private var explorerTitle = "Response Explorer"
    @State private var explorerSettings: [Double]?
    @State private var camera = SurfaceCamera()

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            if let content, let table, let rows {
                ForEach(Array(content.sections.enumerated()), id: \.offset) { i, section in
                    if !section.closed {
                        VStack(alignment: .leading, spacing: 6) {
                            HStack(alignment: .firstTextBaseline) {
                                Text(section.title).font(.subheadline.weight(.semibold))
                                Spacer(minLength: 8)
                                if section.chart != nil { chartMenu(i, section) }
                            }
                            SectionBody(section: section, table: table, report: 0, rows: rows,
                                        viewports: viewportBinding(i), toggleNode: { toggle(node: $0, in: i) })
                        }
                    }
                }
                if content.explorer == true {
                    VStack(alignment: .leading, spacing: 6) {
                        Text(explorerTitle).font(.subheadline.weight(.semibold))
                        ExplorerSection(table: table, report: 0, revision: opened, title: $explorerTitle) {
                            explorerSettings = $0
                        }
                    }
                }
                if content.surface == true {
                    VStack(alignment: .leading, spacing: 6) {
                        HStack(alignment: .firstTextBaseline) {
                            Text("3-D Response Surface").font(.subheadline.weight(.semibold))
                            Spacer(minLength: 8)
                            Menu {
                                Button("Reset view") { camera = SurfaceCamera() }.disabled(camera == SurfaceCamera())
                                Button("View from above") { camera = SurfaceCamera(azimuth: 0, elevation: 90, zoom: camera.zoom) }
                                Button("Side view") { camera = SurfaceCamera(azimuth: 0, elevation: 0, zoom: camera.zoom) }
                            } label: {
                                Icon(name: "ellipsis", size: 16).foregroundStyle(Color.secondary).frame(width: 30, height: 26)
                            }
                            .accessibilityLabel("3-D Response Surface options")
                        }
                        SurfaceSection(table: table, report: 0, revision: opened,
                                       settings: content.explorer == true ? explorerSettings : nil,
                                       rows: rows, camera: $camera)
                    }
                }
            } else if let failure {
                Text(failure).font(.subheadline).foregroundStyle(Color.secondary)
            } else {
                ProgressView().frame(maxWidth: .infinity, minHeight: 120)
            }
        }
        .fullScreenCover(item: Binding(get: { fullScreen.map(TileChartIndex.init) }, set: { fullScreen = $0?.id })) { item in
            if let rows, let content, let i = SectionKeys.of(content.sections).firstIndex(of: item.id),
               let section = content.sections[safe: i], let chart = section.chart {
                FullScreenChart(title: section.title, chart: chart, rows: rows, viewports: viewportBinding(i),
                                toggleNode: { toggle(node: $0, in: i) })
            }
        }
        .task(id: revision) { await open() }
        .onChange(of: collapsed) { _ in Task { await load() } }
    }

    private func chartMenu(_ i: Int, _ section: ReportSection) -> some View {
        Menu {
            Button("Reset view") { viewports[key(i)] = nil }
                .disabled((viewports[key(i)] ?? [:]).isEmpty)
            Button("Full screen") { fullScreen = key(i) }
            if section.chart?.form == "tree" {
                Button("Show all branches") { collapsed[key(i)] = nil }.disabled(collapsed[key(i)] == nil)
            }
        } label: {
            Icon(name: "ellipsis", size: 16).foregroundStyle(Color.secondary).frame(width: 30, height: 26)
        }
        .accessibilityLabel("\(section.title) options")
    }

    /// Open (or refresh) the tile's working table, then read its report.
    private func open() async {
        do {
            let t: LiveTile = try await Engine.call("dashboard_tile", ["project": project, "dashboard": dashboard, "tile": tile])
            // The table now holds other rows: read its row states again.
            RowStore.shared.forget(t.table)
            rows = RowStore.shared.rows(t.table)
            table = t.table
            opened += 1
            await load()
        } catch {
            failure = error.localizedDescription
        }
    }

    private func load() async {
        guard let table else { return }
        do {
            // The engine folds branches by section number.
            let folded = foldedSections(content)
            var c = try await read(table, folded)
            let now = foldedSections(c)
            if now != folded { c = try await read(table, now) }
            content = c
            // Its plot is no longer in the tile.
            if let shown = fullScreen, !SectionKeys.of(c.sections).contains(shown) { fullScreen = nil }
            failure = nil
        } catch {
            failure = error.localizedDescription
        }
    }

    private func read(_ table: String, _ folded: [String: [Int]]) async throws -> ReportContent {
        var args: [String: Any] = ["table": table, "report": 0]
        if !folded.isEmpty { args["collapsed"] = folded }
        return try await Engine.call("report", args)
    }

    /// The folded branches by the number each section has in `c`.
    private func foldedSections(_ c: ReportContent?) -> [String: [Int]] {
        guard let c, !collapsed.isEmpty else { return [:] }
        return Dictionary(uniqueKeysWithValues: SectionKeys.of(c.sections).enumerated().compactMap { i, key in
            collapsed[key].map { (String(i), $0) }
        })
    }

    private func key(_ i: Int) -> String {
        content.map { SectionKeys.of($0.sections) }?[safe: i] ?? ""
    }

    private func viewportBinding(_ i: Int) -> Binding<[Int: Viewport]> {
        let k = key(i)
        return Binding(get: { viewports[k] ?? [:] }, set: { viewports[k] = $0 })
    }

    private func toggle(node: Int, in section: Int) {
        let k = key(section)
        var list = collapsed[k] ?? []
        if let at = list.firstIndex(of: node) { list.remove(at: at) } else { list.append(node) }
        collapsed[k] = list.isEmpty ? nil : list
    }
}

/// The working table of a report tile.
private struct LiveTile: Decodable {
    let table: String
    let report: Int
}

/// A graph canvas tile open in the graph builder: the tile and its working table.
private struct TileGraph: Identifiable {
    let tile: Int
    let table: String
    var id: Int { tile }
}

private struct PublishedFolder: Decodable { let folder: String }

/// Pick the table a new graph canvas tile draws from.
private struct GraphTableSheet: View {
    @Environment(\.dismiss) private var dismiss
    let tables: [DashboardTable]
    let pick: (String) -> Void

    var body: some View {
        NavigationStack {
            List(tables, id: \.table) { t in
                Button {
                    pick(t.table)
                    dismiss()
                } label: {
                    RowLabel(t.name, icon: "chart-scatter")
                }
                .tint(Color.primary)
            }
            .navigationTitle("Graph canvas")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } } }
        }
        .presentationDetents([.medium, .large])
    }
}

private struct TileChartIndex: Identifiable { let id: String }

/// A tile's plot (or a graph tile's graph), drawn on the filtered rows.
struct TilePlot: View {
    let project: String
    let dashboard: String
    let tile: Int
    let section: String
    private struct Drawn: Equatable { let revision: Int; let dark: Bool }
    let revision: Int
    @Environment(\.colorScheme) private var scheme
    @State private var image: UIImage?
    @State private var failure: String?

    var body: some View {
        Group {
            if let image {
                Image(uiImage: image).resizable().scaledToFit()
                    .accessibilityLabel(section.isEmpty ? "Graph" : "\(section) plot")
            } else if let failure {
                Text(failure).font(.footnote).foregroundStyle(Color.secondary)
            } else {
                ProgressView().frame(maxWidth: .infinity, minHeight: 160)
            }
        }
        .task(id: Drawn(revision: revision, dark: scheme == .dark)) {
            do {
                let p: PlotPicture = try await Engine.call("dashboard_plot", [
                    "project": project, "dashboard": dashboard, "tile": tile, "section": section,
                    "width": Double(UIScreen.main.bounds.width - 60), "dark": scheme == .dark,
                ])
                image = Data(base64Encoded: p.png).flatMap(UIImage.init(data:))
                failure = image == nil ? "The picture could not be read." : nil
            } catch {
                failure = error.localizedDescription
            }
        }
    }
}

// MARK: - Sheets

private struct AddReportSheet: View {
    let tables: [DashboardTable]
    let add: (String, Int) -> Void
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            List {
                ForEach(tables, id: \.table) { t in
                    Section(t.name) {
                        if t.reports.isEmpty { Text("No reports").foregroundStyle(Color.secondary) }
                        ForEach(t.reports, id: \.index) { r in
                            Button(r.title) {
                                add(t.table, r.index)
                                dismiss()
                            }
                            .foregroundStyle(Color.primary)
                        }
                    }
                }
            }
            .navigationTitle("Add report")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } } }
        }
    }
}

private struct TextTileSheet: View {
    let title: String
    @State var text: String
    @State var heading: Bool
    let done: (String, Bool) -> Void
    @Environment(\.dismiss) private var dismiss
    /// Done or Cancel was tapped (anything else that closes the sheet, such
    /// as a swipe down or a tap outside it, keeps the text).
    @State private var closed = false

    private var empty: Bool { text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }

    var body: some View {
        NavigationStack {
            Form {
                TextField("Text", text: $text, axis: .vertical).lineLimit(3...10)
                Toggle("Heading", isOn: $heading)
            }
            .onDisappear {
                if !closed && !empty { done(text, heading) }
            }
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") {
                        closed = true
                        dismiss()
                    }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") {
                        closed = true
                        done(text, heading)
                        dismiss()
                    }
                    .disabled(empty)
                }
            }
        }
    }
}

/// Add or change a filter: levels to keep, or a range of a continuous column.
private struct FilterSheet: View {
    let state: DashboardState
    let column: String?
    let done: ([String: Any]) -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var chosen = ""
    @State private var keep: Set<String> = []
    @State private var levels: [String] = []
    @State private var min = ""
    @State private var max = ""

    private var continuous: Bool { state.columns.first { $0.name == chosen }?.continuous ?? false }

    var body: some View {
        NavigationStack {
            Form {
                if column == nil {
                    Picker("Column", selection: $chosen) {
                        Text("Choose").tag("")
                        ForEach(state.columns, id: \.name) { Text($0.name).tag($0.name) }
                    }
                }
                if !chosen.isEmpty {
                    if continuous {
                        Section("Keep rows from") {
                            TextField("Lowest", text: $min).keyboardType(.numbersAndPunctuation)
                            TextField("Highest", text: $max).keyboardType(.numbersAndPunctuation)
                        }
                    } else {
                        Section("Keep") {
                            ForEach(levels, id: \.self) { level in
                                Button {
                                    if keep.contains(level) { keep.remove(level) } else { keep.insert(level) }
                                } label: {
                                    HStack {
                                        Text(level).foregroundStyle(Color.primary)
                                        Spacer()
                                        if keep.contains(level) { Icon(name: "check", size: 16).foregroundStyle(Palette.accent) }
                                    }
                                }
                                .accessibilityAddTraits(keep.contains(level) ? .isSelected : [])
                            }
                        }
                    }
                }
            }
            .navigationTitle(column == nil ? "Add filter" : "Filter \(column ?? "")")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") {
                        if continuous {
                            done(["op": "filter", "column": chosen, "min": TypedNumber.parse(min) ?? 0, "max": TypedNumber.parse(max) ?? 0])
                        } else {
                            done(["op": "filter", "column": chosen, "levels": levels.filter(keep.contains) + keep.subtracting(levels).sorted()])
                        }
                        dismiss()
                    }
                    .disabled(chosen.isEmpty || (continuous ? TypedNumber.parse(min) == nil || TypedNumber.parse(max) == nil : keep.isEmpty))
                }
            }
            .onAppear(perform: start)
            .onChange(of: chosen) { c in
                // Another column has other values to keep.
                if column == nil {
                    keep = Set(state.filters.first { $0.column == c }?.levels ?? [])
                    levels = []
                }
                Task { await readLevels() }
            }
        }
    }

    private func start() {
        guard let column else { return }
        chosen = column
        if let f = state.filters.first(where: { $0.column == column }) {
            keep = Set(f.levels ?? [])
            levels = f.all ?? []
            if let lo = f.min { min = String(lo) }
            if let hi = f.max { max = String(hi) }
        }
    }

    /// The column's values (from the first table that has it).
    private func readLevels() async {
        let asked = chosen
        if let f = state.filters.first(where: { $0.column == asked }), let all = f.all {
            levels = all
            return
        }
        for t in state.tables {
            if let list: LevelList = try? await Engine.call("levels", ["table": t.table, "column": asked]) {
                guard asked == chosen else { return }
                levels = list.levels
                return
            }
        }
    }
}

/// Add a column switcher: a column the tiles use and the columns it can swap to.
private struct SwitcherSheet: View {
    let columns: [String]
    let done: (String, [String]) -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var column = ""
    @State private var choices: [String] = []

    var body: some View {
        NavigationStack {
            Form {
                Picker("Column the tiles use", selection: $column) {
                    Text("Choose").tag("")
                    ForEach(columns, id: \.self) { Text($0).tag($0) }
                }
                Section("Can switch to") {
                    ForEach(columns.filter { $0 != column }, id: \.self) { c in
                        Button {
                            if let i = choices.firstIndex(of: c) { choices.remove(at: i) } else { choices.append(c) }
                        } label: {
                            HStack {
                                Text(c).foregroundStyle(Color.primary)
                                Spacer()
                                if choices.contains(c) { Icon(name: "check", size: 16).foregroundStyle(Palette.accent) }
                            }
                        }
                        .accessibilityAddTraits(choices.contains(c) ? .isSelected : [])
                    }
                }
            }
            .navigationTitle("Add column switcher")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") {
                        done(column, [column] + choices.filter { $0 != column })
                        dismiss()
                    }
                    .disabled(column.isEmpty || choices.filter { $0 != column }.isEmpty)
                }
            }
        }
    }
}

/// Rename something by typing its new name.
struct RenameSheet: View {
    @State var name: String
    var title = "Rename"
    var action = "Rename"
    let done: (String) -> Void
    @Environment(\.dismiss) private var dismiss
    @FocusState private var typing: Bool

    var body: some View {
        NavigationStack {
            Form { TextField("Name", text: $name).focused($typing) }
                .onAppear { typing = true }
                .navigationTitle(title)
                .navigationBarTitleDisplayMode(.inline)
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                    ToolbarItem(placement: .confirmationAction) {
                        Button(action) {
                            done(name.trimmingCharacters(in: .whitespaces))
                            dismiss()
                        }
                        .disabled(name.trimmingCharacters(in: .whitespaces).isEmpty)
                    }
                }
        }
    }
}
