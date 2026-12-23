// The rotatable 3-D scatter plot (Visualize ▸ 3-D scatter plot) and the
// contour look of a report's contour maps. The engine
// (crates/app-agent/src/phone/three_d.rs) sends every row's position,
// colour, size and marker once; turning is drawn here. One finger, held still then dragged, turns
// the box, two pinch to zoom, double-tap resets; tap a point to select its
// row. The angle it is left at is kept with the report, as on the desktop.

import SwiftUI

struct Scatter3DData: Decodable {
    struct Point: Decodable {
        let row: Int
        let at: [Double?]
        let c: ChartColor
        let r: Double
        let shape: MarkerShape
    }
    struct Level: Decodable, Hashable {
        let label: String
        let c: ChartColor?
        let shape: MarkerShape
    }
    struct ColorKey: Decodable {
        let title: String
        let levels: [Level]?
        let min: Double?
        let max: Double?
        let ramp: [ChartColor]?
    }
    struct SizeKey: Decodable { let title: String; let min: Double?; let max: Double? }
    struct ShapeKey: Decodable { let title: String; let levels: [Level] }
    struct Angle: Decodable { let turn: Double; let tilt: Double }

    let title: String
    let names: [String]
    let ranges: [[Double?]]
    let points: [Point]
    let color: ColorKey?
    let size: SizeKey?
    let shape: ShapeKey?
    let drop_lines: Bool
    let camera: Angle
    let default_point: ChartColor
    let excluded: ChartColor
    let selected: ChartColor
}

private struct Scatter3DReply: Decodable { let scatter: Scatter3DData? }

struct Scatter3DSection: View {
    let table: String
    let report: Int
    let revision: Int
    @ObservedObject var rows: TableRows
    @Binding var camera: SurfaceCamera

    @State private var data: Scatter3DData?
    @State private var failure: String?
    @State private var placed = false

    var body: some View {
        Group {
            if let data {
                VStack(alignment: .leading, spacing: 10) {
                    Scatter3DCanvas(data: data, rows: rows, camera: $camera) { saveAngle() }
                    Scatter3DKey(data: data)
                    // The picture above is the last one that worked.
                    if let failure { Text(failure).font(.footnote).foregroundStyle(.red) }
                }
            } else if let failure {
                Text(failure).font(.footnote).foregroundStyle(Color.secondary)
            } else {
                ProgressView().frame(maxWidth: .infinity, minHeight: 200)
            }
        }
        .task(id: revision) { await load() }
    }

    private func load() async {
        do {
            let reply: Scatter3DReply = try await Engine.call("scatter3d", ["table": table, "report": report])
            data = reply.scatter
            failure = nil
            // Open at the angle kept with the report.
            if let d = reply.scatter, !placed {
                camera = SurfaceCamera(azimuth: d.camera.turn, elevation: d.camera.tilt, zoom: camera.zoom)
                placed = true
            }
        } catch {
            failure = error.localizedDescription
        }
    }

    private func saveAngle() {
        let angle = camera
        Task {
            let _: SavedReportIndex? = try? await Engine.call("set_view3d", ["table": table, "report": report,
                                                                              "turn": angle.azimuth, "tilt": angle.elevation])
        }
    }
}

struct SavedReportIndex: Decodable { let report: Int }

/// The box, its ticks and names, and the points back to front.
private struct Scatter3DCanvas: View {
    let data: Scatter3DData
    @ObservedObject var rows: TableRows
    @Binding var camera: SurfaceCamera
    let turned: () -> Void
    @Environment(\.colorScheme) private var scheme
    @State private var start: SurfaceCamera?
    @State private var pinchStart: Double?

    var body: some View {
        GeometryReader { g in
            let frame = Frame(data: data, camera: camera, size: g.size)
            Canvas { ctx, _ in draw(&ctx, frame) }
                .contentShape(Rectangle())
                .gesture(SpatialTapGesture(count: 2).onEnded { _ in
                    camera = SurfaceCamera()
                    turned()
                }.exclusively(before: SpatialTapGesture().onEnded { e in tap(e.location, frame) }))
                // Held still, then dragged, so a swipe scrolls the page.
                .modifier(PlotDrags(gesture: rotate, exclusive: false,
                                    onChange: turn, onEnd: { _, _ in endTurn() }))
                .simultaneousGesture(pinch)
                .preference(key: PlotDragging.self, value: start != nil)
        }
        .frame(height: (UIScreen.main.bounds.width - 2 * (16 + 14)) / 1.1)
        .clipped()
        .accessibilityElement()
        .accessibilityLabel("\(data.names[safe: 2] ?? "") against \(data.names[safe: 0] ?? "") and \(data.names[safe: 1] ?? "")")
        .accessibilityAdjustableAction { direction in
            camera.azimuth += direction == .increment ? 15 : -15
            turned()
        }
    }

    private var rotate: some Gesture {
        LongPressGesture(minimumDuration: PlotDrags<DragGesture>.hold, maximumDistance: 8)
            .sequenced(before: DragGesture(minimumDistance: 0))
            .onChanged { value in
                if case .second(true, let d?) = value { turn(PlotDragValue(d)) }
            }
            .onEnded { _ in endTurn() }
    }

    private func turn(_ d: PlotDragValue) {
        let base = start ?? camera
        if start == nil {
            start = camera
            // The same tap the plots give when a selection drag starts.
            UIImpactFeedbackGenerator(style: .light).impactOccurred()
        }
        camera.azimuth = base.azimuth + Double(d.translation.width) * 0.5
        camera.elevation = min(max(base.elevation + Double(d.translation.height) * 0.4, -90), 90)
    }

    private func endTurn() {
        guard start != nil else { return }
        start = nil
        turned()
    }

    private var pinch: some Gesture {
        MagnificationGesture()
            .onChanged { k in
                let base = pinchStart ?? camera.zoom
                if pinchStart == nil { pinchStart = camera.zoom }
                camera.zoom = min(max(base * Double(k), 0.6), 4)
            }
            .onEnded { _ in pinchStart = nil }
    }

    private func tap(_ at: CGPoint, _ f: Frame) {
        var best: (Int, CGFloat)?
        for p in data.points where !rows.hidden.contains(p.row) {
            guard let s = f.screen(p) else { continue }
            let d = hypot(s.x - at.x, s.y - at.y)
            if d < 22, d < (best?.1 ?? .infinity) { best = (p.row, d) }
        }
        Task {
            if let best { await rows.select([best.0]) } else { await rows.clear() }
        }
    }

    private func draw(_ ctx: inout GraphicsContext, _ f: Frame) {
        let ink = Color.primary
        // The floor and the back walls' edges, behind the points.
        var floor = Path()
        floor.addLines([(-1.0, -1.0), (1, -1), (1, 1), (-1, 1)].map { f.unit($0.0, $0.1, -1) })
        floor.closeSubpath()
        ctx.fill(floor, with: .color(ink.opacity(scheme == .dark ? 0.06 : 0.04)))
        ctx.stroke(floor, with: .color(ink.opacity(0.25)), lineWidth: 0.8)
        let corners = [(-1.0, -1.0), (1, -1), (1, 1), (-1, 1)]
        var back = Path()
        for (x, y) in corners where f.camera.project((x, y, 0)).2 < 0.05 {
            back.move(to: f.unit(x, y, -1))
            back.addLine(to: f.unit(x, y, 1))
        }
        for k in 0..<4 {
            let a = corners[k], b = corners[(k + 1) % 4]
            guard f.camera.project(((a.0 + b.0) / 2, (a.1 + b.1) / 2, 0)).2 < 0.05 else { continue }
            back.move(to: f.unit(a.0, a.1, 1))
            back.addLine(to: f.unit(b.0, b.1, 1))
        }
        let edges = f.frontEdges()
        back.move(to: f.unit(edges.zCorner.0, edges.zCorner.1, -1))
        back.addLine(to: f.unit(edges.zCorner.0, edges.zCorner.1, 1))
        ctx.stroke(back, with: .color(ink.opacity(0.22)), lineWidth: 0.7)
        let names = drawTicks(&ctx, f, edges)
        // The names go over the points.
        defer {
            for n in names {
                for l in n.lines {
                    ctx.drawAxisName(Text(l.text).font(.system(size: n.size, weight: .medium)).foregroundColor(.primary), at: l.at)
                }
            }
        }
        // Points, farthest first; drop lines to the floor.
        let shown = data.points.compactMap { p -> (Scatter3DData.Point, Double)? in
            guard !rows.hidden.contains(p.row), let n = f.norm(p) else { return nil }
            return (p, f.camera.project(n).2)
        }.sorted { $0.1 < $1.1 }
        let selectedInk = data.selected.resolve(scheme)
        for (p, _) in shown {
            guard let n = f.norm(p) else { continue }
            let s = f.unit(n.0, n.1, n.2)
            if data.drop_lines {
                var stick = Path()
                stick.move(to: s)
                stick.addLine(to: f.unit(n.0, n.1, -1))
                ctx.stroke(stick, with: .color(ink.opacity(0.3)), lineWidth: 0.6)
            }
            let r = CGFloat(p.r) * CGFloat(min(max(f.camera.zoom, 1), 2))
            let excluded = rows.excluded.contains(p.row)
            let (mark, fills) = PanelPainter.marker(p.shape, at: s, r: r)
            if excluded {
                ctx.stroke(mark, with: .color(data.excluded.resolve(scheme)), lineWidth: 1.2)
            } else if fills {
                ctx.fill(mark, with: .color(p.c.resolve(scheme)))
                ctx.stroke(mark, with: .color(Color(.systemBackground).opacity(0.7)), lineWidth: 0.6)
            } else {
                ctx.stroke(mark, with: .color(p.c.resolve(scheme)), lineWidth: 1.6)
            }
            if rows.selected.contains(p.row) {
                let rr = r + 3
                ctx.stroke(Path(ellipseIn: CGRect(x: s.x - rr, y: s.y - rr, width: 2 * rr, height: 2 * rr)),
                           with: .color(selectedInk), lineWidth: 2)
            }
        }
    }

    /// Tick values along two front floor edges (x and y) and up a back
    /// corner (z). Returns the column names, placed.
    private func drawTicks(_ ctx: inout GraphicsContext, _ f: Frame, _ edges: (ySide: Double, xSide: Double, zCorner: (Double, Double))) -> [AxisNamePlacer.Placed] {
        let font = Font.system(size: 9.5).monospacedDigit()
        var names = AxisNamePlacer(canvas: f.size)
        // The floor names wait until every tick label has its place.
        var floor: [(name: String, at: CGPoint, d: CGVector)] = []
        let ink = Color.secondary
        func axis(_ k: Int) -> [(Double, String)] {
            guard let r = data.ranges[safe: k], r.count == 2, let lo = r[0], let hi = r[1], hi > lo else { return [] }
            let (ticks, step) = Ticks.nice(lo...hi, target: 4)
            return ticks.filter { $0 >= lo && $0 <= hi }.map { (2 * ($0 - lo) / (hi - lo) - 1, Ticks.label($0, step: step)) }
        }
        func outward(_ from: CGPoint, _ to: CGPoint) -> CGVector {
            let dx = to.x - from.x, dy = to.y - from.y, n = max(hypot(dx, dy), 0.001)
            return CGVector(dx: dx / n, dy: dy / n)
        }
        func anchor(_ d: CGVector) -> UnitPoint { UnitPoint(x: 0.5 - 0.5 * d.dx, y: 0.5 - 0.5 * d.dy) }
        var tick = Path()
        func floorAxis(_ ticks: [(Double, String)], at: (Double) -> (Double, Double), out: (Double) -> (Double, Double), name: String) {
            var reach: CGFloat = 0
            for (t, label) in ticks {
                let a = at(t), b = out(t)
                let p = f.unit(a.0, a.1, -1)
                let d = outward(p, f.unit(b.0, b.1, -1))
                tick.move(to: p)
                tick.addLine(to: CGPoint(x: p.x + d.dx * 4, y: p.y + d.dy * 4))
                let place = CGPoint(x: p.x + d.dx * 7, y: p.y + d.dy * 7)
                ctx.draw(Text(label).font(font).foregroundColor(ink), at: place, anchor: anchor(d))
                names.tick(label, at: place, anchor: anchor(d), size: 9.5)
                reach = max(reach, CGFloat(label.count) * 5.6 * abs(d.dx) + 12 * abs(d.dy))
            }
            let a = at(0), b = out(0)
            let p = f.unit(a.0, a.1, -1)
            let d = outward(p, f.unit(b.0, b.1, -1))
            let gap = 7 + reach + 6
            floor.append((name, CGPoint(x: p.x + d.dx * gap, y: p.y + d.dy * gap), d))
        }
        floorAxis(axis(0), at: { ($0, edges.ySide) }, out: { ($0, edges.ySide * 1.3) }, name: data.names[safe: 0] ?? "")
        floorAxis(axis(1), at: { (edges.xSide, $0) }, out: { (edges.xSide * 1.3, $0) }, name: data.names[safe: 1] ?? "")
        let (cx, cy) = edges.zCorner
        let left = f.unit(cx, cy, 0).x <= f.centre.x
        var upright = UprightLabels(from: f.unit(cx, cy, -1), to: f.unit(cx, cy, 1), size: 9.5)
        for (w, label) in axis(2) {
            let p = f.unit(cx, cy, w)
            guard upright.fits(p.y) else { continue }
            tick.move(to: p)
            tick.addLine(to: CGPoint(x: p.x + (left ? -4 : 4), y: p.y))
            let place = CGPoint(x: p.x + (left ? -6 : 6), y: p.y)
            ctx.draw(Text(label).font(font).foregroundColor(ink), at: place, anchor: left ? .trailing : .leading)
            names.tick(label, at: place, anchor: left ? .trailing : .leading, size: 9.5)
        }
        ctx.stroke(tick, with: .color(ink.opacity(0.6)), lineWidth: 0.7)
        let top = f.unit(cx, cy, 1)
        var placed = [names.place(data.names[safe: 2] ?? "", at: CGPoint(x: top.x, y: top.y - 8), anchor: .bottom, down: false, share: 1)]
        for n in floor { placed.append(names.place(n.name, at: n.at, anchor: anchor(n.d), down: n.d.dy >= 0, share: 0.5)) }
        return placed
    }

    /// The view's projection onto the canvas.
    private struct Frame {
        let data: Scatter3DData
        let camera: SurfaceCamera
        let size: CGSize
        let centre: CGPoint
        let scale: CGFloat

        init(data: Scatter3DData, camera: SurfaceCamera, size: CGSize) {
            self.data = data
            self.camera = camera
            self.size = size
            centre = CGPoint(x: size.width / 2, y: size.height / 2)
            // A fixed scale (the cube's bounding sphere) so turning never
            // changes the size; room for the tick labels and names.
            scale = min(size.width / (2 * 2.0), size.height / (2 * 1.9)) * CGFloat(camera.zoom)
        }

        func unit(_ x: Double, _ y: Double, _ z: Double) -> CGPoint {
            let p = camera.project((x, y, z))
            return CGPoint(x: centre.x + CGFloat(p.0) * scale, y: centre.y - CGFloat(p.1) * scale)
        }

        /// A point's place in the cube [−1, 1]³.
        func norm(_ p: Scatter3DData.Point) -> (Double, Double, Double)? {
            guard p.at.count == 3 else { return nil }
            var out: [Double] = []
            for k in 0..<3 {
                guard let v = p.at[k], let r = data.ranges[safe: k], r.count == 2, let lo = r[0], let hi = r[1], hi > lo else { return nil }
                out.append(2 * (v - lo) / (hi - lo) - 1)
            }
            return (out[0], out[1], out[2])
        }

        func screen(_ p: Scatter3DData.Point) -> CGPoint? {
            norm(p).map { unit($0.0, $0.1, $0.2) }
        }

        func frontEdges() -> (ySide: Double, xSide: Double, zCorner: (Double, Double)) {
            let ySide: Double = camera.project((0, -1, -1)).2 >= camera.project((0, 1, -1)).2 ? -1 : 1
            let xSide: Double = camera.project((-1, 0, -1)).2 >= camera.project((1, 0, -1)).2 ? -1 : 1
            let a = (-xSide, ySide), b = (xSide, -ySide)
            let corner = unit(a.0, a.1, 0).x <= unit(b.0, b.1, 0).x ? a : b
            return (ySide, xSide, corner)
        }
    }
}

/// The key: colour levels (with their markers) or a colour bar, the size
/// column's range and the shape levels, each under its column's name.
private struct Scatter3DKey: View {
    let data: Scatter3DData
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            if let c = data.color {
                if let levels = c.levels {
                    levelList(c.title, levels)
                } else if let ramp = c.ramp, let lo = c.min, let hi = c.max {
                    VStack(alignment: .leading, spacing: 3) {
                        Text(c.title).font(.caption.weight(.semibold))
                        LinearGradient(colors: ramp.map { $0.resolve(scheme) }, startPoint: .leading, endPoint: .trailing)
                            .frame(height: 10)
                            .clipShape(RoundedRectangle(cornerRadius: 3))
                        HStack {
                            Text(Ticks.label(lo, step: (hi - lo) / 100))
                            Spacer()
                            Text(Ticks.label(hi, step: (hi - lo) / 100))
                        }
                        .font(.caption2.monospacedDigit())
                        .foregroundStyle(Color.secondary)
                    }
                }
            }
            if let s = data.size, let lo = s.min, let hi = s.max {
                HStack(spacing: 6) {
                    Text(s.title).font(.caption.weight(.semibold))
                    Circle().stroke(Color.primary.opacity(0.6)).frame(width: 7, height: 7)
                    Text(Ticks.label(lo, step: max(hi - lo, 1e-9) / 100)).font(.caption2.monospacedDigit())
                    Text("to").font(.caption2).foregroundStyle(Color.secondary)
                    Circle().stroke(Color.primary.opacity(0.6)).frame(width: 18, height: 18)
                    Text(Ticks.label(hi, step: max(hi - lo, 1e-9) / 100)).font(.caption2.monospacedDigit())
                }
            }
            if let s = data.shape { levelList(s.title, s.levels) }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func levelList(_ title: String, _ levels: [Scatter3DData.Level]) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(title).font(.caption.weight(.semibold))
            LazyVGrid(columns: [GridItem(.adaptive(minimum: 110), alignment: .leading)], alignment: .leading, spacing: 4) {
                ForEach(levels, id: \.self) { l in
                    HStack(spacing: 5) {
                        Canvas { ctx, size in
                            let (mark, fills) = PanelPainter.marker(l.shape, at: CGPoint(x: size.width / 2, y: size.height / 2), r: 4.5)
                            let ink = l.c?.resolve(scheme) ?? Color.primary
                            if fills { ctx.fill(mark, with: .color(ink)) } else { ctx.stroke(mark, with: .color(ink), lineWidth: 1.5) }
                        }
                        .frame(width: 14, height: 14)
                        Text(l.label).font(.caption).lineLimit(1)
                    }
                }
            }
        }
    }
}

// MARK: - Contour look

struct ContourLookReply: Decodable {
    let style: JSONValue
    let `default`: Bool
    let scales: [GraphChoice]
    let levels: Int
    let data: [Double?]?
}

/// How a report's contour maps are drawn: fill, lines, level values,
/// colours (with reverse, opacity and, for the diverging scale, its centre),
/// the number of levels and a fixed range.
struct ContourLookScreen: View {
    @Environment(\.dismiss) private var dismiss
    let table: String
    let report: Int
    /// Called after a change, so the report draws again.
    let changed: () -> Void

    @State private var reply: ContourLookReply?
    @State private var fill = true
    @State private var lines = true
    @State private var labels = true
    @State private var scale = "sequential"
    @State private var reverse = false
    @State private var opacity = 1.0
    @State private var levels: Int?
    @State private var low: Double?
    @State private var high: Double?
    @State private var centre: Double?
    @State private var failure: String?

    var body: some View {
        NavigationStack {
            Form {
                if let reply {
                    if let failure { Section { Text(failure).foregroundStyle(.red) } }
                    Section {
                        Toggle("Fill between levels", isOn: bind($fill))
                        Toggle("Level lines", isOn: bind($lines))
                        Toggle("Level values", isOn: bind($labels))
                    }
                    if fill {
                        Section("Colours") {
                            Picker("Colours", selection: bind($scale)) {
                                ForEach(reply.scales, id: \.value) { Text($0.label).tag($0.value) }
                            }
                            Toggle("Reverse colours", isOn: bind($reverse))
                            HStack {
                                Text("Opacity")
                                Slider(value: $opacity, in: 0.2...1, onEditingChanged: { editing in if !editing { send() } })
                                Text(opacity.formatted(.number.precision(.fractionLength(2)))).monospacedDigit()
                            }
                            if scale == "diverging" {
                                Toggle("Centre at a value", isOn: Binding(get: { centre != nil }, set: { on in
                                    centre = on ? middle(reply) : nil
                                    send()
                                }))
                                if centre != nil {
                                    NumberField(label: "Centre", value: centre, min: nil, max: nil, step: 0) { centre = $0; send() }
                                }
                            }
                        }
                    }
                    Section("Levels") {
                        Toggle("Set the number of levels", isOn: Binding(get: { levels != nil }, set: { on in
                            levels = on ? reply.levels : nil
                            send()
                        }))
                        if let n = levels {
                            Stepper(value: Binding(get: { n }, set: { levels = $0; send() }), in: 1...50) {
                                LabeledContent("Levels", value: String(n))
                            }
                        }
                        Toggle("Fixed range", isOn: Binding(get: { low != nil && high != nil }, set: { on in
                            if on, let d = reply.data, d.count == 2, let lo = d[0], let hi = d[1] {
                                low = lo; high = hi
                            } else {
                                low = nil; high = nil
                            }
                            send()
                        }))
                        if low != nil, high != nil {
                            NumberField(label: "From", value: low, min: nil, max: nil, step: 0) { low = $0; send() }
                            NumberField(label: "To", value: high, min: nil, max: nil, step: 0) { high = $0; send() }
                        }
                    }
                    Section {
                        Button("Lines only") { apply(fill: false); send() }
                        Button("Default") { apply(fill: true); send(reset: true) }
                    }
                    .tint(Color.primary)
                } else if let failure {
                    Text(failure).foregroundStyle(Color.secondary)
                } else {
                    ProgressView()
                }
            }
            .navigationTitle("Contour look")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
            }
            .task { await load() }
        }
    }

    /// A binding that sends the style when it changes.
    private func bind<T>(_ b: Binding<T>) -> Binding<T> {
        Binding(get: { b.wrappedValue }, set: { b.wrappedValue = $0; send() })
    }

    private func middle(_ r: ContourLookReply) -> Double? {
        guard let d = r.data, d.count == 2, let lo = d[0], let hi = d[1] else { return nil }
        return (lo + hi) / 2
    }

    private func apply(fill: Bool) {
        self.fill = fill
        lines = true
        labels = true
        scale = "sequential"
        reverse = false
        opacity = 1
        levels = nil
        low = nil
        high = nil
        centre = nil
    }

    private func read(_ style: JSONValue) {
        guard case .object(let o) = style else { return }
        func flag(_ k: String, _ d: Bool) -> Bool { if case .bool(let b) = o[k] { return b } else { return d } }
        func number(_ k: String) -> Double? { if case .number(let x) = o[k] { return x } else { return nil } }
        fill = flag("fill", true)
        lines = flag("lines", true)
        labels = flag("labels", true)
        scale = o["scale"]?.string ?? "sequential"
        reverse = flag("reverse", false)
        opacity = number("opacity") ?? 1
        levels = number("levels").map { Int($0) }
        low = number("min")
        high = number("max")
        centre = number("centre")
    }

    private func load() async {
        do {
            let r: ContourLookReply = try await Engine.call("contour_style", ["table": table, "report": report])
            read(r.style)
            reply = r
        } catch {
            failure = error.localizedDescription
        }
    }

    private func send(reset: Bool = false) {
        var style: [String: Any] = ["fill": fill, "lines": lines, "labels": labels, "scale": scale,
                                    "reverse": reverse, "opacity": opacity]
        if let levels { style["levels"] = levels }
        if let low, let high, high > low { style["min"] = low; style["max"] = high }
        if let centre, scale == "diverging" { style["centre"] = centre }
        let args: [String: Any] = ["table": table, "report": report, "style": reset ? NSNull() : style]
        Task {
            do {
                let _: SavedReportIndex = try await Engine.call("set_contour_style", args)
                failure = nil
                changed()
            } catch {
                failure = error.localizedDescription
            }
        }
    }
}
