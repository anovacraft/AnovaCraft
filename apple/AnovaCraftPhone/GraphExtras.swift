// The graph builder's further tools, as on the desktop's graph canvas:
// reference lines and bands, notes drawn on the plot (text, arrow, line,
// rectangle), the key's entries (rename, hide, reorder), column pickers,
// stepping a row filter through its levels, axis settings (range, ticks,
// grid, a break), selecting rows on the picture (tap, box or lasso) and
// graph files (pipeline JSON). The engine side is
// crates/app-agent/src/phone/graph/extras.rs.

import SwiftUI
import UniformTypeIdentifiers

// MARK: - What the engine answers

/// A reference line's or band's value: a number, or a statistic of the data.
enum RefValue: Codable, Hashable {
    case fixed(Double)
    case stat(String, Double?)

    private enum Keys: String, CodingKey { case stat, parameter }

    init(from decoder: Decoder) throws {
        if let x = try? decoder.singleValueContainer().decode(Double.self) {
            self = .fixed(x)
            return
        }
        let c = try decoder.container(keyedBy: Keys.self)
        self = .stat(try c.decode(String.self, forKey: .stat), try c.decodeIfPresent(Double.self, forKey: .parameter))
    }

    func encode(to encoder: Encoder) throws {
        switch self {
        case .fixed(let x):
            var c = encoder.singleValueContainer()
            try c.encode(x)
        case .stat(let key, let p):
            var c = encoder.container(keyedBy: Keys.self)
            try c.encode(key, forKey: .stat)
            try c.encodeIfPresent(p, forKey: .parameter)
        }
    }
}

struct GraphRefLine: Codable, Hashable {
    var orientation: String
    var value: RefValue
    var label: String
    var show_value: Bool
    var color: String?
    var width: Double
    var pattern: String
    var scope: String

    static let new = GraphRefLine(orientation: "horizontal", value: .stat("mean", nil), label: "", show_value: true,
                                  color: nil, width: 1.5, pattern: "dashed", scope: "whole")

    // Keeps `color` as null when automatic, which the engine reads as such.
    func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(orientation, forKey: .orientation)
        try c.encode(value, forKey: .value)
        try c.encode(label, forKey: .label)
        try c.encode(show_value, forKey: .show_value)
        try c.encode(color, forKey: .color)
        try c.encode(width, forKey: .width)
        try c.encode(pattern, forKey: .pattern)
        try c.encode(scope, forKey: .scope)
    }
}

struct GraphRefBand: Codable, Hashable {
    var orientation: String
    var from: RefValue
    var to: RefValue
    var label: String
    var color: String?
    var opacity: Double
    var edges: Bool
    var edge_labels: Bool
    var scope: String

    static let new = GraphRefBand(orientation: "horizontal", from: .stat("mean-sd", 1), to: .stat("mean-sd", -1), label: "",
                                  color: nil, opacity: 0.18, edges: true, edge_labels: true, scope: "whole")

    func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(orientation, forKey: .orientation)
        try c.encode(from, forKey: .from)
        try c.encode(to, forKey: .to)
        try c.encode(label, forKey: .label)
        try c.encode(color, forKey: .color)
        try c.encode(opacity, forKey: .opacity)
        try c.encode(edges, forKey: .edges)
        try c.encode(edge_labels, forKey: .edge_labels)
        try c.encode(scope, forKey: .scope)
    }
}

struct GraphReference: Codable, Hashable {
    var lines: [GraphRefLine]
    var bands: [GraphRefBand]
}

struct GraphStat: Decodable, Hashable {
    let value: String
    let label: String
    let parameter: Double?
}

struct GraphAnnotation: Decodable, Hashable {
    let shape: String
    let label: String
    let text: String
    let panel: Int
}

struct GraphKeyEntry: Decodable, Hashable, Identifiable {
    let id: String
    let generated: String
    let text: String
    let shown: Bool
}

struct GraphSwitcher: Decodable, Hashable {
    let role: String
    let slot: Int
    let label: String
    let current: String?
    let choices: [String]
    let all: [String]
}

struct GraphAxis: Decodable, Hashable {
    let range: [Double]?
    let major: Double?
    let minor: String
    let grid: String
    let tick_labels: Bool
    let `break`: [Double]?
}

struct GraphAxes: Decodable, Hashable {
    let x: GraphAxis
    let y: GraphAxis
}

/// What the builder's answer says about the tools in this file.
struct GraphExtrasState {
    let reference: GraphReference?
    let statistics: [GraphStat]?
    let patterns: [GraphChoice]?
    let colors: [GraphChoice]?
    let annotations: [GraphAnnotation]?
    let key: [GraphKeyEntry]?
    let switchers: [GraphSwitcher]?
    let axes: GraphAxes?
}

struct GraphHits: Decodable { let rows: [Int] }

let referenceOrientations = [GraphChoice(value: "horizontal", label: "Horizontal (a value of y)"),
                             GraphChoice(value: "vertical", label: "Vertical (a value of x)")]
let referenceScopes = [GraphChoice(value: "whole", label: "Whole graph"),
                       GraphChoice(value: "panel", label: "Each panel"),
                       GraphChoice(value: "group", label: "Each subgroup")]

extension Encodable {
    /// This value as the plain objects `Engine.call` sends.
    var engineObject: Any {
        guard let data = try? JSONEncoder().encode(self),
              let any = try? JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed]) else { return NSNull() }
        return any
    }
}

// MARK: - Touching the picture

/// What a touch on the graph's picture does.
enum PictureTool: Hashable {
    case look
    case select(String)  // tap, box or lasso
    case note(String)    // text, arrow, line or rectangle

    var title: String {
        switch self {
        case .look: return ""
        case .select("box"): return "Drag a box round rows"
        case .select("lasso"): return "Draw round rows"
        case .select: return "Tap a point or bar"
        case .note("text"): return "Tap where the text goes"
        case .note: return "Drag across the plot"
        }
    }
}

/// Gestures over the picture for selecting rows and placing notes. Points
/// are handed on in the view's own coordinates.
struct PictureTouches: View {
    let tool: PictureTool
    let tap: (CGPoint) -> Void
    let stroke: ([CGPoint]) -> Void
    @State private var path: [CGPoint] = []

    var body: some View {
        Canvas { ctx, _ in
            guard let first = path.first, let last = path.last, path.count > 1 else { return }
            var p = Path()
            switch tool {
            case .select("box"), .note("rectangle"):
                p.addRect(CGRect(x: min(first.x, last.x), y: min(first.y, last.y),
                                 width: abs(last.x - first.x), height: abs(last.y - first.y)))
            case .select("lasso"):
                p.addLines(path)
                p.closeSubpath()
            default:
                p.move(to: first)
                p.addLine(to: last)
            }
            ctx.fill(p, with: .color(Palette.accent.opacity(0.10)))
            ctx.stroke(p, with: .color(Palette.accent), style: StrokeStyle(lineWidth: 1.5, dash: [5, 3]))
        }
        .contentShape(Rectangle())
        .gesture(
            DragGesture(minimumDistance: 0)
                .onChanged { g in
                    if path.isEmpty { path = [g.startLocation] }
                    path.append(g.location)
                }
                .onEnded { g in
                    let moved = hypot(g.location.x - g.startLocation.x, g.location.y - g.startLocation.y)
                    let points = path
                    path = []
                    if moved < 6 {
                        tap(g.startLocation)
                    } else {
                        stroke(points)
                    }
                }
        )
    }
}

// MARK: - Reference lines and bands

struct ReferenceCard: View {
    let reference: GraphReference
    let extras: () -> GraphExtrasState?
    let commit: (GraphReference) -> Void

    var body: some View {
        Card(title: "Reference lines") {
            ForEach(Array(reference.lines.enumerated()), id: \.offset) { i, line in
                NavigationLink {
                    GraphReferenceLineEditor(line: line, extras: extras()) { changed in
                        var r = reference
                        if let changed { r.lines[i] = changed } else { r.lines.remove(at: i) }
                        commit(r)
                    }
                } label: {
                    RowLabel(describe(line), icon: "minus", size: 16)
                }
            }
            ForEach(Array(reference.bands.enumerated()), id: \.offset) { i, band in
                NavigationLink {
                    GraphReferenceBandEditor(band: band, extras: extras()) { changed in
                        var r = reference
                        if let changed { r.bands[i] = changed } else { r.bands.remove(at: i) }
                        commit(r)
                    }
                } label: {
                    RowLabel(band.label.isEmpty ? "Band" : band.label, icon: "rows-3", size: 16)
                }
            }
            HStack(spacing: 16) {
                Button {
                    var r = reference
                    r.lines.append(.new)
                    commit(r)
                } label: { RowLabel("Add a line", icon: "plus", size: 16) }
                Button {
                    var r = reference
                    r.bands.append(.new)
                    commit(r)
                } label: { RowLabel("Add a band", icon: "plus", size: 16) }
            }
        }
    }

    private func describe(_ line: GraphRefLine) -> String {
        if !line.label.isEmpty { return line.label }
        let axis = line.orientation == "vertical" ? "x" : "y"
        switch line.value {
        case .fixed(let v): return "\(axis) = \(v.formatted())"
        case .stat(let key, _):
            return extras()?.statistics?.first { $0.value == key }?.label ?? key
        }
    }
}

/// The value of a line or one edge of a band: typed, or a statistic.
struct RefValueRows: View {
    let label: String
    let value: RefValue
    let statistics: [GraphStat]
    let set: (RefValue) -> Void

    private var kind: String {
        if case .stat(let key, _) = value { return key }
        return "fixed"
    }

    var body: some View {
        Picker(label, selection: Binding(get: { kind }, set: { k in
            if k == "fixed" {
                set(.fixed(0))
            } else {
                set(.stat(k, statistics.first { $0.value == k }?.parameter))
            }
        })) {
            Text("A value").tag("fixed")
            ForEach(statistics, id: \.value) { Text($0.label).tag($0.value) }
        }
        switch value {
        case .fixed(let x):
            NumberField(label: "Value", value: x, min: nil, max: nil, step: 0) { set(.fixed($0)) }
        case .stat(let key, let p):
            if p != nil {
                NumberField(label: key == "quantile" ? "Proportion" : "Multiple of SD", value: p, min: nil, max: nil, step: 0) {
                    set(.stat(key, $0))
                }
            }
        }
    }
}

struct ColorRow: View {
    let color: String?
    let colors: [GraphChoice]
    let set: (String?) -> Void

    var body: some View {
        Picker("Colour", selection: Binding(get: { color ?? "" }, set: { set($0.isEmpty ? nil : $0) })) {
            Text("Automatic").tag("")
            ForEach(colors, id: \.value) { Text($0.label).tag($0.value) }
            if let color, !colors.contains(where: { $0.value == color }) { Text(color).tag(color) }
        }
    }
}

struct GraphReferenceLineEditor: View {
    @Environment(\.dismiss) private var dismiss
    @State var line: GraphRefLine
    let extras: GraphExtrasState?
    /// The changed line, or nil to remove it.
    let commit: (GraphRefLine?) -> Void

    var body: some View {
        Form {
            Section {
                Picker("Direction", selection: bind(\.orientation)) {
                    ForEach(referenceOrientations, id: \.value) { Text($0.label).tag($0.value) }
                }
                RefValueRows(label: "At", value: line.value, statistics: extras?.statistics ?? []) { v in
                    line.value = v
                    commit(line)
                }
                Picker("Drawn for", selection: bind(\.scope)) {
                    ForEach(referenceScopes, id: \.value) { Text($0.label).tag($0.value) }
                }
            }
            Section {
                TitleField(label: "Label", text: line.label) { t in
                    line.label = t
                    commit(line)
                }
                Toggle("Show the value", isOn: bind(\.show_value))
            }
            Section {
                ColorRow(color: line.color, colors: extras?.colors ?? []) { c in
                    line.color = c
                    commit(line)
                }
                NumberField(label: "Width", value: line.width, min: 0.25, max: 12, step: 0.5) { w in
                    line.width = w
                    commit(line)
                }
                Picker("Pattern", selection: bind(\.pattern)) {
                    ForEach(extras?.patterns ?? [], id: \.value) { Text($0.label).tag($0.value) }
                }
            }
            Section {
                Button("Remove line", role: .destructive) {
                    commit(nil)
                    dismiss()
                }
            }
        }
        .navigationTitle("Reference line")
        .navigationBarTitleDisplayMode(.inline)
    }

    private func bind<T>(_ key: WritableKeyPath<GraphRefLine, T>) -> Binding<T> {
        Binding(get: { line[keyPath: key] }, set: { v in
            line[keyPath: key] = v
            commit(line)
        })
    }
}

struct GraphReferenceBandEditor: View {
    @Environment(\.dismiss) private var dismiss
    @State var band: GraphRefBand
    let extras: GraphExtrasState?
    let commit: (GraphRefBand?) -> Void

    var body: some View {
        Form {
            Section {
                Picker("Direction", selection: bind(\.orientation)) {
                    ForEach(referenceOrientations, id: \.value) { Text($0.label).tag($0.value) }
                }
                Picker("Drawn for", selection: bind(\.scope)) {
                    ForEach(referenceScopes, id: \.value) { Text($0.label).tag($0.value) }
                }
            }
            Section("From") {
                RefValueRows(label: "From", value: band.from, statistics: extras?.statistics ?? []) { v in
                    band.from = v
                    commit(band)
                }
            }
            Section("To") {
                RefValueRows(label: "To", value: band.to, statistics: extras?.statistics ?? []) { v in
                    band.to = v
                    commit(band)
                }
            }
            Section {
                TitleField(label: "Label", text: band.label) { t in
                    band.label = t
                    commit(band)
                }
                Toggle("Edge lines", isOn: bind(\.edges))
                Toggle("Edge values", isOn: bind(\.edge_labels))
                ColorRow(color: band.color, colors: extras?.colors ?? []) { c in
                    band.color = c
                    commit(band)
                }
                VStack(alignment: .leading) {
                    Text("Opacity \(Int((band.opacity * 100).rounded())) %")
                    Slider(value: $band.opacity, in: 0.02...1) { editing in
                        if !editing { commit(band) }
                    }
                }
            }
            Section {
                Button("Remove band", role: .destructive) {
                    commit(nil)
                    dismiss()
                }
            }
        }
        .navigationTitle("Reference band")
        .navigationBarTitleDisplayMode(.inline)
    }

    private func bind<T>(_ key: WritableKeyPath<GraphRefBand, T>) -> Binding<T> {
        Binding(get: { band[keyPath: key] }, set: { v in
            band[keyPath: key] = v
            commit(band)
        })
    }
}

// MARK: - Notes on the plot

struct AnnotationsCard: View {
    let annotations: [GraphAnnotation]
    let perform: ([String: Any]) -> Void

    var body: some View {
        Card(title: "Notes") {
            ForEach(Array(annotations.enumerated()), id: \.offset) { i, note in
                HStack(spacing: 8) {
                    Icon(name: icon(note.shape), size: 16).foregroundStyle(Palette.accent)
                    TitleField(label: note.label, text: note.text) { perform(["op": "annotation_text", "index": i, "text": $0]) }
                    Button {
                        perform(["op": "annotation_remove", "index": i])
                    } label: {
                        Icon(name: "x", size: 14).foregroundStyle(Color.secondary).frame(width: 30, height: 30)
                    }
                    .accessibilityLabel("Remove this \(note.label.lowercased())")
                }
            }
        }
    }

    private func icon(_ shape: String) -> String {
        switch shape {
        case "arrow": return "move-up-right"
        case "line": return "minus"
        case "rectangle": return "square"
        default: return "type"
        }
    }
}

// MARK: - The key

struct KeyEditorScreen: View {
    let latest: () -> [GraphKeyEntry]
    let perform: ([String: Any]) -> Void

    var body: some View {
        let entries = latest()
        Form {
            Section {
                ForEach(Array(entries.enumerated()), id: \.element.id) { i, entry in
                    VStack(alignment: .leading, spacing: 6) {
                        HStack {
                            TitleField(label: entry.generated, text: entry.text) {
                                perform(["op": "key_rename", "id": entry.id, "text": $0])
                            }
                            Toggle("Show \(entry.text)", isOn: Binding(get: { entry.shown }, set: { on in
                                perform(["op": "key_hide", "id": entry.id, "hidden": !on])
                            }))
                            .labelsHidden()
                        }
                        HStack(spacing: 18) {
                            Button {
                                perform(["op": "key_move", "id": entry.id, "earlier": true])
                            } label: { Icon(name: "arrow-up", size: 16) }
                            .disabled(i == 0)
                            .accessibilityLabel("Move \(entry.text) up")
                            Button {
                                perform(["op": "key_move", "id": entry.id, "earlier": false])
                            } label: { Icon(name: "arrow-down", size: 16) }
                            .disabled(i == entries.count - 1)
                            .accessibilityLabel("Move \(entry.text) down")
                        }
                        .buttonStyle(.borderless)
                    }
                }
            }
            Section {
                Button("Reset key") { perform(["op": "key_reset"]) }.tint(Color.primary)
            }
        }
        .navigationTitle("Edit key")
        .navigationBarTitleDisplayMode(.inline)
    }
}

// MARK: - Column pickers

struct SwitchersCard: View {
    let switchers: [GraphSwitcher]
    let perform: ([String: Any]) -> Void
    @State private var editing: Int?

    var body: some View {
        card
            .sheet(isPresented: Binding(get: { editing != nil }, set: { if !$0 { editing = nil } })) {
                if let i = editing, let w = switchers[safe: i] {
                    NavigationStack {
                        SwitcherChoicesScreen(switcher: w) { perform(["op": "switcher_choices", "index": i, "choices": $0]) }
                            .toolbar {
                                ToolbarItem(placement: .confirmationAction) { Button("Done") { editing = nil } }
                            }
                    }
                    .presentationDetents([.medium, .large])
                }
            }
    }

    private var card: some View {
        Card(title: "Column pickers") {
            ForEach(Array(switchers.enumerated()), id: \.offset) { i, w in
                VStack(alignment: .leading, spacing: 6) {
                    Text(w.label).font(.caption.weight(.semibold)).foregroundStyle(Color.secondary)
                    HStack(spacing: 10) {
                        Button {
                            perform(["op": "switcher_step", "index": i, "steps": -1])
                        } label: { Icon(name: "chevron-left", size: 18).frame(width: 32, height: 32) }
                        .accessibilityLabel("Previous column for \(w.label)")
                        Menu {
                            ForEach(w.choices, id: \.self) { c in
                                Button(c) { perform(["op": "switcher_pick", "index": i, "column": c]) }
                            }
                        } label: {
                            Text(w.current ?? "").font(.subheadline.weight(.semibold)).foregroundStyle(Color.primary)
                                .lineLimit(1).frame(maxWidth: .infinity)
                        }
                        Button {
                            perform(["op": "switcher_step", "index": i, "steps": 1])
                        } label: { Icon(name: "chevron-right", size: 18).frame(width: 32, height: 32) }
                        .accessibilityLabel("Next column for \(w.label)")
                        Menu {
                            Button("Columns to step through…") { editing = i }
                            Button("Remove picker", role: .destructive) { perform(["op": "switcher_remove", "index": i]) }
                        } label: {
                            Icon(name: "ellipsis", size: 18).frame(width: 32, height: 32)
                        }
                        .accessibilityLabel("Column picker for \(w.label)")
                    }
                    .buttonStyle(.borderless)
                }
            }
        }
    }
}

struct SwitcherChoicesScreen: View {
    let switcher: GraphSwitcher
    let commit: ([String]) -> Void
    @State private var chosen: [String] = []

    var body: some View {
        List(switcher.all, id: \.self) { c in
            Toggle(c, isOn: Binding(get: { chosen.contains(c) }, set: { on in
                // Kept in the table's order.
                let now = Set(chosen.filter { $0 != c } + (on ? [c] : []))
                chosen = switcher.all.filter(now.contains)
                commit(chosen)
            }))
        }
        .navigationTitle(switcher.label)
        .navigationBarTitleDisplayMode(.inline)
        .onAppear { chosen = switcher.choices }
    }
}

// MARK: - Stepping a filter condition

struct FilterStepper: View {
    let position: [Int]?
    let playing: Bool
    let step: (Int) -> Void
    let play: () -> Void

    var body: some View {
        HStack(spacing: 14) {
            Button { step(-1) } label: { Icon(name: "skip-back", size: 18) }
                .accessibilityLabel("Previous step")
            Button(action: play) { Icon(name: playing ? "pause" : "play", size: 18) }
                .accessibilityLabel(playing ? "Pause" : "Play")
            Button { step(1) } label: { Icon(name: "skip-forward", size: 18) }
                .accessibilityLabel("Next step")
            Spacer()
            if let position, position.count == 2 {
                Text("\(position[0]) of \(position[1])").font(.subheadline.monospacedDigit()).foregroundStyle(Color.secondary)
            }
        }
        .buttonStyle(.borderless)
        .foregroundStyle(Palette.accent)
    }
}

// MARK: - Axis settings

struct AxisSettingsScreen: View {
    let axis: String
    let latest: () -> GraphAxis?
    let perform: ([String: Any]) -> Void
    @State private var from: Double?
    @State private var to: Double?
    @State private var breaking = false
    @State private var breakFrom: Double?
    @State private var breakTo: Double?

    private let minorChoices = ["none", "auto", "2", "4", "5", "10"]

    var body: some View {
        let a = latest()
        Form {
            Section("Range") {
                NumberField(label: "From", value: from ?? a?.range?.first, min: nil, max: nil, step: 0) { x in
                    from = x
                    sendRange(a)
                }
                NumberField(label: "To", value: to ?? a?.range?.last, min: nil, max: nil, step: 0) { x in
                    to = x
                    sendRange(a)
                }
                if a?.range != nil {
                    Button("Fit to the data") {
                        from = nil
                        to = nil
                        set("range", NSNull())
                    }
                    .tint(Color.primary)
                }
            }
            Section("Ticks") {
                Toggle("Automatic tick spacing", isOn: Binding(get: { a?.major == nil }, set: { auto in
                    set("major", auto ? NSNull() : defaultSpacing(a) as Any)
                }))
                if let major = a?.major {
                    NumberField(label: "Every", value: major, min: nil, max: nil, step: 0) { set("major", $0) }
                }
                Picker("Minor ticks", selection: Binding(get: { a?.minor ?? "auto" }, set: { set("minor", $0) })) {
                    Text("None").tag("none")
                    Text("Automatic").tag("auto")
                    ForEach(minorChoices.dropFirst(2), id: \.self) { Text("\($0) per interval").tag($0) }
                    if let m = a?.minor, !minorChoices.contains(m) { Text(m).tag(m) }
                }
                Toggle("Tick labels", isOn: Binding(get: { a?.tick_labels ?? true }, set: { set("tick_labels", $0) }))
            }
            Section("Grid") {
                Picker("Grid lines", selection: Binding(get: { a?.grid ?? "major" }, set: { set("grid", $0) })) {
                    Text("None").tag("none")
                    Text("Major").tag("major")
                    Text("Major and minor").tag("major-and-minor")
                }
            }
            Section("Axis break") {
                Toggle("Break the axis", isOn: Binding(get: { a?.break != nil || breaking }, set: { on in
                    breaking = on
                    if on {
                        breakFrom = breakFrom ?? a?.range?.first
                    } else {
                        breakFrom = nil
                        breakTo = nil
                        set("break", NSNull())
                    }
                }))
                if a?.break != nil || breaking {
                    NumberField(label: "Leave out from", value: breakFrom ?? a?.break?.first, min: nil, max: nil, step: 0) { x in
                        breakFrom = x
                        sendBreak(a)
                    }
                    NumberField(label: "To", value: breakTo ?? a?.break?.last, min: nil, max: nil, step: 0) { x in
                        breakTo = x
                        sendBreak(a)
                    }
                }
            }
        }
        .navigationTitle(axis == "x" ? "X axis" : "Y axis")
        .navigationBarTitleDisplayMode(.inline)
    }

    private func set(_ key: String, _ value: Any) {
        perform(["op": "axis", "axis": axis, "key": key, "value": value])
    }

    private func sendRange(_ a: GraphAxis?) {
        guard let lo = from ?? a?.range?.first, let hi = to ?? a?.range?.last, lo != hi else { return }
        set("range", [lo, hi])
    }

    private func sendBreak(_ a: GraphAxis?) {
        guard let lo = breakFrom ?? a?.break?.first, let hi = breakTo ?? a?.break?.last, lo != hi else { return }
        set("break", [lo, hi])
    }

    private func defaultSpacing(_ a: GraphAxis?) -> Double {
        guard let r = a?.range, r.count == 2, r[1] != r[0] else { return 1 }
        return Ticks.nice(min(r[0], r[1])...max(r[0], r[1]), target: 5).step
    }
}
