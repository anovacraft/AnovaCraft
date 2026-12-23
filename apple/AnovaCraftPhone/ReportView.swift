// One report as stacked, collapsible cards: tables with aligned numbers,
// notes, formulas, the Effect Pareto as native bars, and every plot drawn
// natively (ChartView) with linked selection, axis rulers and Reset view.
// Each card's ⋯ menu and the toolbar's hold the report's options (its
// "Show in report" switches), the row commands and the plot's own; a
// report with its Response Explorer on ends with the explorer. Share
// makes a PDF.

import SwiftUI

/// Names for a report's sections that last while its numbers change: the
/// title without its figures and notes in parentheses, numbered where
/// several share one ("Score Plot (PC1 72.9%, …)" is "Score Plot#1").
enum SectionKeys {
    static func of(_ sections: [ReportSection]) -> [String] {
        var seen: [String: Int] = [:]
        return sections.map { s in
            let name = stem(s.title)
            seen[name, default: 0] += 1
            return "\(name)#\(seen[name] ?? 1)"
        }
    }

    private static func stem(_ title: String) -> String {
        var depth = 0
        var kept = ""
        for c in title {
            if c == "(" { depth += 1 } else if c == ")" { depth = max(0, depth - 1) } else if depth == 0, !c.isNumber { kept.append(c) }
        }
        return kept.trimmingCharacters(in: .whitespaces)
    }
}

struct ReportScreen: View {
    let doc: OpenDocument
    let table: String
    let index: Int

    var body: some View {
        ReportPane(doc: doc, table: table, index: index, rows: RowStore.shared.rows(table))
    }
}

private struct ReportPane: View {
    @EnvironmentObject private var library: Library
    @Environment(\.tabPages) private var pages
    @ObservedObject var doc: OpenDocument
    let table: String
    /// The report: the engine's number for it once it is read, so this
    /// screen keeps to it when others are run or removed.
    @State var index: Int
    @State private var bootstrapping: Int?
    @State private var bootstrapShown = false
    @ObservedObject var rows: TableRows
    @State private var content: ReportContent?
    @State private var failure: String?
    /// What is open, zoomed and folded goes by section (`key(_:)`), so it
    /// stays with its section when an option adds or removes others.
    @State private var open: Set<String> = []
    /// The sections seen so far: a new one opens as the report says.
    @State private var known: Set<String> = []
    @State private var sharing: URL?
    @State private var switches: [ReportSwitch] = []
    @State private var columnOffers: [ReportColumnOffer] = []
    @State private var actions: [ReportAction] = []
    @State private var duplicating = false
    @State private var notice: String?
    @Environment(\.dismiss) private var dismiss
    @State private var savedColumn: String?
    /// Changes when an option changes, so the report computes again.
    @State private var version = 0
    @State private var viewports: [String: [Int: Viewport]] = [:]
    @State private var collapsed: [String: [Int]] = [:]
    @State private var fullScreen: String?
    @State private var explorerOpen = true
    @State private var explorerTitle = "Response Explorer"
    @State private var explorerSettings: [Double]?
    @State private var surfaceOpen = true
    @State private var camera = SurfaceCamera()
    @StateObject private var explain = ExplainModel()
    @State private var contourLook = false
    @StateObject private var scope = ReportScopeModel()
    @State private var settingsSheet: ReportSettingsSheet?

    private struct Reload: Equatable {
        let revision: Int
        let version: Int
        let collapsed: [String: [Int]]
    }

    var body: some View {
        // A saved graph opens in the graph builder, which draws it.
        if content?.analysis == "graph" {
            GraphBuilderScreen(doc: doc, table: table, report: index)
        } else {
            page
        }
    }

    private var page: some View {
        ScrollView {
            if let content {
                VStack(alignment: .leading, spacing: 12) {
                    Text(content.title)
                        .font(.title2.weight(.bold))
                        .padding(.horizontal, 4)
                    ReportScopeBar(model: scope, table: table, report: index, version: version) {
                        version += 1
                        Task { await doc.refresh(table) }
                    }
                    ForEach(Array(content.sections.enumerated()), id: \.offset) { i, section in
                        SectionCard(title: section.title, isOpen: open.contains(key(i)), toggle: {
                            if open.contains(key(i)) { open.remove(key(i)) } else { open.insert(key(i)) }
                        }, menu: { sectionMenu(i, section) }) {
                            SectionBody(section: section, table: table, report: index, rows: rows,
                                        viewports: viewportBinding(i), toggleNode: { toggle(node: $0, in: i) })
                                // A contour map draws again when its look changes.
                                .id(section.contours == true ? version : 0)
                        }
                    }
                    if content.analysis == "several-responses" {
                        SeveralResponsesCards(table: table, report: index, revision: rows.revision &+ version) {
                            version += 1
                        }
                    }
                    if content.explorer == true {
                        SectionCard(title: explorerTitle, isOpen: explorerOpen, toggle: { explorerOpen.toggle() },
                                    menu: { optionItems }) {
                            ExplorerSection(table: table, report: index, revision: rows.revision &+ version,
                                            title: $explorerTitle) { explorerSettings = $0 }
                        }
                    }
                    if content.scatter3d == true {
                        SectionCard(title: "3-D Scatter Plot", isOpen: surfaceOpen, toggle: { surfaceOpen.toggle() },
                                    menu: { surfaceMenu }) {
                            Scatter3DSection(table: table, report: index, revision: rows.revision &+ version &+ rows.hiddenRevision,
                                             rows: rows, camera: $camera)
                        }
                    }
                    if content.surface == true {
                        SectionCard(title: content.surface_title ?? "3-D Response Surface", isOpen: surfaceOpen, toggle: { surfaceOpen.toggle() },
                                    menu: { surfaceMenu }) {
                            SurfaceSection(table: table, report: index, revision: rows.revision &+ version &+ rows.hiddenRevision,
                                           settings: content.explorer == true ? explorerSettings : nil,
                                           rows: rows, camera: $camera)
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
        .navigationTitle(doc.table(table)?.name ?? "Report")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                Menu {
                    optionItems
                    rowsMenu
                    ReportScopeMenu(model: scope)
                    ReportActionItems(actions: actions) { a in Task { await perform(a) } }
                    reportItems
                } label: {
                    Icon(name: "ellipsis", size: 22)
                }
                .accessibilityLabel("Report options")
                .disabled(content == nil)
                Button { Task { await share() } } label: { Icon(name: "share", size: 22) }
                    .accessibilityLabel("Share as PDF")
                    .disabled(content == nil)
            }
        }
        .sheet(isPresented: $contourLook) {
            ContourLookScreen(table: table, report: index) { version += 1 }
        }
        .sheet(item: Binding(get: { sharing.map(SharedFile.init) }, set: { if $0 == nil { sharing = nil } })) { file in
            ActivityView(items: [file.url])
        }
        .fullScreenCover(item: Binding(get: { fullScreen.map(FullScreenIndex.init) }, set: { fullScreen = $0?.id })) { item in
            if let i = position(item.id), let section = content?.sections[safe: i], let chart = section.chart {
                FullScreenChart(title: section.title, chart: chart, rows: rows, viewports: viewportBinding(i),
                                toggleNode: { toggle(node: $0, in: i) },
                                plot: plotRef(i, section), changed: { version += 1 })
                    .environmentObject(library)
            }
        }
        .sheet(isPresented: $duplicating) {
            DuplicateReportSheet(table: table, report: index) { target, id in
                library.push(Route.report(target.id, id, 0), on: pages)
            }
            .environmentObject(library)
        }
        .alert(notice ?? "", isPresented: Binding(get: { notice != nil }, set: { if !$0 { notice = nil } })) {
            Button("OK", role: .cancel) {}
        }
        .alert("Added “\(savedColumn ?? "")” to the table.", isPresented: Binding(get: { savedColumn != nil }, set: { if !$0 { savedColumn = nil } })) {
            Button("OK", role: .cancel) {}
        }
        .alert("Rows", isPresented: Binding(get: { rows.failure != nil }, set: { if !$0 { rows.failure = nil } })) {
            Button("OK", role: .cancel) {}
        } message: {
            Text(rows.failure ?? "")
        }
        .sheet(isPresented: Binding(get: { bootstrapping != nil }, set: { if !$0 { bootstrapping = nil } })) {
            if let section = bootstrapping {
                BootstrapSheet(doc: doc, table: table, report: index, section: section) {
                    bootstrapping = nil
                    // Once this sheet has gone, show the new report.
                    Task {
                        try? await Task.sleep(nanoseconds: 600_000_000)
                        bootstrapShown = true
                    }
                }
            }
        }
        .sheet(isPresented: $bootstrapShown) {
            NavigationStack {
                ReportScreen(doc: doc, table: table, index: 0)
                    .toolbar {
                        ToolbarItem(placement: .cancellationAction) { Button("Done") { bootstrapShown = false } }
                    }
            }
            .environmentObject(library)
        }
        .plotTools { version += 1 }
        .reportSettingsSheets($settingsSheet, doc: doc, table: table, report: index,
                              changed: { version += 1 })
        .task(id: Reload(revision: rows.revision, version: version, collapsed: collapsed)) { await load() }
    }

    private func load() async {
        do {
            // The engine folds branches by section number.
            let folded = foldedSections(content)
            var c: ReportContent = try await Engine.call("report", reportArgs(folded))
            let now = foldedSections(c)
            if now != folded { c = try await Engine.call("report", reportArgs(now)) }
            if Task.isCancelled { return }
            if let before = content?.title, before != c.title {
                // Another column: its values have another range.
                viewports = [:]
            }
            content = c
            if let number = c.report, number != index { index = number }
            failure = nil
            let keys = SectionKeys.of(c.sections)
            // Its plot is no longer in the report.
            if let shown = fullScreen, !keys.contains(shown) { fullScreen = nil }
            for (key, section) in zip(keys, c.sections) where !known.contains(key) && !section.closed { open.insert(key) }
            known.formUnion(keys)
            let o: ReportOptions = try await Engine.call("report_options", ["table": table, "report": index])
            switches = o.switches
            let offers: ReportColumnOffers = try await Engine.call("report_columns", ["table": table, "report": index])
            columnOffers = offers.columns
            await explain.load(table: table, report: index)
            let a: ReportActions = try await Engine.call("report_actions", ["table": table, "report": index])
            actions = a.actions
        } catch {
            if content == nil { failure = error.localizedDescription } else { library.failure = error.localizedDescription }
        }
    }

    private func reportArgs(_ folded: [String: [Int]]) -> [String: Any] {
        var args: [String: Any] = ["table": table, "report": index]
        if !folded.isEmpty { args["collapsed"] = folded }
        return args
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

    private func position(_ key: String) -> Int? {
        content.flatMap { SectionKeys.of($0.sections).firstIndex(of: key) }
    }

    /// Section `i`'s plot, for its plot menu items.
    private func plotRef(_ i: Int, _ section: ReportSection) -> PlotRef {
        PlotRef(table: table, report: index, section: i, title: section.title, view: viewports[key(i)]?[0],
                tables: doc.tables.map(\.id))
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

    /// The report's "Show in report" switches, then the columns it can add
    /// to its table.
    @ViewBuilder private var optionItems: some View {
        ReportSettingsMenuItems(analysis: content?.analysis, sheet: $settingsSheet)
        if !columnOffers.isEmpty {
            Menu("Save to the table") {
                ForEach(columnOffers) { c in
                    Button(c.label) { Task { await saveColumn(c) } }
                }
            }
        }
        // The 3-D view's switches (drop lines, wireframe, floor map…) join
        // the report's own.
        let shown = switches + (content?.view_switches ?? [])
        if !shown.isEmpty {
            Menu("Show in report") {
                ForEach(shown) { s in
                    Toggle(s.label, isOn: Binding(get: { s.on }, set: { on in Task { await setOption(s, on) } }))
                }
            }
        }
        ExplainItems(model: explain, rows: rows, table: table, report: index, offers: columnOffers,
                     changed: { version += 1 },
                     saved: { name in Task { await doc.refresh(table); savedColumn = name } },
                     failed: { library.failure = $0 })
    }

    private var rowsMenu: some View {
        Menu("Rows") { RowMenuItems(rows: rows) }
    }

    @ViewBuilder private var surfaceMenu: some View {
        Section {
            Button("Reset view") { camera = SurfaceCamera() }.disabled(camera == SurfaceCamera())
            Button("View from above") { camera = SurfaceCamera(azimuth: 0, elevation: 90, zoom: camera.zoom) }
            Button("Side view") { camera = SurfaceCamera(azimuth: 0, elevation: 0, zoom: camera.zoom) }
        }
        if content?.sections.contains(where: { $0.contours == true }) == true {
            Button("Contour look…") { contourLook = true }
        }
        rowsMenu
        optionItems
    }

    @ViewBuilder private func sectionMenu(_ i: Int, _ section: ReportSection) -> some View {
        if section.contours == true {
            Button("Contour look…") { contourLook = true }
        }
        if section.chart != nil {
            Section {
                Button("Reset view") { viewports[key(i)] = nil }
                    .disabled((viewports[key(i)] ?? [:]).isEmpty)
                Button("Full screen") { fullScreen = key(i) }
                if section.chart?.form == "tree" {
                    Button("Show all branches") { collapsed[key(i)] = nil }.disabled(collapsed[key(i)] == nil)
                }
            }
            // The submenus come first: the plot's own items fill a screen.
            rowsMenu
            optionItems
            PlotMenuItems(plot: plotRef(i, section))
        }
        if section.kind == "table" {
            Section {
                Button("Copy table") { copyTable(section) }
                Button("Save as data table") { Task { await saveTable(i) } }
                if content?.analysis != "bootstrap" {
                    Button("Bootstrap…") { bootstrapping = i }
                }
            }
        }
        if section.chart == nil { optionItems }
    }

    /// The whole report's items: fold its sections, reuse it elsewhere,
    /// export it, remove it.
    @ViewBuilder private var reportItems: some View {
        Section {
            Menu("Add to dashboard") {
                ForEach(doc.project?.dashboards ?? []) { d in
                    Button(d.name) { Task { await addToDashboard(d.id) } }
                }
                Button("New dashboard") { Task { await addToDashboard(nil) } }
            }
            Button("Duplicate on another table…") { duplicating = true }
            Button("Copy as script") { Task { await copyScript() } }
            Menu("Export as") {
                ForEach(ReportExportFormat.allCases) { f in
                    Button(f.label) { Task { await export(f) } }
                }
            }
        }
        Section {
            Button("Collapse all sections") { open = [] }
            Button("Expand all sections") { open = known }
        }
        Section {
            Button("Remove report", role: .destructive) { Task { await remove() } }
        }
    }

    private func perform(_ a: ReportAction) async {
        do {
            let r: ReportActionResult = try await Engine.call("report_action", ["table": table, "report": index, "action": a.id])
            if let t = r.table {
                try await doc.adopt([t])
                library.push(Route.table(doc.id, t.id), on: pages)
            } else if let n = r.opened, n > 0 {
                await doc.refresh(table)
                library.push(Route.report(doc.id, table, 0), on: pages)
            } else {
                await doc.refresh(table)
                await rows.load()
                notice = r.message
            }
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func copyTable(_ section: ReportSection) {
        let lines = [section.columns ?? []] + (section.rows ?? [])
        UIPasteboard.general.string = lines.map { $0.joined(separator: "\t") }.joined(separator: "\n")
    }

    private func saveTable(_ i: Int) async {
        do {
            let made: MadeTable = try await Engine.call("section_table", ["table": table, "report": index, "section": i])
            try await doc.adopt([made.table])
            library.push(Route.table(doc.id, made.table.id), on: pages)
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func copyScript() async {
        do {
            let s: ScriptText = try await Engine.call("report_script", ["table": table, "report": index])
            UIPasteboard.general.string = s.script
            notice = "Script copied."
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func addToDashboard(_ dashboard: String?) async {
        await doc.attach()
        guard let key = doc.projectKey else { return }
        let tile: [String: Any] = ["op": "add_report", "table": table, "report": index]
        do {
            if let dashboard {
                try await Engine.run("dashboard_edit", ["project": key, "dashboard": dashboard, "edit": tile])
            } else {
                let name = "Dashboard \((doc.project?.dashboards.count ?? 0) + 1)"
                try await Engine.run("dashboard_new", ["project": key, "name": name, "tiles": [tile]])
            }
            await doc.reloadProject()
            notice = "Added to the dashboard."
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func export(_ format: ReportExportFormat) async {
        let base = fileName(content?.title ?? "Report")
        // Markdown writes its pictures beside it: a folder holds both.
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent("report-\(UUID().uuidString)")
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let out = folder.appendingPathComponent(base).appendingPathExtension(format.rawValue)
        do {
            let _: WrittenFiles = try await Engine.call("export_reports", ["table": table, "path": out.path, "reports": [index]])
            sharing = format == .md ? folder : out
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func remove() async {
        do {
            try await Engine.run("close_report", ["table": table, "report": index])
            await doc.refresh(table)
            dismiss()
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func saveColumn(_ c: ReportColumnOffer) async {
        do {
            try await Engine.run("save_report_columns", ["table": table, "report": index, "keys": [c.key]])
            await doc.refresh(table)
            savedColumn = c.name
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func setOption(_ s: ReportSwitch, _ on: Bool) async {
        do {
            try await Engine.run("set_report_option", ["table": table, "report": index, "key": s.key, "on": on])
            version += 1
            await doc.refresh(table)
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func share() async {
        let base = fileName(content?.title ?? "Report")
        let url = FileManager.default.temporaryDirectory.appendingPathComponent(base).appendingPathExtension("pdf")
        try? FileManager.default.removeItem(at: url)
        do {
            try await Engine.run("export_report", ["table": table, "report": index, "path": url.path])
            sharing = url
        } catch {
            library.failure = error.localizedDescription
        }
    }
}

private struct FullScreenIndex: Identifiable { let id: String }

extension Array {
    subscript(safe i: Int) -> Element? { indices.contains(i) ? self[i] : nil }
}

struct SharedFile: Identifiable {
    let url: URL
    var id: URL { url }
}

/// The system share sheet.
struct ActivityView: UIViewControllerRepresentable {
    let items: [Any]

    func makeUIViewController(context: Context) -> UIActivityViewController {
        UIActivityViewController(activityItems: items, applicationActivities: nil)
    }

    func updateUIViewController(_ controller: UIActivityViewController, context: Context) {}
}

/// A collapsible card with the section's title as its header and its ⋯
/// options menu (also on a long press of the header).
struct SectionCard<Content: View, MenuItems: View>: View {
    let title: String
    let isOpen: Bool
    let toggle: () -> Void
    @ViewBuilder let menu: () -> MenuItems
    @ViewBuilder let content: () -> Content

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                Button(action: { withAnimation(.easeInOut(duration: 0.2)) { toggle() } }) {
                    HStack(alignment: .firstTextBaseline) {
                        Text(title)
                            .font(.headline)
                            .multilineTextAlignment(.leading)
                        Spacer(minLength: 8)
                        Icon(name: "chevron-down", size: 16)
                            .foregroundStyle(Color.secondary)
                            .rotationEffect(.degrees(isOpen ? 0 : -90))
                    }
                    .contentShape(Rectangle())
                    .frame(minHeight: 30)
                }
                .buttonStyle(.plain)
                .accessibilityValue(isOpen ? "Open" : "Closed")
                .contextMenu { menu() }
                Menu { menu() } label: {
                    Icon(name: "ellipsis", size: 18)
                        .foregroundStyle(Color.secondary)
                        .frame(width: 32, height: 30)
                        .contentShape(Rectangle())
                }
                .accessibilityLabel("\(title) options")
            }
            if isOpen {
                content()
            }
        }
        .padding(14)
        .background(Color(.secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
    }
}

struct SectionBody: View {
    let section: ReportSection
    let table: String
    let report: Int
    @ObservedObject var rows: TableRows
    @Binding var viewports: [Int: Viewport]
    var toggleNode: ((Int) -> Void)?

    var body: some View {
        switch section.kind {
        case "table":
            FormattedTable(columns: section.columns ?? [], rows: section.rows ?? [], numeric: section.numeric ?? [])
        case "note":
            Text(section.text ?? "").font(.subheadline).foregroundStyle(Color.secondary)
        case "formula":
            ScrollView(.horizontal) {
                Text(section.text ?? "").font(.system(.footnote, design: .monospaced)).textSelection(.enabled)
            }
        case "pareto":
            ParetoSection(effects: section.effects ?? [], test: section.test)
        case "chart":
            if let chart = section.chart {
                ChartSection(chart: chart, rows: rows, viewports: $viewports, toggleNode: toggleNode)
            }
        default:
            // A plot the engine has no native drawing for, as a picture.
            PlotSection(table: table, report: report, title: section.title)
        }
    }
}

/// A report table with numbers right-aligned in tabular digits. It is
/// drawn at full size when it fits the card, else in smaller type, else at
/// that size scrolling sideways with a fade at the cut edge. Long row labels
/// wrap rather than being shortened.
struct TableSection: View {
    let columns: [String]
    let rows: [[String]]
    let numeric: [Bool]
    /// Rows laid out: every row of a grid is, on screen or not, so a very
    /// long table starts with its first ones.
    @State private var shown = 200

    private func isNumeric(_ j: Int) -> Bool { j < numeric.count && numeric[j] }

    /// The width of `text` on one line in `style`.
    private static func width(_ text: String, _ style: UIFont.TextStyle) -> CGFloat {
        ceil((text as NSString).size(withAttributes: [.font: UIFont.preferredFont(forTextStyle: style)]).width) + 1
    }

    /// The least width that sets `heading` in at most three lines without
    /// breaking a word.
    private static func stacked(_ heading: String) -> CGFloat {
        let words = heading.split(separator: " ").map { width(String($0), .caption1) }
        let gap = width(" ", .caption1)
        var room = words.max() ?? 0
        func lines(_ room: CGFloat) -> Int {
            var count = 1, used: CGFloat = 0
            for w in words {
                if used > 0, used + gap + w > room { count += 1; used = w } else { used += (used > 0 ? gap : 0) + w }
            }
            return count
        }
        while lines(room) > 3 { room += 6 }
        return room
    }

    /// Wrapping cells get a fixed width (their text on one line, at most
    /// `cap`): with only a maximum, the grid sizes their row for one line and
    /// the wrapped text runs over the rules.
    private func labelWidth(small: Bool) -> CGFloat {
        let style: UIFont.TextStyle = small ? .footnote : .subheadline
        let labels = rows.prefix(shown).compactMap(\.first).map { Self.width($0, style) }
        let heading = columns.first.map { Self.width($0, .caption1) } ?? 0
        return min(max(labels.max() ?? 0, heading), 150)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            table
            if rows.count > shown {
                Button("Show more rows (\(shown) of \(rows.count) shown)") { shown += 500 }
                    .font(.footnote)
            }
        }
    }

    /// Whether the tight grid shows every text cell whole. The fit is judged
    /// by width alone, so long text (a tree leaf's rule) would lose its end
    /// there; such a table scrolls sideways instead.
    private var tightKeepsText: Bool {
        let size = UIFont.preferredFont(forTextStyle: .footnote).pointSize
        func whole(_ text: String, width: CGFloat, most: Int) -> Bool {
            let set = LabelFit.lines(text, width: width, size: size)
            return set.count <= most && set.allSatisfy { LabelFit.width($0, size: size) <= width }
        }
        let first = min(labelWidth(small: true), 110)
        return rows.prefix(shown).allSatisfy { row in
            row.indices.allSatisfy { j in
                if j == 0 {
                    return Self.width(row[j], .footnote) <= first || whole(row[j], width: first, most: 3)
                }
                return isNumeric(j) || Self.width(row[j], .footnote) <= tightCell
                    || whole(row[j], width: tightCell, most: tightLines ?? .max)
            }
        }
    }

    /// The width of a wrapped text cell in the tight grid, and the most
    /// lines it takes. A name and value table (a report's settings) has room
    /// for wide values, as long as they need to be.
    private var tightCell: CGFloat { columns.count == 2 ? 160 : 90 }
    private var tightLines: Int? { columns.count == 2 ? nil : 4 }

    private var table: some View {
        ViewThatFits(in: .horizontal) {
            grid(small: false, wrap: false)
            grid(small: false, wrap: true)
            grid(small: true, wrap: true)
            if tightKeepsText { grid(small: true, wrap: true, tight: true) }
            ScrollView(.horizontal, showsIndicators: false) {
                grid(small: true, wrap: true).padding(.trailing, 20)
            }
            .overlay(alignment: .trailing) {
                LinearGradient(colors: [Color(.secondarySystemGroupedBackground).opacity(0), Color(.secondarySystemGroupedBackground)],
                               startPoint: .leading, endPoint: .trailing)
                    .frame(width: 28)
                    .allowsHitTesting(false)
            }
        }
    }

    /// The table in body or footnote type; with `wrap` off, row labels stay
    /// on one line and their column takes the card's spare width; `tight`
    /// stacks the headings' words and wraps every text cell.
    private func grid(small: Bool, wrap: Bool, tight: Bool = false) -> some View {
        let body: Font = small ? .footnote : .subheadline
        let labelWidth = min(labelWidth(small: small), tight ? 110 : .infinity)
        let label = LabelColumn(width: labelWidth, wrap: wrap)
        return Grid(alignment: .leading, horizontalSpacing: tight ? 8 : small ? 10 : 14, verticalSpacing: 0) {
            GridRow {
                ForEach(columns.indices, id: \.self) { j in
                    Text(columns[j])
                        .font(.caption)
                        .foregroundStyle(Color.secondary)
                        .multilineTextAlignment(isNumeric(j) ? .trailing : .leading)
                        .lineLimit(tight ? 3 : 2)
                        .fixedSize(horizontal: false, vertical: true)
                        .modifier(j == 0 ? label : LabelColumn(width: tight ? Self.stacked(columns[j]) : min(Self.width(columns[j], .caption1), 96), wrap: true,
                                                               alignment: isNumeric(j) ? .trailing : .leading))
                        .gridColumnAlignment(isNumeric(j) ? .trailing : .leading)
                }
            }
            .padding(.bottom, 4)
            ForEach(0..<min(shown, rows.count), id: \.self) { i in
                Divider().gridCellUnsizedAxes(.horizontal)
                GridRow {
                    ForEach(columns.indices, id: \.self) { j in
                        let cell = j < rows[i].count ? rows[i][j] : ""
                        if j == 0 {
                            Text(cell)
                                .font(body)
                                .lineLimit(3)
                                .fixedSize(horizontal: false, vertical: true)
                                .modifier(label)
                        } else if tight, !isNumeric(j), Self.width(cell, .footnote) > tightCell {
                            Text(cell)
                                .font(body)
                                .lineLimit(tightLines)
                                .fixedSize(horizontal: false, vertical: true)
                                .frame(width: tightCell, alignment: .leading)
                        } else {
                            Text(cell)
                                .font(isNumeric(j) ? body.monospacedDigit() : body)
                                .lineLimit(1)
                                .fixedSize()
                        }
                    }
                }
                .padding(.vertical, 6)
            }
        }
    }
}

/// A wrapping cell gets a fixed width (its text on one line, at most the
/// column's cap): with only a maximum, the grid sizes its row for one line
/// and the wrapped text runs over the rules. Unwrapped, the cell is at least
/// its text's width and takes any spare width.
private struct LabelColumn: ViewModifier {
    let width: CGFloat
    let wrap: Bool
    var alignment: Alignment = .leading

    func body(content: Content) -> some View {
        if wrap {
            content.frame(width: width, alignment: alignment)
        } else {
            content.fixedSize().frame(maxWidth: .infinity, alignment: alignment)
        }
    }
}

/// Effects ranked by −log₁₀ p as horizontal bars, each with its value
/// printed, so the bars are not the only cue.
struct ParetoSection: View {
    let effects: [Effect]
    let test: String?

    var body: some View {
        let finite = effects.compactMap(\.logworth)
        let top = max(finite.max() ?? 1, 1.3)
        VStack(alignment: .leading, spacing: 8) {
            ForEach(effects, id: \.self) { e in
                HStack(spacing: 8) {
                    Text(e.name).font(.subheadline).lineLimit(1).frame(width: 110, alignment: .leading)
                    GeometryReader { geo in
                        ZStack(alignment: .leading) {
                            RoundedRectangle(cornerRadius: 3).fill(Color(.tertiarySystemFill))
                            RoundedRectangle(cornerRadius: 3).fill(Palette.bar)
                                .frame(width: geo.size.width * CGFloat(min((e.logworth ?? 0) / top, 1)))
                            // The 0.05 level, as a thin rule.
                            Rectangle().fill(Color.primary.opacity(0.5)).frame(width: 1)
                                .offset(x: geo.size.width * CGFloat(-log10(0.05) / top))
                        }
                    }
                    .frame(height: 14)
                    Text(e.logworth.map { String(format: "%.2f", $0) } ?? "—")
                        .font(.subheadline.monospacedDigit())
                        .frame(width: 44, alignment: .trailing)
                }
                .accessibilityElement(children: .ignore)
                .accessibilityLabel("\(e.name): minus log p \(e.logworth.map { String(format: "%.2f", $0) } ?? "not tested")")
            }
            Text("Line: p = 0.05").font(.caption).foregroundStyle(Color.secondary)
        }
    }
}

/// A plot drawn by the engine, fetched when the card opens.
struct PlotSection: View {
    let table: String
    let report: Int
    let title: String
    @State private var image: UIImage?
    @State private var failure: String?
    @State private var full = false

    var body: some View {
        Group {
            if let image {
                Button { full = true } label: {
                    Image(uiImage: image).resizable().scaledToFit()
                }
                .buttonStyle(.plain)
                .accessibilityLabel("\(title) plot. Opens full screen.")
            } else if let failure {
                Text(failure).font(.footnote).foregroundStyle(Color.secondary)
            } else {
                ProgressView().frame(maxWidth: .infinity, minHeight: 160)
            }
        }
        .task {
            guard image == nil, failure == nil else { return }
            do {
                let picture: PlotPicture = try await Engine.call("plot", ["table": table, "report": report, "section": title, "width": Double(UIScreen.main.bounds.width - 40)])
                if let data = Data(base64Encoded: picture.png), let ui = UIImage(data: data) {
                    image = ui
                } else {
                    failure = "The picture could not be read."
                }
            } catch {
                failure = "This section could not be drawn."
            }
        }
        .fullScreenCover(isPresented: $full) {
            if let image { ZoomedPlot(image: image, title: title) }
        }
        .contextMenu { AddToFigureButton(table: table, report: report, section: title) }
    }
}

/// A plot full screen: pinch to zoom, drag to move, double-tap to reset.
struct ZoomedPlot: View {
    let image: UIImage
    let title: String
    /// Drawn for a dark screen; `light` then gives the picture to share.
    var dark = false
    var light: () async -> UIImage? = { nil }
    @State private var shared: UIImage?
    @Environment(\.dismiss) private var dismiss
    @State private var scale: CGFloat = 1
    @State private var settled: CGFloat = 1

    var body: some View {
        NavigationStack {
            ScrollView([.horizontal, .vertical]) {
                Image(uiImage: image)
                    .resizable()
                    .scaledToFit()
                    .frame(width: UIScreen.main.bounds.width * scale)
                    .gesture(MagnificationGesture()
                        .onChanged { scale = min(max(settled * $0, 1), 6) }
                        .onEnded { _ in settled = scale })
                    .onTapGesture(count: 2) { withAnimation { scale = 1; settled = 1 } }
            }
            .background(dark ? Palette.darkPicture : Color.white)
            .task { if dark { shared = await light() } }
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
                ToolbarItem(placement: .primaryAction) {
                    let file = Image(uiImage: shared ?? image)
                    ShareLink(item: file, preview: SharePreview(title, image: file)).disabled(dark && shared == nil)
                }
            }
        }
    }
}

// MARK: - Bootstrap

private struct BootstrapChoices: Decodable {
    let bootstrap: Bool
    let section: String?
    let columns: [String]?
    let rows: [String]?
    let replicates: Int?
    let level: Double?
    let seed: Int?
}

/// Bootstrap of a report table's cells (the desktop's right-click
/// Bootstrap): the report runs again on resamples of its rows, and the
/// chosen cells get bias, standard error and intervals in a new report.
private struct BootstrapSheet: View {
    @EnvironmentObject private var library: Library
    @ObservedObject var doc: OpenDocument
    let table: String
    let report: Int
    let section: Int
    let done: () -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var choices: BootstrapChoices?
    @State private var columns: Set<String> = []
    @State private var rows: Set<String> = []
    @State private var replicates = 1000
    @State private var level = 0.95
    @State private var seed = 1
    @State private var running = false
    @State private var failure: String?

    var body: some View {
        NavigationStack {
            Form {
                if let c = choices {
                    if c.bootstrap {
                        let allColumns = c.columns ?? [], allRows = c.rows ?? []
                        Section("Columns") {
                            ForEach(allColumns, id: \.self) { name in toggle(name, in: $columns) }
                        }
                        if allRows.count > 1 {
                            Section("Rows") {
                                ForEach(allRows, id: \.self) { name in toggle(name, in: $rows) }
                            }
                        }
                        Section {
                            Stepper(value: $replicates, in: 100...100_000, step: replicates >= 10_000 ? 5000 : replicates >= 2000 ? 1000 : 100) {
                                LabeledValue(label: "Replicates", value: "\(replicates)")
                            }
                            Picker("Confidence level", selection: $level) {
                                ForEach([0.8, 0.9, 0.95, 0.99], id: \.self) { Text("\(Int(($0 * 100).rounded()))%").tag($0) }
                            }
                            Stepper(value: $seed, in: 0...999_999) {
                                LabeledValue(label: "Seed", value: "\(seed)")
                            }
                        }
                        if let failure {
                            Section { Text(failure).foregroundStyle(.red) }
                        }
                    } else {
                        Text("This report cannot be bootstrapped.").foregroundStyle(Color.secondary)
                    }
                } else if let failure {
                    Text(failure).foregroundStyle(Color.secondary)
                } else {
                    ProgressView()
                }
            }
            .navigationTitle(choices?.section.map { "Bootstrap · \($0)" } ?? "Bootstrap")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    if running {
                        ProgressView()
                    } else {
                        Button("Run") { Task { await run() } }
                            .disabled(choices?.bootstrap != true || columns.isEmpty || rows.isEmpty)
                    }
                }
            }
            .task { await load() }
        }
    }

    private func toggle(_ name: String, in set: Binding<Set<String>>) -> some View {
        Toggle(name, isOn: Binding(get: { set.wrappedValue.contains(name) }, set: { on in
            if on { set.wrappedValue.insert(name) } else { set.wrappedValue.remove(name) }
        }))
    }

    private func load() async {
        do {
            let c: BootstrapChoices = try await Engine.call("bootstrap_choices", ["table": table, "report": report, "section": section])
            choices = c
            columns = Set(c.columns?.prefix(1) ?? [])
            rows = Set(c.rows ?? [])
            replicates = c.replicates ?? replicates
            level = c.level ?? level
            seed = c.seed ?? seed
        } catch {
            failure = error.localizedDescription
        }
    }

    private func run() async {
        guard let c = choices else { return }
        running = true
        failure = nil
        defer { running = false }
        var args: [String: Any] = [
            "table": table, "report": report, "section": section,
            "columns": (c.columns ?? []).filter(columns.contains),
            "replicates": replicates, "level": level, "seed": seed,
        ]
        if rows.count < (c.rows ?? []).count { args["rows"] = (c.rows ?? []).filter(rows.contains) }
        do {
            let _: FormRun = try await Engine.call("run_bootstrap", args)
            await doc.refresh(table)
            done()
        } catch {
            failure = error.localizedDescription
        }
    }
}
