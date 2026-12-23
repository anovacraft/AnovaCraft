// The graph builder (Visualize ▸ Graph canvas on the desktop): drag columns
// from the tray onto the shelves (or tap a column to choose its shelf),
// pick a chart and layers, set each layer's settings, scales, titles, the
// key and a row filter. The engine (crates/app-agent/src/phone/graph.rs)
// holds the rules and draws the picture with the desktop's figure code.

import SwiftUI
import UniformTypeIdentifiers
import Combine

// MARK: - What the engine answers

struct GraphChoice: Decodable, Hashable {
    let value: String
    let label: String
}

struct GraphField: Decodable, Hashable, Identifiable {
    let key: String
    let label: String
    /// switch, choice, number, whole, optional, several or texts.
    let kind: String
    let value: JSONValue
    let choices: [GraphChoice]?
    let min: Double?
    let max: Double?
    let step: Double?
    var id: String { key }
}

struct GraphShelf: Decodable, Hashable, Identifiable {
    let role: String
    let label: String
    let multi: Bool
    let more: Bool
    let columns: [String]
    var id: String { role }
}

struct GraphLayer: Decodable, Hashable, Identifiable {
    let key: String
    let label: String
    let group: String
    let on: Bool
    var id: String { key }
}

struct GraphLayerSettings: Decodable, Hashable, Identifiable {
    let layer: String
    let label: String
    let fields: [GraphField]
    var id: String { layer }
}

struct GraphScales: Decodable, Hashable {
    let x: Bool
    let y: Bool
    let choices: [GraphChoice]
    let x_value: String
    let y_value: String
}

struct GraphLegend: Decodable, Hashable {
    let value: String
    let choices: [GraphChoice]
}

struct GraphTitles: Decodable, Hashable {
    let title: String?
    let x_title: String?
    let y_title: String?
    let y2_title: String?
}

struct GraphCondition: Decodable, Hashable {
    let column: String
    let kind: String
    let levels: [String]?
    let all: [String]?
    let min: Double?
    let max: Double?
    let lo: Double?
    let hi: Double?
    /// Where stepping stands: [position, count], or nil.
    let step: [Int]?
}

struct GraphFilter: Decodable, Hashable {
    let conditions: [GraphCondition]
    let show_only: Bool
    let include_only: Bool
    let select: Bool
    let matching: Int?
    let rows: Int
}

struct GraphBuilderState: Decodable {
    let spec: JSONValue
    let title: String
    let empty: Bool
    let columns: [ColumnInfo]
    let shelves: [GraphShelf]
    let layers: [GraphLayer]
    let settings: [GraphLayerSettings]
    let forms: [GraphChoice]
    let form: String
    let form_fields: [GraphField]
    let scales: GraphScales
    let legend: GraphLegend
    let titles: GraphTitles
    let filter: GraphFilter
    let reference: GraphReference?
    let statistics: [GraphStat]?
    let patterns: [GraphChoice]?
    let colors: [GraphChoice]?
    let annotations: [GraphAnnotation]?
    let key: [GraphKeyEntry]?
    let switchers: [GraphSwitcher]?
    let axes: GraphAxes?

    var extras: GraphExtrasState {
        GraphExtrasState(reference: reference, statistics: statistics, patterns: patterns, colors: colors,
                         annotations: annotations, key: key, switchers: switchers, axes: axes)
    }
}

struct GraphPicture: Decodable {
    let png: String?
    let empty: Bool?
    /// The size drawn, in points (larger than asked for several panels).
    let width: Double?
    let height: Double?
}

struct SavedGraph: Decodable { let report: Int }

/// A column dragged from the tray (`from` empty) or from a shelf.
struct ColumnDrag: Codable, Transferable {
    let column: String
    let from: String

    static var transferRepresentation: some TransferRepresentation {
        CodableRepresentation(contentType: .json)
    }
}

// MARK: - The screen

struct GraphBuilderScreen: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var doc: OpenDocument
    let table: String
    /// The graph report being edited (nil for a new graph).
    @State var report: Int?
    /// Run after Save instead of the saved notice (a dashboard tile's
    /// graph keeps the change, then the screen closes).
    var afterSave: (() async -> Void)? = nil
    @State private var state: GraphBuilderState?
    @State private var picture: UIImage?
    @Environment(\.colorScheme) private var scheme
    /// The picture shown was drawn for a dark screen.
    @State private var dark = false
    @State private var drawing = false
    @State private var error: String?
    @State private var showMore = false
    @State private var pending: PendingExport?
    @State private var saved = false
    @State private var added = false
    @State private var width: CGFloat = 360
    @State private var zoomed = false
    @State private var graphOpen = true
    @State private var tool: PictureTool = .look
    /// The width asked of the engine for the picture shown, and the size it drew.
    @State private var asked: Double = 360
    @State private var drawn: CGSize?
    @State private var notePlace: [Double]?
    @State private var noteText = ""
    @State private var playing: Int?
    @State private var player: Task<Void, Never>?
    @State private var openingFile = false
    /// The last edit sent: the next starts from what it leaves.
    @State private var last: Task<Void, Never>?
    @State private var waiting = 0
    @State private var drawings = 0
    @ObservedObject private var figure = FigurePage.shared

    private var rows: TableRows { RowStore.shared.rows(table) }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                // Laid out as the finished report: its title, then the graph.
                Text(state?.title ?? "Graph")
                    .font(.title2.weight(.bold))
                    .padding(.horizontal, 4)
                SectionCard(title: "Graph", isOpen: graphOpen, toggle: { graphOpen.toggle() }, menu: { graphMenu }) {
                    if tool != .look {
                        HStack {
                            Text(tool.title).font(.subheadline.weight(.semibold))
                            Spacer()
                            Button("Done") { tool = .look }.font(.subheadline.weight(.semibold))
                        }
                    }
                    pictureCard
                }
                if let state {
                    ColumnTray(columns: state.columns, shelves: state.shelves) { column, role in
                        Task { await edit(["op": "assign", "role": role, "column": column]) }
                    }
                    shelves(state)
                    chartCard(state)
                    if !state.layers.isEmpty { layersCard(state) }
                    axesCard(state)
                    if let reference = state.reference {
                        ReferenceCard(reference: reference, extras: { self.state?.extras }) { r in
                            perform(["op": "reference", "lines": r.lines.engineObject, "bands": r.bands.engineObject])
                        }
                    }
                    if let notes = state.annotations, !notes.isEmpty {
                        AnnotationsCard(annotations: notes, perform: perform)
                    }
                    if let switchers = state.switchers, !switchers.isEmpty {
                        SwitchersCard(switchers: switchers, perform: perform)
                    }
                    filterCard(state)
                }
            }
            .padding(16)
        }
        .background(Color(.systemGroupedBackground))
        .navigationTitle(doc.table(table)?.name ?? "Graph")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Menu {
                    graphMenu
                } label: {
                    Icon(name: "ellipsis", size: 22)
                }
                .accessibilityLabel("Graph")
                .disabled(state == nil)
            }
        }
        .exporting($pending)
        .alert(error ?? "", isPresented: Binding(get: { error != nil }, set: { if !$0 { error = nil } })) {
            Button("OK", role: .cancel) {}
        }
        .alert("Saved to the table's reports.", isPresented: $saved) { Button("OK", role: .cancel) {} }
        .alert("Added to the figure page.", isPresented: $added) { Button("OK", role: .cancel) {} }
        .alert("Text", isPresented: Binding(get: { notePlace != nil }, set: { if !$0 { notePlace = nil } })) {
            TextField("Text", text: $noteText)
            Button("Add") {
                if let at = notePlace { perform(["op": "annotate", "shape": "text", "at": at, "text": noteText, "width": asked]) }
                notePlace = nil
            }
            Button("Cancel", role: .cancel) { notePlace = nil }
        }
        .fileImporter(isPresented: $openingFile, allowedContentTypes: [.json]) { result in
            if case let .success(url) = result { Task { await openFile(url) } }
        }
        .onChange(of: scheme, perform: schemeChanged)
        .onReceive(rows.$selected.dropFirst().removeDuplicates()) { _ in Task { await redraw() } }
        .onDisappear {
            player?.cancel()
            playing = nil
        }
        .task { await load() }
    }

    @ViewBuilder
    private var graphMenu: some View {
        Button(report == nil ? "Save graph" : "Save changes") { Task { await save() } }
        Menu("Export picture") {
            ForEach(["png", "svg", "pdf", "eps"], id: \.self) { ext in
                Button(ext.uppercased()) { Task { await export(ext) } }
            }
        }
        Button("Add to figure page") { addToFigure() }
        Divider()
        Menu("Select rows") {
            Button { tool = .select("tap") } label: { RowLabel("Tap", icon: "mouse-pointer-click", size: 16) }
            Button { tool = .select("box") } label: { RowLabel("Box", icon: "square-dashed", size: 16) }
            Button { tool = .select("lasso") } label: { RowLabel("Lasso", icon: "lasso-select", size: 16) }
        }
        Menu("Add a note") {
            Button { tool = .note("text") } label: { RowLabel("Text", icon: "type", size: 16) }
            Button { tool = .note("arrow") } label: { RowLabel("Arrow", icon: "move-up-right", size: 16) }
            Button { tool = .note("line") } label: { RowLabel("Line", icon: "minus", size: 16) }
            Button { tool = .note("rectangle") } label: { RowLabel("Rectangle", icon: "square", size: 16) }
        }
        Divider()
        Button { Task { await saveFile() } } label: { RowLabel("Save graph file…", icon: "file-down", size: 16) }
        Button { openingFile = true } label: { RowLabel("Open graph file…", icon: "file-up", size: 16) }
        Divider()
        Button("Start again", role: .destructive) { Task { await edit(["op": "clear"]) } }
    }

    // MARK: Picture

    private var pictureCard: some View {
        ZStack {
            if let picture {
                Button { zoomed = true } label: {
                    Image(uiImage: picture).resizable().scaledToFit()
                }
                .buttonStyle(.plain)
                .disabled(tool != .look)
                .overlay {
                    if tool != .look {
                        GeometryReader { g in
                            PictureTouches(tool: tool) { p in
                                touched([p], in: g.size)
                            } stroke: { points in
                                touched(points, in: g.size)
                            }
                        }
                    }
                }
                .accessibilityLabel("\(state?.title ?? "Graph"). Opens full screen.")
                // Dropped on the picture: its left part is the vertical
                // axis, the rest the horizontal one (as the desktop's canvas).
                .dropDestination(for: ColumnDrag.self) { items, at in
                    drop(items, on: at.x < width * 0.4 ? "y" : "x")
                }
            } else if let state, state.empty {
                BlankCanvas(columns: state.columns, drop: { drop($0, on: $1) }) { edits($0) }
            }
            if drawing { ProgressView() }
        }
        .frame(maxWidth: .infinity)
        // A graph of several panels comes back in the desktop page's shape.
        .aspectRatio(picture.map { $0.size.width / max($0.size.height, 1) } ?? 4 / 3, contentMode: .fit)
        .fullScreenCover(isPresented: $zoomed) {
            if let picture {
                ZoomedPlot(image: picture, title: state?.title ?? "Graph", dark: dark) { try? await draw(dark: false).image }
            }
        }
        .background(GeometryReader { g in Color.clear.onAppear { width = g.size.width } })
    }

    // MARK: Shelves

    @ViewBuilder
    private func shelves(_ state: GraphBuilderState) -> some View {
        let main = state.shelves.filter { !$0.more }
        let more = state.shelves.filter(\.more)
        let used = more.contains { !$0.columns.isEmpty }
        VStack(alignment: .leading, spacing: 8) {
            LazyVGrid(columns: [GridItem(.flexible(), spacing: 8), GridItem(.flexible(), spacing: 8)], spacing: 8) {
                ForEach(main) { shelf in ShelfView(shelf: shelf, perform: perform) }
            }
            DisclosureGroup(isExpanded: Binding(get: { showMore || used }, set: { showMore = $0 })) {
                LazyVGrid(columns: [GridItem(.flexible(), spacing: 8), GridItem(.flexible(), spacing: 8)], spacing: 8) {
                    ForEach(more) { shelf in ShelfView(shelf: shelf, perform: perform) }
                }
                .padding(.top, 6)
            } label: {
                Text("More encodings (\(more.count))").font(.subheadline.weight(.semibold))
                    .foregroundStyle(Color.primary)
            }
        }
    }

    private func perform(_ edit: [String: Any]) {
        Task { await self.edit(edit) }
    }

    /// Several edits, one after the other.
    private func edits(_ list: [[String: Any]]) {
        Task { for e in list { await edit(e) } }
    }

    /// Columns dropped on the canvas for `role`.
    private func drop(_ items: [ColumnDrag], on role: String) -> Bool {
        edits(items.map { item -> [String: Any] in
            if item.from.isEmpty || item.from == role {
                return ["op": "assign", "role": role, "column": item.column]
            }
            return ["op": "move", "from": item.from, "to": role, "column": item.column]
        })
        return !items.isEmpty
    }

    // MARK: Chart and layers

    private func chartCard(_ state: GraphBuilderState) -> some View {
        Card(title: "Chart") {
            Picker("Chart", selection: Binding(get: { state.form }, set: { v in perform(["op": "form", "form": v]) })) {
                ForEach(state.forms, id: \.value) { Text($0.label).tag($0.value) }
            }
            ForEach(state.form_fields) { field in
                GraphFieldRow(field: field) { value in
                    perform(["op": "set", "form": state.form, "key": field.key, "value": value])
                }
            }
        }
    }

    private func layersCard(_ state: GraphBuilderState) -> some View {
        let groups = state.layers.reduce(into: [String]()) { if !$0.contains($1.group) { $0.append($1.group) } }
        return Card(title: "Layers") {
            ForEach(groups, id: \.self) { group in
                Text(group).font(.caption.weight(.semibold)).foregroundStyle(Color.secondary).padding(.top, 4)
                ForEach(state.layers.filter { $0.group == group }) { layer in
                    // The cog sits left of the switch (its room kept when
                    // there is none), so the switches line up.
                    HStack(spacing: 8) {
                        Text(layer.label)
                        Spacer(minLength: 8)
                        if layer.on, let settings = state.settings.first(where: { $0.layer == layer.key }) {
                            NavigationLink {
                                LayerSettingsScreen(settings: settings, layer: layer.key) { edit in perform(edit) } latest: {
                                    self.state?.settings.first { $0.layer == layer.key }
                                }
                            } label: {
                                Icon(name: "settings", size: 18).frame(width: 32, height: 32).contentShape(Rectangle())
                            }
                            .accessibilityLabel("Settings for \(layer.label.lowercased())")
                        } else {
                            Color.clear.frame(width: 32, height: 32)
                        }
                        Toggle(layer.label, isOn: Binding(get: { layer.on }, set: { on in
                            perform(["op": "layer", "layer": layer.key, "on": on])
                        }))
                        .labelsHidden()
                    }
                }
            }
        }
    }

    // MARK: Axes, key and titles

    private func axesCard(_ state: GraphBuilderState) -> some View {
        Card(title: "Axes and key") {
            if state.scales.x {
                HStack {
                    Text("X axis scale")
                    Spacer()
                    Picker("X axis scale", selection: Binding(get: { state.scales.x_value }, set: { v in perform(["op": "scale", "axis": "x", "value": v]) })) {
                        ForEach(state.scales.choices, id: \.value) { Text($0.label).tag($0.value) }
                    }
                    .labelsHidden()
                }
            }
            if state.scales.y {
                HStack {
                    Text("Y axis scale")
                    Spacer()
                    Picker("Y axis scale", selection: Binding(get: { state.scales.y_value }, set: { v in perform(["op": "scale", "axis": "y", "value": v]) })) {
                        ForEach(state.scales.choices, id: \.value) { Text($0.label).tag($0.value) }
                    }
                    .labelsHidden()
                }
            }
            HStack {
                Text("Key")
                Spacer()
                Picker("Key", selection: Binding(get: { state.legend.value }, set: { v in perform(["op": "legend", "value": v]) })) {
                    ForEach(state.legend.choices, id: \.value) { Text($0.label).tag($0.value) }
                }
                .labelsHidden()
            }
            TitleField(label: "Title", text: state.titles.title) { perform(["op": "title", "which": "title", "value": $0]) }
            TitleField(label: "X axis title", text: state.titles.x_title) { perform(["op": "title", "which": "x_title", "value": $0]) }
            TitleField(label: "Y axis title", text: state.titles.y_title) { perform(["op": "title", "which": "y_title", "value": $0]) }
            if state.shelves.contains(where: { $0.role == "y2" && !$0.columns.isEmpty }) {
                TitleField(label: "Right axis title", text: state.titles.y2_title) { perform(["op": "title", "which": "y2_title", "value": $0]) }
            }
            if state.axes != nil {
                ForEach(["x", "y"], id: \.self) { axis in
                    NavigationLink {
                        AxisSettingsScreen(axis: axis, latest: { axis == "x" ? self.state?.axes?.x : self.state?.axes?.y }, perform: perform)
                    } label: {
                        RowLabel(axis == "x" ? "X axis settings" : "Y axis settings", icon: "settings", size: 16)
                    }
                }
            }
            if let key = state.key, !key.isEmpty {
                NavigationLink {
                    KeyEditorScreen(latest: { self.state?.key ?? [] }, perform: perform)
                } label: {
                    RowLabel("Edit key", icon: "list", size: 16)
                }
            }
        }
    }

    // MARK: Row filter

    private func filterCard(_ state: GraphBuilderState) -> some View {
        let f = state.filter
        let summary = f.matching.map { "\($0) of \(f.rows) rows" } ?? "All data rows"
        return Card(title: "Row filter", detail: summary) {
            ForEach(Array(f.conditions.enumerated()), id: \.offset) { i, c in
                ConditionEditor(condition: c) { change in
                    var e = change
                    e["op"] = "filter_set"
                    e["index"] = i
                    perform(e)
                } remove: {
                    if playing == i { play(i) } else if let p = playing, p > i { playing = p - 1 }
                    perform(["op": "filter_remove", "index": i])
                }
                FilterStepper(position: c.step, playing: playing == i) { k in
                    perform(["op": "filter_step", "index": i, "steps": k])
                } play: {
                    play(i)
                }
            }
            Menu {
                ForEach(state.columns.filter { col in !f.conditions.contains { $0.column == col.name } }, id: \.name) { c in
                    Button(c.name) { perform(["op": "filter_add", "column": c.name]) }
                }
            } label: {
                RowLabel("Add a condition", icon: "plus", size: 16)
            }
            if !f.conditions.isEmpty {
                Toggle("Show only matching rows", isOn: Binding(get: { f.show_only }, set: { perform(["op": "filter_option", "key": "show_only", "value": $0]) }))
                Toggle("Analyse only matching rows", isOn: Binding(get: { f.include_only }, set: { perform(["op": "filter_option", "key": "include_only", "value": $0]) }))
                Toggle("Select matching rows", isOn: Binding(get: { f.select }, set: { perform(["op": "filter_option", "key": "select", "value": $0]) }))
            }
        }
    }

    // MARK: Engine calls

    private func load() async {
        guard state == nil else { return }
        do {
            if let report {
                state = try await Engine.call("graph_open", ["table": table, "report": report])
            } else {
                state = try await Engine.call("graph_new", ["table": table])
            }
            await redraw()
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func edit(_ edit: [String: Any]) async {
        await change {
            guard let spec = state?.spec else { return }
            state = try await Engine.call("graph_edit", ["table": table, "spec": spec.any, "edit": edit])
        }
    }

    /// Run `step` once the changes before it are in, and draw the graph
    /// after the last one waiting.
    private func change(_ step: @escaping @MainActor () async throws -> Void) async {
        let before = last
        waiting += 1
        let task = Task {
            await before?.value
            do { try await step() } catch { self.error = error.localizedDescription }
            waiting -= 1
            if waiting == 0 { await redraw() }
        }
        last = task
        await task.value
    }

    /// The graph's picture for a light or a dark screen, the width asked of
    /// the engine and the size it drew.
    private func draw(dark: Bool) async throws -> (image: UIImage?, asked: Double, size: CGSize?) {
        guard let state else { return (nil, asked, nil) }
        let ask = max(300, Double(width))
        let p: GraphPicture = try await Engine.call("graph_picture", ["table": table, "spec": state.spec.any, "width": ask, "dark": dark])
        return (p.png.flatMap { Data(base64Encoded: $0) }.flatMap(UIImage.init(data:)), ask,
                p.width.flatMap { w in p.height.map { CGSize(width: w, height: $0) } })
    }

    /// Kept out of `body`, whose chain of modifiers is as long as the
    /// compiler can check.
    private func schemeChanged(_ new: ColorScheme) {
        Task { await redraw(night: new == .dark) }
    }

    /// Draw the picture again, for the appearance `night` names when it is
    /// just changing (the view still holds the old one then).
    private func redraw(night: Bool? = nil) async {
        guard let state else { return }
        // A picture that arrives after a newer one was asked for is dropped.
        drawings += 1
        let number = drawings
        if state.empty { picture = nil; drawing = false; return }
        drawing = true
        defer { if number == drawings { drawing = false } }
        do {
            let night = night ?? (scheme == .dark)
            let new = try await draw(dark: night)
            guard number == drawings else { return }
            picture = new.image
            dark = night
            asked = new.asked
            drawn = new.size
        } catch {
            guard number == drawings else { return }
            picture = nil
            self.error = error.localizedDescription
        }
    }

    private func save() async {
        guard let spec = state?.spec else { return }
        do {
            var args: [String: Any] = ["table": table, "spec": spec.any]
            // One removed meanwhile is saved as a new graph.
            if let report, afterSave != nil || doc.table(table)?.reports.contains(where: { $0.index == report }) == true {
                args["report"] = report
            }
            let result: SavedGraph = try await Engine.call("graph_save", args)
            report = result.report
            if let afterSave {
                await afterSave()
                dismiss()
                return
            }
            await doc.refresh(table)
            await doc.reloadProject()
            saved = true
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func export(_ ext: String) async {
        guard let state else { return }
        let base = state.title
        let out = temporaryFile("\(base).\(ext)")
        do {
            let _: WrittenPath = try await Engine.call("graph_export", ["table": table, "spec": state.spec.any, "path": out.path])
            pending = PendingExport(url: out)
        } catch {
            self.error = error.localizedDescription
        }
    }

    // MARK: Touches, playing and graph files

    /// A touch on the picture (one point for a tap, the path of a drag),
    /// in a view of `size`, handed to the engine in the drawn picture's points.
    private func touched(_ points: [CGPoint], in size: CGSize) {
        guard let state, size.width > 0 else { return }
        let scale = (drawn.map { Double($0.width) } ?? asked) / Double(size.width)
        let at = points.map { [Double($0.x) * scale, Double($0.y) * scale] }
        guard let first = at.first, let last = at.last else { return }
        switch tool {
        case .look:
            break
        case .select(let mode):
            Task {
                do {
                    let hits: GraphHits = try await Engine.call("graph_hit", ["table": table, "spec": state.spec.any, "points": at,
                                                                             "mode": at.count == 1 ? "tap" : mode, "width": asked])
                    if hits.rows.isEmpty { await rows.clear() } else { await rows.select(hits.rows) }
                } catch {
                    self.error = error.localizedDescription
                }
            }
        case .note("text"):
            noteText = ""
            notePlace = first
        case .note(let shape):
            guard at.count > 1 else { return }
            perform(["op": "annotate", "shape": shape, "at": first, "to": last, "width": asked])
        }
    }

    /// Start or stop stepping filter condition `i` on its own.
    private func play(_ i: Int) {
        player?.cancel()
        if playing == i {
            playing = nil
            return
        }
        playing = i
        player = Task {
            while !Task.isCancelled {
                try? await Task.sleep(nanoseconds: 1_500_000_000)
                // Its number falls when a condition above it is removed.
                guard !Task.isCancelled, let now = playing else { break }
                await edit(["op": "filter_step", "index": now, "steps": 1])
            }
        }
    }

    private func saveFile() async {
        guard let state else { return }
        let base = state.title
        let out = temporaryFile("\(base).graph.json")
        do {
            let _: WrittenPath = try await Engine.call("graph_pipeline_save", ["spec": state.spec.any, "path": out.path])
            pending = PendingExport(url: out)
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func openFile(_ url: URL) async {
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        await change { state = try await Engine.call("graph_pipeline_open", ["table": table, "path": url.path]) }
    }

    private func addToFigure() {
        guard let state else { return }
        figure.add(FigurePanel(table: table, title: state.title, source: .graph(state.spec)))
        added = true
    }
}

// MARK: - Pieces

/// A new graph's empty plot: drop a column on the left strip for the
/// vertical axis, on the bottom strip or the plot for the horizontal one,
/// or choose the columns from lists.
struct BlankCanvas: View {
    let columns: [ColumnInfo]
    let drop: ([ColumnDrag], String) -> Bool
    let assign: ([[String: Any]]) -> Void
    @State private var target: String?
    @State private var choosing = false
    private let strip: CGFloat = 34

    var body: some View {
        VStack(spacing: 4) {
            HStack(spacing: 4) {
                zone("y", label: "Y axis") {
                    Text("Y axis").font(.caption.weight(.semibold)).fixedSize().rotationEffect(.degrees(-90))
                }
                .frame(width: strip)
                plotArea
            }
            HStack(spacing: 4) {
                Color.clear.frame(width: strip, height: strip)
                zone("x-strip", label: "X axis") {
                    Text("X axis").font(.caption.weight(.semibold))
                }
                .frame(height: strip)
            }
        }
        .sheet(isPresented: $choosing) {
            ChooseVariablesSheet(columns: columns) { assign($0) }
                .presentationDetents([.medium])
        }
    }

    private var plotArea: some View {
        ZStack {
            RoundedRectangle(cornerRadius: 8).fill(Palette.accent.opacity(target == "x" ? 0.12 : 0.04))
            VStack(spacing: 0) {
                ForEach(0..<4) { _ in
                    Spacer()
                    Rectangle().fill(Color(.separator).opacity(0.5)).frame(height: 0.5)
                }
                Spacer()
            }
            .padding(.horizontal, 8)
            VStack(spacing: 10) {
                Text("Drag and drop variables to start plotting")
                    .font(.subheadline.weight(.semibold))
                    .multilineTextAlignment(.center)
                Button("Choose variables…") { choosing = true }
                    .buttonStyle(.bordered)
                    .tint(Color.primary)
                    .font(.subheadline)
            }
            .padding(12)
        }
        .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(target == "x" ? Palette.accent : Color(.separator),
                                                                 lineWidth: target == "x" ? 2 : 0.5))
        .dropDestination(for: ColumnDrag.self) { items, _ in drop(items, "x") } isTargeted: { target = $0 ? "x" : nil }
        .accessibilityElement(children: .contain)
        .accessibilityLabel("Empty plot")
    }

    /// A drop strip for an axis (`x-strip` drops on the horizontal axis).
    private func zone<Content: View>(_ key: String, label: String, @ViewBuilder content: () -> Content) -> some View {
        let on = target == key
        return content()
            .foregroundStyle(on ? Palette.accent : .secondary)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Palette.accent.opacity(on ? 0.16 : 0.06), in: RoundedRectangle(cornerRadius: 8))
            .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(on ? Palette.accent : Color(.separator),
                                                                     style: StrokeStyle(lineWidth: on ? 2 : 1, dash: [4, 3])))
            .dropDestination(for: ColumnDrag.self) { items, _ in
                drop(items, key == "y" ? "y" : "x")
            } isTargeted: { target = $0 ? key : (target == key ? nil : target) }
            .accessibilityLabel("Drop for \(label)")
    }
}

/// The columns for a new graph's axes and colour, from lists.
struct ChooseVariablesSheet: View {
    @Environment(\.dismiss) private var dismiss
    let columns: [ColumnInfo]
    let draw: ([[String: Any]]) -> Void
    @State private var x = ""
    @State private var y = ""
    @State private var color = ""

    var body: some View {
        NavigationStack {
            Form {
                picker("X axis", $x)
                picker("Y axis", $y)
                picker("Color", $color)
            }
            .navigationTitle("Choose variables")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Draw") {
                        let roles = [("x", x), ("y", y), ("color", color)].filter { !$0.1.isEmpty }
                        draw(roles.map { ["op": "assign", "role": $0.0, "column": $0.1] as [String: Any] })
                        dismiss()
                    }
                    .disabled(x.isEmpty && y.isEmpty)
                }
            }
        }
    }

    private func picker(_ label: String, _ value: Binding<String>) -> some View {
        Picker(label, selection: value) {
            Text("None").tag("")
            ForEach(columns, id: \.name) { Text($0.name).tag($0.name) }
        }
    }
}

/// A titled card of controls.
struct Card<Content: View>: View {
    let title: String
    var detail: String?
    @ViewBuilder let content: () -> Content

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(alignment: .firstTextBaseline) {
                Text(title).font(.headline)
                Spacer()
                if let detail { Text(detail).font(.subheadline).foregroundStyle(Color.secondary) }
            }
            content()
        }
        .padding(14)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color(.secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
    }
}

/// The table's columns as chips to drag onto a shelf; tapping one asks
/// which shelf.
struct ColumnTray: View {
    let columns: [ColumnInfo]
    let shelves: [GraphShelf]
    let assign: (String, String) -> Void

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                ForEach(columns, id: \.name) { c in
                    Menu {
                        ForEach(shelves) { s in
                            Button(s.label) { assign(c.name, s.role) }
                        }
                    } label: {
                        ColumnChip(name: c.name, level: c.level)
                    } primaryAction: {}
                    .draggable(ColumnDrag(column: c.name, from: "")) {
                        ColumnChip(name: c.name, level: c.level)
                    }
                    .accessibilityHint("Drag onto a shelf, or open the menu to choose one")
                }
            }
            .padding(.vertical, 2)
        }
    }
}

struct ColumnChip: View {
    let name: String
    let level: String?

    var body: some View {
        HStack(spacing: 5) {
            if let level { LevelIcon(level: level) }
            Text(name).font(.subheadline).lineLimit(1)
        }
        .padding(.horizontal, 10)
        .padding(.vertical, 7)
        .background(Palette.accent.opacity(0.12), in: Capsule())
        .foregroundStyle(Color.primary)
    }
}

/// One shelf: its columns (each draggable to another shelf, × removes),
/// and a drop target.
struct ShelfView: View {
    let shelf: GraphShelf
    let perform: ([String: Any]) -> Void
    @State private var targeted = false

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(shelf.label).font(.caption.weight(.semibold)).foregroundStyle(Color.secondary)
            if shelf.columns.isEmpty {
                Text("Drop a column").font(.footnote).foregroundStyle(.tertiary)
                    .frame(maxWidth: .infinity, minHeight: 30, alignment: .leading)
            }
            ForEach(Array(shelf.columns.enumerated()), id: \.element) { slot, c in
                HStack(spacing: 4) {
                    Text(c).font(.subheadline).lineLimit(1)
                    Spacer(minLength: 2)
                    Button {
                        perform(["op": "unassign", "role": shelf.role, "column": c])
                    } label: {
                        Icon(name: "x", size: 14).foregroundStyle(Color.secondary).frame(width: 28, height: 28)
                    }
                    .accessibilityLabel("Remove \(c) from \(shelf.label)")
                }
                .padding(.leading, 10)
                .background(Palette.accent.opacity(0.18), in: Capsule())
                .draggable(ColumnDrag(column: c, from: shelf.role)) { ColumnChip(name: c, level: nil) }
                .contextMenu {
                    Button("Add a column picker") { perform(["op": "switcher_add", "role": shelf.role, "slot": slot]) }
                }
            }
        }
        .padding(10)
        .frame(maxWidth: .infinity, minHeight: 74, alignment: .topLeading)
        .background(Color(.secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 10))
        .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(targeted ? Palette.accent : Color(.separator), style: StrokeStyle(lineWidth: targeted ? 2 : 1, dash: shelf.columns.isEmpty ? [4, 3] : [])))
        .dropDestination(for: ColumnDrag.self) { items, _ in
            for item in items {
                if item.from.isEmpty {
                    perform(["op": "assign", "role": shelf.role, "column": item.column])
                } else if item.from != shelf.role {
                    perform(["op": "move", "from": item.from, "to": shelf.role, "column": item.column])
                }
            }
            return !items.isEmpty
        } isTargeted: { targeted = $0 }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(shelf.label)
    }
}

/// A title typed by the person, sent when they finish typing.
struct TitleField: View {
    let label: String
    let text: String?
    let commit: (String) -> Void
    @State private var value = ""

    var body: some View {
        TextField(label, text: $value)
            .onSubmit { commit(value) }
            .onAppear { value = text ?? "" }
            .onChange(of: text) { value = $0 ?? "" }
            .submitLabel(.done)
    }
}

/// One layer's settings, pushed from its gear button.
struct LayerSettingsScreen: View {
    let settings: GraphLayerSettings
    let layer: String
    let perform: ([String: Any]) -> Void
    let latest: () -> GraphLayerSettings?

    var body: some View {
        let current = latest() ?? settings
        Form {
            ForEach(current.fields) { field in
                GraphFieldRow(field: field) { value in
                    perform(["op": "set", "layer": layer, "key": field.key, "value": value])
                }
            }
            Section("Drawing order") {
                Button("Bring forward") { perform(["op": "order", "layer": layer, "forward": true]) }.tint(Color.primary)
                Button("Send backward") { perform(["op": "order", "layer": layer, "forward": false]) }.tint(Color.primary)
            }
        }
        .navigationTitle(current.label)
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// One setting of a layer or chart, drawn from its kind.
struct GraphFieldRow: View {
    let field: GraphField
    let set: (Any) -> Void

    private var number: Double? { if case .number(let x) = field.value { return x } else { return nil } }
    private var listed: [String] { field.value.strings }

    var body: some View {
        switch field.kind {
        case "switch":
            Toggle(field.label, isOn: Binding(get: { field.value == .bool(true) }, set: { set($0) }))
        case "choice":
            Picker(field.label, selection: Binding(get: { field.value.string ?? "" }, set: { set($0) })) {
                ForEach(field.choices ?? [], id: \.value) { Text($0.label).tag($0.value) }
            }
        case "whole":
            Stepper(value: Binding(get: { number ?? field.min ?? 0 }, set: { set(Int($0)) }),
                    in: (field.min ?? 0)...(field.max ?? 1000)) {
                LabeledContent(field.label, value: String(Int(number ?? field.min ?? 0)))
            }
        case "number":
            NumberField(label: field.label, value: number, min: field.min, max: field.max, step: field.step) { set($0) }
        case "optional":
            Toggle(field.label, isOn: Binding(get: { number != nil }, set: { on in set(on ? (field.min ?? 0) < 1 ? 2 : field.min! : NSNull()) }))
            if number != nil {
                NumberField(label: "Value", value: number, min: field.min, max: field.max, step: 0) { set($0) }
            }
        case "several":
            VStack(alignment: .leading, spacing: 6) {
                Text(field.label).font(.subheadline)
                ForEach(field.choices ?? [], id: \.value) { c in
                    Toggle(c.label, isOn: Binding(get: { listed.contains(c.value) || listed.contains { Double($0) == Double(c.value) && Double(c.value) != nil } }, set: { on in
                        var now = listed.filter { $0 != c.value && !(Double($0) != nil && Double($0) == Double(c.value)) }
                        if on { now.append(c.value) }
                        set(now)
                    }))
                    .font(.subheadline)
                }
            }
        case "texts":
            TextsEditor(label: field.label, values: listed) { set($0) }
        default:
            EmptyView()
        }
    }
}

/// A number typed or stepped, within a range.
struct NumberField: View {
    let label: String
    let value: Double?
    let min: Double?
    let max: Double?
    let step: Double?
    let commit: (Double) -> Void
    @State private var text = ""

    var body: some View {
        HStack {
            Text(label)
            Spacer()
            TextField("", text: $text)
                .keyboardType(.numbersAndPunctuation)
                .multilineTextAlignment(.trailing)
                .frame(maxWidth: 110)
                .onSubmit(send)
                .submitLabel(.done)
            if let step, step > 0 {
                Stepper("", onIncrement: { nudge(step) }, onDecrement: { nudge(-step) }).labelsHidden()
            }
        }
        .onAppear { text = value.map(TypedNumber.text) ?? "" }
        .onChange(of: value) { text = $0.map(TypedNumber.text) ?? "" }
    }

    private func clamp(_ x: Double) -> Double { Swift.min(max ?? .infinity, Swift.max(min ?? -.infinity, x)) }

    private func send() {
        if let x = TypedNumber.parse(text) { commit(clamp(x)) }
    }

    private func nudge(_ d: Double) {
        let x = clamp((value ?? min ?? 0) + d)
        commit((x * 1e6).rounded() / 1e6)
    }
}

/// A list of texts (formula curves) with add and remove.
struct TextsEditor: View {
    let label: String
    let values: [String]
    let commit: ([String]) -> Void
    @State private var edited: [String] = []

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            ForEach(edited.indices, id: \.self) { i in
                HStack {
                    Text("y =").font(.subheadline.monospaced())
                    TextField("2 + 0.5*x^2", text: Binding(get: { i < edited.count ? edited[i] : "" }, set: { if i < edited.count { edited[i] = $0 } }))
                        .font(.subheadline.monospaced())
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .onSubmit { commit(edited) }
                    Button {
                        edited.remove(at: i)
                        commit(edited)
                    } label: { Icon(name: "x", size: 14).foregroundStyle(Color.secondary) }
                    .accessibilityLabel("Remove this formula")
                }
            }
            Button("Add a formula") { edited.append("") }
        }
        .onAppear { edited = values }
        .onChange(of: values) { edited = $0 }
    }
}

/// One condition of a row filter: levels to keep, or a range.
struct ConditionEditor: View {
    let condition: GraphCondition
    let change: ([String: Any]) -> Void
    let remove: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text(condition.column).font(.subheadline.weight(.semibold))
                Spacer()
                Button(action: remove) { Icon(name: "x", size: 14).foregroundStyle(Color.secondary).frame(width: 30, height: 30) }
                    .accessibilityLabel("Remove the condition on \(condition.column)")
            }
            if condition.kind == "levels" {
                let kept = condition.levels ?? []
                HStack {
                    Button("Select all") { change(["levels": condition.all ?? []]) }.font(.footnote)
                    Button("Clear") { change(["levels": [String]()]) }.font(.footnote)
                }
                ForEach(condition.all ?? [], id: \.self) { level in
                    Toggle(level, isOn: Binding(get: { kept.contains(level) }, set: { on in
                        var now = kept.filter { $0 != level }
                        if on { now.append(level) }
                        change(["levels": now])
                    }))
                    .font(.subheadline)
                }
            } else {
                NumberField(label: "From", value: condition.min, min: nil, max: nil, step: 0) { change(["min": $0]) }
                NumberField(label: "To", value: condition.max, min: nil, max: nil, step: 0) { change(["max": $0]) }
                if let lo = condition.lo, let hi = condition.hi {
                    Text("Data run from \(lo.formatted()) to \(hi.formatted())").font(.caption).foregroundStyle(Color.secondary)
                }
            }
        }
        .padding(.vertical, 4)
    }
}
