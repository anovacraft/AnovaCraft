// The 3-D surface profiler: the fitted model's predicted response over two
// continuous factors (the others at the Response Explorer's settings),
// shaded by height with contour lines on the surface and a contour map on
// the floor, the current setting marked, and the observed rows when the
// report asks. One finger, held then dragged, turns it, two pinch to zoom; double-tap resets
// the view (the menu's Reset view too); tap an observed point
// to select its row. The engine sends the grid once; turning is drawn here.
// Under it: each factor's value (typed or picked; Reset settings returns
// to the starting settings), the grid divisions and contour levels, and
// whether contours show on the surface, on the floor and as grid lines.
// The share menu saves the drawing as a figure file in any format.

import SwiftUI

struct SurfaceData: Decodable {
    struct Factor: Decodable, Hashable { let index: Int; let name: String }
    struct Point: Decodable { let row: Int; let x: Double?; let y: Double?; let observed: Double?; let surface: Double? }
    /// One contour segment on a grid cell: level, then two points.
    struct Segment: Decodable {
        let a: [Double?]
        let b: [Double?]
        init(from decoder: Decoder) throws {
            var c = try decoder.unkeyedContainer()
            _ = try c.decode(Double?.self)
            a = try c.decode([Double?].self)
            b = try c.decode([Double?].self)
        }
    }
    struct FloorLine: Decodable {
        let points: [[Double?]]
        init(from decoder: Decoder) throws {
            var c = try decoder.unkeyedContainer()
            _ = try c.decode(Double?.self)
            points = try c.decode([[Double?]].self)
        }
    }

    let title: String
    let response: String
    let x: Int
    let y: Int
    let x_name: String
    let y_name: String
    let factors: [Factor]
    let xs: [Double]
    let ys: [Double]
    let z: [[Double?]]
    let z_range: [Double?]
    let levels: [Double]
    let cells: [[Segment]]
    let floor: [FloorLine]
    let current: [Double?]
    let points: [Point]
    let ramp: [[Double]]
    let selected: HexColor
    /// Every factor, as the explorer describes them.
    let all_factors: [ExplorerFactor]?
    /// The starting settings.
    let defaults: [Double]?
    let settings: [Double]?
    /// A contour and surface plot of data drawn as a wireframe.
    let wireframe: Bool?
    /// The angle a contour and surface plot of data keeps (none for models).
    let camera: Scatter3DData.Angle?
}

/// A light and a dark colour from `rrggbbaa` hex strings, as components.
struct HexColor: Decodable, Hashable {
    let light: [Double]
    let dark: [Double]

    init(from decoder: Decoder) throws {
        var c = try decoder.unkeyedContainer()
        light = Self.parse(try c.decode(String.self))
        dark = Self.parse(try c.decode(String.self))
    }

    func rgba(dark isDark: Bool) -> Pen.RGBA {
        let v = isDark ? dark : light
        return (v[0], v[1], v[2], v[3])
    }

    private static func parse(_ hex: String) -> [Double] {
        let v = UInt32(hex, radix: 16) ?? 0
        return [Double((v >> 24) & 0xff) / 255, Double((v >> 16) & 0xff) / 255,
                Double((v >> 8) & 0xff) / 255, Double(v & 0xff) / 255]
    }
}

/// What the surface shows besides the shaded mesh.
struct SurfaceLook: Equatable {
    var contours = true
    var floorMap = true
    var gridLines = false
}

private struct SurfaceReply: Decodable { let surface: SurfaceData? }

/// The view's direction, in degrees, and its zoom.
struct SurfaceCamera: Equatable {
    var azimuth: Double = -35
    var elevation: Double = 30
    /// Pinch zoom (1: the whole box in view).
    var zoom: Double = 1

    /// Screen `(right, up)` and depth (larger is nearer) of a point of the
    /// cube [−1, 1]³, as the desktop profiler projects it.
    func project(_ p: (Double, Double, Double)) -> (Double, Double, Double) {
        let a = azimuth * .pi / 180, e = elevation * .pi / 180
        let (sa, ca, se, ce) = (sin(a), cos(a), sin(e), cos(e))
        let right = p.0 * ca - p.1 * sa
        let away = p.0 * sa + p.1 * ca
        return (right, p.2 * ce + away * se, p.2 * se - away * ce)
    }
}

struct SurfaceSection: View {
    let table: String
    let report: Int
    let revision: Int
    /// The Response Explorer's factor settings (nil: the model's defaults).
    let settings: [Double]?
    @ObservedObject var rows: TableRows
    @Binding var camera: SurfaceCamera
    var immediate = false

    @State private var data: SurfaceData?
    @State private var failure: String?
    @State private var axes: [Int]?
    /// Values typed or picked here (until the explorer's settings change).
    @State private var own: [Double]?
    @State private var resolution = 24
    @State private var levels = 8
    @State private var look = SurfaceLook()
    @State private var placed = false
    @State private var saving: Task<Void, Never>?

    private struct Key: Equatable {
        let revision: Int
        let settings: [Double]?
        let axes: [Int]?
        let resolution: Int
        let levels: Int
    }

    private var shown: [Double]? { own ?? settings }

    var body: some View {
        Group {
            if let data {
                VStack(alignment: .leading, spacing: 10) {
                    HStack(alignment: .center, spacing: 4) {
                        prediction(data)
                        Spacer(minLength: 4)
                        FigureSaveMenu(name: data.title) { path in try await saveFigure(data, path) }
                    }
                    SurfaceCanvas(data: data, rows: rows, camera: $camera, immediate: immediate, look: look)
                    SurfaceKey(data: data)
                    // The picture above is the last one that worked.
                    if let failure { Text(failure).font(.footnote).foregroundStyle(.red) }
                    if data.factors.count > 2 { pickers(data) }
                    if !immediate { controls(data) }
                }
            } else if let failure {
                Text(failure).font(.footnote).foregroundStyle(Color.secondary)
            } else {
                ProgressView().frame(maxWidth: .infinity, minHeight: 200)
            }
        }
        .task(id: Key(revision: revision, settings: shown, axes: axes, resolution: resolution, levels: levels)) {
            await load()
        }
        .onChange(of: settings) { _ in own = nil }
        .onChange(of: camera) { angle in keep(angle) }
    }

    /// Each factor's value, then the display choices.
    private func controls(_ d: SurfaceData) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            if let factors = d.all_factors, let current = d.settings, current.count == factors.count {
                DisclosureGroup("Factor settings") {
                    VStack(alignment: .leading, spacing: 8) {
                        ForEach(factors.indices, id: \.self) { j in
                            FactorControl(factor: factors[j], setting: current[j]) { v in
                                var next = current
                                next[j] = v
                                own = next
                            }
                        }
                        Button("Reset settings") { own = d.defaults }
                            .font(.footnote)
                            .disabled(d.defaults == nil || d.defaults == current)
                    }
                    .padding(.top, 6)
                }
            }
            DisclosureGroup("Display") {
                VStack(alignment: .leading, spacing: 2) {
                    Stepper("Grid divisions: \(resolution)", value: $resolution, in: 8...40, step: 2)
                    Stepper("Contour levels: \(levels)", value: $levels, in: 0...20)
                    Toggle("Contours on surface", isOn: $look.contours)
                    Toggle("Contour map on floor", isOn: $look.floorMap)
                    Toggle("Grid lines", isOn: $look.gridLines)
                }
                .padding(.top, 6)
            }
        }
        .font(.footnote)
        .tint(Color.accentColor)
    }

    /// The drawing as on screen (light appearance), as a figure file.
    private func saveFigure(_ d: SurfaceData, _ path: String) async throws {
        let size = CGSize(width: SurfaceCanvas.width, height: SurfaceCanvas.height(immediate))
        var pen = RecordPen()
        SurfaceDrawing(data: d, camera: camera, size: size, look: look, dark: false,
                       selected: rows.selected, excluded: rows.excluded).draw(&pen)
        try await pen.recording.save(title: d.title, size: size, path: path)
    }

    /// Keep the angle with a contour and surface plot of data, once turning
    /// pauses.
    private func keep(_ angle: SurfaceCamera) {
        guard data?.camera != nil else { return }
        saving?.cancel()
        saving = Task {
            try? await Task.sleep(nanoseconds: 800_000_000)
            guard !Task.isCancelled else { return }
            let _: SavedReportIndex? = try? await Engine.call("set_view3d", ["table": table, "report": report,
                                                                              "turn": angle.azimuth, "tilt": angle.elevation])
        }
    }

    /// The predicted response at the marked setting.
    private func prediction(_ d: SurfaceData) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 6) {
            Text(d.response).font(.caption).foregroundStyle(Color.secondary)
            if d.current.count == 3, let z = d.current[2] {
                Text(ExplorerSection.format(z)).font(.subheadline.weight(.semibold).monospacedDigit())
            }
            if d.current.count == 3, let x = d.current[0], let y = d.current[1] {
                Text("at \(d.x_name) \(ExplorerSection.format(x)), \(d.y_name) \(ExplorerSection.format(y))")
                    .font(.caption.monospacedDigit())
                    .foregroundStyle(Color.secondary)
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)
            }
        }
        .accessibilityElement(children: .combine)
    }

    private func pickers(_ d: SurfaceData) -> some View {
        VStack(spacing: 2) {
            axisPicker("Across", d, current: d.x) { axes = [$0, $0 == d.y ? d.x : d.y] }
            axisPicker("Depth", d, current: d.y) { axes = [$0 == d.x ? d.y : d.x, $0] }
        }
        .font(.footnote)
    }

    /// One factor choice per line, so long names stay on one line.
    private func axisPicker(_ label: String, _ d: SurfaceData, current: Int, pick: @escaping (Int) -> Void) -> some View {
        HStack(spacing: 8) {
            Text(label).foregroundStyle(Color.secondary)
            Spacer(minLength: 8)
            Menu {
                Picker(label, selection: Binding(get: { current }, set: pick)) {
                    ForEach(d.factors, id: \.self) { Text($0.name).tag($0.index) }
                }
            } label: {
                HStack(spacing: 4) {
                    Text(d.factors.first { $0.index == current }?.name ?? "")
                        .lineLimit(1)
                        .truncationMode(.middle)
                    Icon(name: "chevron-down", size: 12)
                }
            }
            .accessibilityLabel("\(label) factor")
        }
        .frame(minHeight: 32)
    }

    private func load() async {
        var args: [String: Any] = ["table": table, "report": report]
        if let shown { args["settings"] = shown }
        if let axes { args["x"] = axes[0]; args["y"] = axes[1] }
        args["resolution"] = resolution
        args["levels"] = levels
        do {
            let reply: SurfaceReply = try await Engine.call("surface", args)
            if let s = reply.surface {
                data = s
                failure = nil
                if let a = s.camera, !placed {
                    placed = true
                    camera = SurfaceCamera(azimuth: a.turn, elevation: a.tilt, zoom: camera.zoom)
                }
            } else {
                failure = "The model needs two continuous factors."
            }
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// The shaded surface, drawn back to front.
private struct SurfaceCanvas: View {
    let data: SurfaceData
    @ObservedObject var rows: TableRows
    @Binding var camera: SurfaceCamera
    let immediate: Bool
    let look: SurfaceLook
    @Environment(\.colorScheme) private var scheme
    @State private var start: SurfaceCamera?
    @State private var pinchStart: Double?

    var body: some View {
        GeometryReader { g in
            let drawing = SurfaceDrawing(data: data, camera: camera, size: g.size, look: look, dark: scheme == .dark,
                                         selected: rows.selected, excluded: rows.excluded)
            Canvas { ctx, _ in
                var pen = CanvasPen(ctx: ctx)
                drawing.draw(&pen)
            }
                .contentShape(Rectangle())
                .gesture(SpatialTapGesture(count: 2).onEnded { _ in camera = SurfaceCamera() }
                    .exclusively(before: SpatialTapGesture().onEnded { e in tap(e.location, drawing.frame) }))
                // One finger held still, then dragged, turns it (a swipe
                // scrolls the page, as over the other plots); full screen
                // turns at once. Two fingers pinch to zoom.
                .modifier(PlotDrags(gesture: rotate, exclusive: immediate,
                                    onChange: turn, onEnd: { _, _ in start = nil }))
                .simultaneousGesture(pinch)
                .preference(key: PlotDragging.self, value: start != nil)
        }
        // A set height (a GeometryReader has none of its own inside the
        // page's scroll view, so the card would not grow to hold it).
        .frame(height: Self.height(immediate))
        .clipped()
        .accessibilityElement()
        .accessibilityLabel("\(data.response) over \(data.x_name) and \(data.y_name)")
        .accessibilityAdjustableAction { direction in
            camera.azimuth += direction == .increment ? 15 : -15
        }
    }

    /// The canvas's width inside a report card.
    static var width: CGFloat { UIScreen.main.bounds.width - 2 * (16 + 14) }

    static func height(_ immediate: Bool) -> CGFloat {
        immediate ? min(width / 0.9, 560) : width / 1.25
    }

    private var rotate: some Gesture {
        LongPressGesture(minimumDuration: immediate ? 0 : PlotDrags<DragGesture>.hold, maximumDistance: immediate ? 50 : 8)
            .sequenced(before: DragGesture(minimumDistance: immediate ? 3 : 0))
            .onChanged { value in
                if case .second(true, let d?) = value { turn(PlotDragValue(d)) }
            }
            .onEnded { _ in start = nil }
    }

    private func turn(_ d: PlotDragValue) {
        let base = start ?? camera
        if start == nil {
            start = camera
            // The same tap the plots give when a selection drag starts.
            UIImpactFeedbackGenerator(style: .light).impactOccurred()
        }
        // The surface follows the finger: drag right, the front turns right.
        camera.azimuth = base.azimuth + Double(d.translation.width) * 0.5
        camera.elevation = min(max(base.elevation + Double(d.translation.height) * 0.4, -10), 90)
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

    private func tap(_ at: CGPoint, _ f: SurfaceFrame) {
        var best: (Int, CGFloat)?
        for p in data.points {
            guard let x = p.x, let y = p.y, let o = p.observed, let s = f.screen(x, y, o) else { continue }
            let d = hypot(s.x - at.x, s.y - at.y)
            if d < 22, d < (best?.1 ?? .infinity) { best = (p.row, d) }
        }
        Task {
            if let best { await rows.select([best.0]) } else { await rows.clear() }
        }
    }
}

/// Where the surface's drawing goes: the screen, or a recording for a
/// figure file. Points are canvas points, y down.
protocol Pen {
    typealias RGBA = (Double, Double, Double, Double)
    mutating func fill(_ points: [CGPoint], _ c: RGBA)
    mutating func line(_ points: [CGPoint], _ c: RGBA, width: CGFloat, dash: Bool)
    mutating func circle(_ centre: CGPoint, _ r: CGFloat, fill: RGBA?, stroke: RGBA?, width: CGFloat)
    mutating func text(_ text: String, at: CGPoint, anchor: UnitPoint, size: CGFloat, bold: Bool, mono: Bool, _ c: RGBA)
    /// An axis name centred at `at`, over the data.
    mutating func axisName(_ text: String, at: CGPoint, size: CGFloat, _ c: RGBA)
}

struct CanvasPen: Pen {
    let ctx: GraphicsContext

    private func color(_ c: RGBA) -> Color { Color(.sRGB, red: c.0, green: c.1, blue: c.2, opacity: c.3) }

    func fill(_ points: [CGPoint], _ c: RGBA) {
        var p = Path()
        p.addLines(points)
        p.closeSubpath()
        ctx.fill(p, with: .color(color(c)))
        // Outlined in its own colour, so neighbouring tiles meet without seams.
        ctx.stroke(p, with: .color(color(c)), lineWidth: 0.35)
    }

    func line(_ points: [CGPoint], _ c: RGBA, width: CGFloat, dash: Bool) {
        var p = Path()
        p.addLines(points)
        ctx.stroke(p, with: .color(color(c)), style: StrokeStyle(lineWidth: width, lineCap: .round, dash: dash ? [3, 3] : []))
    }

    func circle(_ centre: CGPoint, _ r: CGFloat, fill: RGBA?, stroke: RGBA?, width: CGFloat) {
        let p = Path(ellipseIn: CGRect(x: centre.x - r, y: centre.y - r, width: 2 * r, height: 2 * r))
        if let fill { ctx.fill(p, with: .color(color(fill))) }
        if let stroke { ctx.stroke(p, with: .color(color(stroke)), lineWidth: width) }
    }

    func text(_ text: String, at: CGPoint, anchor: UnitPoint, size: CGFloat, bold: Bool, mono: Bool, _ c: RGBA) {
        var font = Font.system(size: size, weight: bold ? .medium : .regular)
        if mono { font = font.monospacedDigit() }
        ctx.draw(Text(text).font(font).foregroundColor(color(c)), at: at, anchor: anchor)
    }

    func axisName(_ text: String, at: CGPoint, size: CGFloat, _ c: RGBA) {
        ctx.drawAxisName(Text(text).font(.system(size: size, weight: .medium)).foregroundColor(color(c)), at: at)
    }
}

struct RecordPen: Pen {
    var recording = SceneRecording()

    mutating func fill(_ points: [CGPoint], _ c: RGBA) { recording.fill(points, c) }

    mutating func line(_ points: [CGPoint], _ c: RGBA, width: CGFloat, dash: Bool) {
        recording.line(points, c, width: Double(width), dashed: dash)
    }

    mutating func circle(_ centre: CGPoint, _ r: CGFloat, fill: RGBA?, stroke: RGBA?, width: CGFloat) {
        recording.circle(centre, r, fill: fill, stroke: stroke, width: Double(width))
    }

    mutating func text(_ text: String, at: CGPoint, anchor: UnitPoint, size: CGFloat, bold: Bool, mono: Bool, _ c: RGBA) {
        recording.text(text, at: at, anchor: anchor, size: Double(size), c, bold: bold)
    }

    mutating func axisName(_ text: String, at: CGPoint, size: CGFloat, _ c: RGBA) {
        recording.text(text, at: at, anchor: .center, size: Double(size), c, bold: true)
    }
}

/// The surface's drawing at one view, in either appearance.
struct SurfaceDrawing {
    let data: SurfaceData
    let frame: SurfaceFrame
    let look: SurfaceLook
    let dark: Bool
    let selected: Set<Int>
    let excluded: Set<Int>

    init(data: SurfaceData, camera: SurfaceCamera, size: CGSize, look: SurfaceLook, dark: Bool,
         selected: Set<Int>, excluded: Set<Int>) {
        self.data = data
        frame = SurfaceFrame(data: data, camera: camera, size: size)
        self.look = look
        self.dark = dark
        self.selected = selected
        self.excluded = excluded
    }

    private func ink(_ a: Double) -> Pen.RGBA { dark ? (1, 1, 1, a) : (0, 0, 0, a) }
    private var secondary: Pen.RGBA { dark ? (0.92, 0.92, 0.96, 0.6) : (0.24, 0.24, 0.26, 0.6) }
    private var background: Pen.RGBA { dark ? (0, 0, 0, 1) : (1, 1, 1, 1) }

    private func colour(_ z: Double, _ shade: Double) -> Pen.RGBA {
        let lo = data.z_range.first.flatMap { $0 } ?? 0, hi = data.z_range.last.flatMap { $0 } ?? 1
        let t = hi > lo ? min(max((z - lo) / (hi - lo), 0), 1) : 0.5
        // Between the ramp's stops, so neighbouring cells blend without steps.
        let at = t * Double(data.ramp.count - 1)
        let k = min(max(Int(at), 0), data.ramp.count - 1), k1 = min(k + 1, data.ramp.count - 1)
        let a = data.ramp[k], b = data.ramp[k1], w = at - Double(k)
        guard a.count >= 3, b.count >= 3 else { return (0.5, 0.5, 0.5, 1) }
        func mix(_ i: Int) -> Double { (a[i] + (b[i] - a[i]) * w) / 255 * shade }
        return (mix(0), mix(1), mix(2), 1)
    }

    func draw<P: Pen>(_ pen: inout P) {
        let f = frame
        // Floor and its contour map.
        let floorCorners = [(-1.0, -1.0), (1, -1), (1, 1), (-1, 1)].map { f.unit($0.0, $0.1, -1) }
        pen.fill(floorCorners, ink(dark ? 0.06 : 0.04))
        pen.line(floorCorners + [floorCorners[0]], ink(0.25), width: 0.8, dash: false)
        if look.floorMap {
            for line in data.floor {
                var run: [CGPoint] = []
                for q in line.points {
                    guard q.count >= 2, let x = q[0], let y = q[1], let s = f.screen(x, y, nil) else {
                        pen.line(run, ink(0.35), width: 0.7, dash: false)
                        run = []
                        continue
                    }
                    run.append(s)
                }
                pen.line(run, ink(0.35), width: 0.7, dash: false)
            }
        }
        // The box's back walls: vertical edges and top edges behind the surface.
        let corners = [(-1.0, -1.0), (1, -1), (1, 1), (-1, 1)]
        for (x, y) in corners where f.camera.project((x, y, 0)).2 < 0.05 {
            pen.line([f.unit(x, y, -1), f.unit(x, y, 1)], ink(0.22), width: 0.7, dash: false)
        }
        for k in 0..<4 {
            let a = corners[k], b = corners[(k + 1) % 4]
            guard f.camera.project(((a.0 + b.0) / 2, (a.1 + b.1) / 2, 0)).2 < 0.05 else { continue }
            pen.line([f.unit(a.0, a.1, 1), f.unit(b.0, b.1, 1)], ink(0.22), width: 0.7, dash: false)
        }
        let (zx, zy) = f.frontEdges().zCorner
        pen.line([f.unit(zx, zy, -1), f.unit(zx, zy, 1)], ink(0.22), width: 0.7, dash: false)
        let names = drawTicks(&pen)
        // The names go over the data, whichever way out is taken.
        defer { for n in names { for l in n.lines { pen.axisName(l.text, at: l.at, size: n.size, ink(1)) } } }
        // Cells, farthest first, each with its contour segments.
        let nx = data.xs.count, ny = data.ys.count
        guard nx > 1, ny > 1, data.z.count == ny else { return }
        var cells: [(Double, Int, Int)] = []
        for j in 0..<(ny - 1) {
            for i in 0..<(nx - 1) {
                guard let d = f.cellDepth(i, j) else { continue }
                cells.append((d, i, j))
            }
        }
        cells.sort { $0.0 < $1.0 }
        let light = f.camera.project((0.3, -0.4, 1))
        for (_, i, j) in cells {
            let corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            let pts = corners.compactMap { c -> (Double, Double, Double)? in
                guard let z = data.z[c.1][safe: c.0] ?? nil else { return nil }
                return (data.xs[c.0], data.ys[c.1], z)
            }
            guard pts.count == 4 else { continue }
            let poly = pts.compactMap { f.screen($0.0, $0.1, $0.2) }
            guard poly.count == 4 else { continue }
            let mean = pts.map(\.2).reduce(0, +) / 4
            let shade = 0.86 + 0.14 * abs(f.normalDot(pts, light))
            if data.wireframe == true {
                pen.line(poly + [poly[0]], colour(mean, 1), width: 0.8, dash: false)
            } else {
                pen.fill(poly, colour(mean, shade))
            }
            if look.gridLines && data.wireframe != true {
                pen.line(poly + [poly[0]], (0, 0, 0, 0.25), width: 0.5, dash: false)
            }
            let k = j * (nx - 1) + i
            if look.contours, k < data.cells.count {
                for s in data.cells[k] {
                    guard s.a.count == 3, s.b.count == 3,
                          let ax = s.a[0], let ay = s.a[1], let az = s.a[2],
                          let bx = s.b[0], let by = s.b[1], let bz = s.b[2],
                          let p = f.screen(ax, ay, az), let q = f.screen(bx, by, bz) else { continue }
                    pen.line([p, q], (0, 0, 0, 0.4), width: 0.9, dash: false)
                }
            }
        }
        // Current setting and observed rows.
        if data.current.count == 3, let x = data.current[0], let y = data.current[1], let z = data.current[2],
           let s = f.screen(x, y, z), let base = f.screen(x, y, nil) {
            pen.line([base, s], ink(0.6), width: 1, dash: true)
            pen.circle(s, 5, fill: ink(1), stroke: background, width: 1.5)
        }
        let selectedInk = data.selected.rgba(dark: dark)
        for p in data.points {
            guard let x = p.x, let y = p.y, let o = p.observed, let s = f.screen(x, y, o) else { continue }
            if let fitted = p.surface, let t = f.screen(x, y, fitted) {
                pen.line([s, t], ink(0.35), width: 0.7, dash: false)
            }
            let r: CGFloat = 3.2
            if excluded.contains(p.row) {
                pen.circle(s, r, fill: nil, stroke: ink(0.6), width: 1)
            } else {
                pen.circle(s, r, fill: ink(0.85), stroke: nil, width: 0)
            }
            if selected.contains(p.row) {
                pen.circle(s, r + 3, fill: nil, stroke: selectedInk, width: 2)
            }
        }
    }

    /// Tick values along the floor's front edges (x and y) and up a back
    /// corner (the response). Returns the axis names, placed.
    private func drawTicks<P: Pen>(_ pen: inout P) -> [AxisNamePlacer.Placed] {
        let f = frame
        let tickInk = secondary
        let edges = f.frontEdges()
        var names = AxisNamePlacer(canvas: f.size)
        // The floor names wait until every tick label has its place.
        var floor: [(name: String, at: CGPoint, d: CGVector)] = []
        func axis(_ lo: Double?, _ hi: Double?, target: Int) -> [(Double, Double, String)] {
            guard let lo, let hi, hi > lo else { return [] }
            let (ticks, step) = Ticks.nice(lo...hi, target: target)
            return ticks.map { (2 * ($0 - lo) / (hi - lo) - 1, $0, Ticks.label($0, step: step)) }
        }
        // Each label sits beyond its tick, on the far side from the box
        // (its anchor faces the axis), and the axis name beyond the labels.
        func outward(_ from: CGPoint, _ to: CGPoint) -> CGVector {
            let dx = to.x - from.x, dy = to.y - from.y, n = max(hypot(dx, dy), 0.001)
            return CGVector(dx: dx / n, dy: dy / n)
        }
        func anchor(_ d: CGVector) -> UnitPoint { UnitPoint(x: 0.5 - 0.5 * d.dx, y: 0.5 - 0.5 * d.dy) }
        func floorAxis(_ pen: inout P, ticks: [(Double, Double, String)], at: (Double) -> (Double, Double),
                       out: (Double) -> (Double, Double), skip: (Double) -> Bool, name: String) {
            var reach: CGFloat = 0
            var d = CGVector(dx: 0, dy: 1)
            for (t, _, label) in ticks where !skip(t) {
                let a = at(t), b = out(t)
                let p = f.unit(a.0, a.1, -1)
                d = outward(p, f.unit(b.0, b.1, -1))
                pen.line([p, CGPoint(x: p.x + d.dx * 4, y: p.y + d.dy * 4)], tickInk, width: 0.7, dash: false)
                let at = CGPoint(x: p.x + d.dx * 7, y: p.y + d.dy * 7)
                pen.text(label, at: at, anchor: anchor(d), size: 9.5, bold: false, mono: true, tickInk)
                names.tick(label, at: at, anchor: anchor(d), size: 9.5)
                // How far the label reaches along d.
                reach = max(reach, CGFloat(label.count) * 5.6 * abs(d.dx) + 12 * abs(d.dy))
            }
            let a = at(0), b = out(0)
            let p = f.unit(a.0, a.1, -1)
            d = outward(p, f.unit(b.0, b.1, -1))
            let gap = 7 + reach + 6
            floor.append((name, CGPoint(x: p.x + d.dx * gap, y: p.y + d.dy * gap), d))
        }
        // x runs along y = ySide; y along x = xSide; they meet at the front
        // corner, where the y axis leaves out its tick so the two don't meet.
        floorAxis(&pen, ticks: axis(data.xs.first, data.xs.last, target: 4),
                  at: { ($0, edges.ySide) }, out: { ($0, edges.ySide * 1.3) }, skip: { _ in false }, name: data.x_name)
        floorAxis(&pen, ticks: axis(data.ys.first, data.ys.last, target: 4),
                  at: { (edges.xSide, $0) }, out: { (edges.xSide * 1.3, $0) },
                  skip: { abs($0 - edges.ySide) < 0.15 }, name: data.y_name)
        let zr = data.z_range
        let (cx, cy) = edges.zCorner
        let left = f.unit(cx, cy, 0).x <= f.centre.x
        var upright = UprightLabels(from: f.unit(cx, cy, -1), to: f.unit(cx, cy, 1), size: 9.5)
        for (w, _, label) in axis(zr.first ?? nil, zr.last ?? nil, target: 4) {
            let p = f.unit(cx, cy, w)
            guard upright.fits(p.y) else { continue }
            pen.line([p, CGPoint(x: p.x + (left ? -4 : 4), y: p.y)], tickInk, width: 0.7, dash: false)
            let at = CGPoint(x: p.x + (left ? -6 : 6), y: p.y)
            pen.text(label, at: at, anchor: left ? .trailing : .leading, size: 9.5, bold: false, mono: true, tickInk)
            names.tick(label, at: at, anchor: left ? .trailing : .leading, size: 9.5)
        }
        let top = f.unit(cx, cy, 1)
        var placed = [names.place(data.response, at: CGPoint(x: top.x, y: top.y - 8), anchor: .bottom, down: false, share: 1)]
        for n in floor { placed.append(names.place(n.name, at: n.at, anchor: anchor(n.d), down: n.d.dy >= 0, share: 0.5)) }
        return placed
    }
}

/// The view's projection onto the canvas.
struct SurfaceFrame {
    let data: SurfaceData
    let camera: SurfaceCamera
    let size: CGSize
    let scale: CGFloat
    let centre: CGPoint

    init(data: SurfaceData, camera: SurfaceCamera, size: CGSize) {
        self.data = data
        self.camera = camera
        self.size = size
        // A fixed scale (the cube's bounding sphere) so turning never
        // resizes the drawing.
        // Room for the box turned any way, with its tick labels and names.
        scale = min(size.width / (2 * 2.0), size.height / (2 * 1.9)) * CGFloat(camera.zoom)
        centre = CGPoint(x: size.width / 2, y: size.height / 2 - 4)
    }

    private func norm(_ v: Double, _ lo: Double?, _ hi: Double?) -> Double {
        guard let lo, let hi, hi > lo else { return 0 }
        return 2 * (v - lo) / (hi - lo) - 1
    }

    func unit(_ x: Double, _ y: Double, _ z: Double) -> CGPoint {
        let p = camera.project((x, y, z))
        return CGPoint(x: centre.x + CGFloat(p.0) * scale, y: centre.y - CGFloat(p.1) * scale)
    }

    /// A data point on screen; `z` nil puts it on the floor.
    func screen(_ x: Double, _ y: Double, _ z: Double?) -> CGPoint? {
        let u = norm(x, data.xs.first, data.xs.last), v = norm(y, data.ys.first, data.ys.last)
        let lo = data.z_range.first ?? nil, hi = data.z_range.last ?? nil
        let w = z.map { norm($0, lo, hi) } ?? -1
        guard u.isFinite, v.isFinite, w.isFinite else { return nil }
        return unit(u, v, w)
    }

    func cellDepth(_ i: Int, _ j: Int) -> Double? {
        let lo = data.z_range.first ?? nil, hi = data.z_range.last ?? nil
        var sum = 0.0
        for (a, b) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
            guard let z = data.z[b][safe: a] ?? nil else { return nil }
            let p = (norm(data.xs[a], data.xs.first, data.xs.last), norm(data.ys[b], data.ys.first, data.ys.last), norm(z, lo, hi))
            sum += camera.project(p).2
        }
        return sum / 4
    }

    /// How squarely a cell faces the light (−1 to 1).
    func normalDot(_ pts: [(Double, Double, Double)], _ light: (Double, Double, Double)) -> Double {
        let lo = data.z_range.first ?? nil, hi = data.z_range.last ?? nil
        let q = pts.map { camera.project((norm($0.0, data.xs.first, data.xs.last), norm($0.1, data.ys.first, data.ys.last), norm($0.2, lo, hi))) }
        let u = (q[2].0 - q[0].0, q[2].1 - q[0].1, q[2].2 - q[0].2)
        let v = (q[3].0 - q[1].0, q[3].1 - q[1].1, q[3].2 - q[1].2)
        let n = (u.1 * v.2 - u.2 * v.1, u.2 * v.0 - u.0 * v.2, u.0 * v.1 - u.1 * v.0)
        let ln = sqrt(light.0 * light.0 + light.1 * light.1 + light.2 * light.2)
        let nn = sqrt(n.0 * n.0 + n.1 * n.1 + n.2 * n.2)
        guard ln > 0, nn > 0 else { return 1 }
        return (n.0 * light.0 + n.1 * light.1 + n.2 * light.2) / (ln * nn)
    }

    /// The sides of the floor nearest the viewer (for the x and y ticks:
    /// x runs along y = `ySide`, y along x = `xSide`) and the back corner
    /// whose upright carries the response ticks.
    func frontEdges() -> (ySide: Double, xSide: Double, zCorner: (Double, Double)) {
        let ySide: Double = camera.project((0, -1, -1)).2 >= camera.project((0, 1, -1)).2 ? -1 : 1
        let xSide: Double = camera.project((-1, 0, -1)).2 >= camera.project((1, 0, -1)).2 ? -1 : 1
        // Of the two corners beside the farthest, the one further left.
        let a = (-xSide, ySide), b = (xSide, -ySide)
        let corner = unit(a.0, a.1, 0).x <= unit(b.0, b.1, 0).x ? a : b
        return (ySide, xSide, corner)
    }
}

/// The colour key: the response's range as the surface's colour ramp, with
/// a mark and value at each contour level.
private struct SurfaceKey: View {
    let data: SurfaceData

    private func levelMarks(_ lo: Double?, _ hi: Double?) -> some View {
        GeometryReader { g in
            if let lo, let hi, hi > lo {
                let shown = data.levels.filter { $0 > lo && $0 < hi }
                // Label every level when they fit, else every other one.
                let every = CGFloat(shown.count) * 34 > g.size.width ? 2 : 1
                ForEach(Array(shown.enumerated()), id: \.offset) { k, v in
                    let x = CGFloat((v - lo) / (hi - lo)) * g.size.width
                    Rectangle().fill(Color.primary.opacity(0.7)).frame(width: 1, height: 12)
                        .position(x: x, y: 4)
                    if k % every == 0 {
                        Text(ExplorerSection.format(v)).font(.system(size: 9).monospacedDigit())
                            .foregroundStyle(Color.secondary)
                            .fixedSize()
                            .position(x: x, y: 17)
                    }
                }
            }
        }
    }

    var body: some View {
        let lo = data.z_range.first ?? nil, hi = data.z_range.last ?? nil
        HStack(spacing: 8) {
            Text(lo.map(ExplorerSection.format) ?? "").font(.caption2.monospacedDigit()).foregroundStyle(Color.secondary)
            LinearGradient(colors: data.ramp.map { c in
                c.count >= 3 ? Color(.sRGB, red: c[0] / 255, green: c[1] / 255, blue: c[2] / 255) : .gray
            }, startPoint: .leading, endPoint: .trailing)
            .frame(height: 8)
            .clipShape(Capsule())
            .overlay { levelMarks(lo, hi) }
            .padding(.bottom, 12)
            Text(hi.map(ExplorerSection.format) ?? "").font(.caption2.monospacedDigit()).foregroundStyle(Color.secondary)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityValue("Contour levels \(data.levels.map(ExplorerSection.format).joined(separator: ", "))")
        .accessibilityLabel("Colour key, \(data.response) from \(lo.map(ExplorerSection.format) ?? "") to \(hi.map(ExplorerSection.format) ?? "")")
    }
}
