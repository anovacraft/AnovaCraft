// Report plots drawn natively from the engine's chart data, with the
// desktop's gestures:
//
// - Each axis is a ruler: dragging near either end of it moves that limit
//   only (the grabbed value follows the finger), dragging elsewhere shifts
//   the whole axis. Plots never move when pinched or scrolled.
// - Dragging inside the plot draws a box and selects the rows in it;
//   tapping a point, bar or tree node selects its rows, and tapping empty
//   space clears the selection. Selection is shared with every view of the
//   table (TableRows), and selected rows are ringed on any group colour.
// - Double-tapping, or Reset view, fits the plot to its data again.
// - Dragging draws a box, or a freehand lasso when the plot menu's
//   Selection shape says so. Tapping a point also shows its row and values
//   (with the columns chosen for tapped points) until the next tap.
// - A plot with its own settings (Plot settings…) draws its ticks, grid
//   lines and number format as they say (`axes`).
//
// Inside a scrolling report a drag starts after a short press held still,
// so a swipe still scrolls the page; full screen, drags start at once.

import SwiftUI

/// A visible range on both axes (`nil` in the store: fitted to the data).
struct Viewport: Equatable {
    var x: ClosedRange<Double>
    var y: ClosedRange<Double>
}

// MARK: - Geometry

/// Where data units fall on screen.
struct PlotGeometry {
    let plot: CGRect
    let vx: ClosedRange<Double>
    let vy: ClosedRange<Double>

    func sx(_ x: Double) -> CGFloat {
        plot.minX + CGFloat((x - vx.lowerBound) / (vx.upperBound - vx.lowerBound)) * plot.width
    }

    func sy(_ y: Double) -> CGFloat {
        plot.maxY - CGFloat((y - vy.lowerBound) / (vy.upperBound - vy.lowerBound)) * plot.height
    }

    func dx(_ px: CGFloat) -> Double {
        vx.lowerBound + Double((px - plot.minX) / max(plot.width, 1)) * (vx.upperBound - vx.lowerBound)
    }

    func dy(_ py: CGFloat) -> Double {
        vy.lowerBound + Double((plot.maxY - py) / max(plot.height, 1)) * (vy.upperBound - vy.lowerBound)
    }

    func point(_ p: DataPoint) -> CGPoint? {
        guard let (x, y) = p.finite else { return nil }
        return CGPoint(x: sx(x), y: sy(y))
    }
}

// MARK: - Ticks

enum Ticks {
    /// About `target` ticks at 1, 2, 2.5 or 5 × 10ⁿ apart, and that step.
    static func nice(_ r: ClosedRange<Double>, target: Int, whole: Bool = false) -> (ticks: [Double], step: Double) {
        let span = r.upperBound - r.lowerBound
        guard span > 0, span.isFinite else { return ([r.lowerBound], 1) }
        let raw = span / Double(max(target, 1))
        let mag = pow(10, floor(log10(raw)))
        var step = 10 * mag
        for m in [1.0, 2.0, 2.5, 5.0, 10.0] where m * mag >= raw {
            step = m * mag
            break
        }
        if whole { step = max(1, step.rounded()) }
        var ticks: [Double] = []
        var v = (r.lowerBound / step).rounded(.up) * step
        while v <= r.upperBound + step * 1e-9, ticks.count < 50 {
            ticks.append(abs(v) < step * 1e-9 ? 0 : v)
            v += step
        }
        return (ticks, step)
    }

    static func label(_ v: Double, step: Double) -> String {
        let a = abs(v)
        if a != 0, a >= 1e7 || a < 1e-4 { return String(format: "%.3g", v) }
        let digits = max(0, Int(-floor(log10(step) + 1e-9)) + (abs(step / pow(10, floor(log10(step))) - 2.5) < 1e-6 ? 1 : 0))
        return String(format: "%.\(min(digits, 8))f", v).replacingOccurrences(of: "-", with: "−")
    }

    /// Ticks of a date-time axis (seconds since 1970) and their labels.
    static func time(_ r: ClosedRange<Double>, axis: TimeAxis, target: Int) -> [(Double, String)] {
        let span = r.upperBound - r.lowerBound
        guard span > 0 else { return [] }
        let day = 86400.0
        let steps: [Double] = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200, 10800, 21600, 43200,
                               day, 2 * day, 7 * day, 14 * day, 30.44 * day, 91.31 * day, 182.62 * day, 365.25 * day,
                               730.5 * day, 1826.25 * day, 3652.5 * day, 36525 * day]
        let raw = span / Double(max(target, 1))
        let step = steps.first { $0 >= raw } ?? raw
        let formatter = DateFormatter()
        formatter.timeZone = TimeZone(secondsFromGMT: axis.offset * 60)
        formatter.locale = Locale(identifier: "en_US_POSIX")
        switch axis.format {
        case "date": formatter.dateFormat = step >= 365 * day ? "yyyy" : step >= 28 * day ? "yyyy-MM" : "yyyy-MM-dd"
        case "datetime": formatter.dateFormat = step >= day ? "yyyy-MM-dd" : "MM-dd HH:mm"
        default: formatter.dateFormat = step >= 60 ? "HH:mm" : "HH:mm:ss"
        }
        var out: [(Double, String)] = []
        var v = (r.lowerBound / step).rounded(.up) * step
        while v <= r.upperBound, out.count < 40 {
            let label: String
            if axis.format == "duration" {
                let s = Int(v.rounded())
                label = String(format: "%@%d:%02d:%02d", s < 0 ? "−" : "", abs(s) / 3600, abs(s) / 60 % 60, abs(s) % 60)
            } else if axis.format == "time" {
                let f = DateFormatter()
                f.timeZone = TimeZone(secondsFromGMT: 0)
                f.dateFormat = formatter.dateFormat
                label = f.string(from: Date(timeIntervalSince1970: v))
            } else {
                label = formatter.string(from: Date(timeIntervalSince1970: v))
            }
            out.append((v, label))
            v += step
        }
        return out
    }
}

/// One axis's ticks for a view: positions and labels.
struct AxisTicks {
    let values: [(Double, String)]

    init(range: ClosedRange<Double>, labelled: [LabelledTick]?, time: TimeAxis?, flip: Bool, target: Int,
         style: ChartAxisStyle? = nil) {
        if let labelled {
            values = labelled.compactMap { t in t.at.map { ($0, t.label) } }.filter { range.contains($0.0) }
        } else if let time {
            values = Ticks.time(range, axis: time, target: target)
        } else {
            var (ticks, step) = Ticks.nice(range, target: target)
            // One label alone gives no scale: a finer step until two fit.
            var finer = target
            while ticks.count < 2, finer < target + 6, range.upperBound > range.lowerBound {
                finer += 1
                (ticks, step) = Ticks.nice(range, target: finer)
            }
            if let every = style?.step, every > 0,
               (range.upperBound - range.lowerBound) / every <= 200 {
                step = every
                ticks = []
                var v = (range.lowerBound / every).rounded(.up) * every
                while v <= range.upperBound + every * 1e-9 {
                    ticks.append(abs(v) < every * 1e-9 ? 0 : v)
                    v += every
                }
            }
            var out = ticks.map { t in
                let v = flip ? -t : t
                return (t, style.map { $0.label(v, step: step) } ?? Ticks.label(v, step: step))
            }
            // Labels typed for ticks on the desktop: a tick there carries
            // it, else one is added.
            for c in style?.custom ?? [] {
                let at = flip ? -c.value : c.value
                guard range.contains(at) else { continue }
                let near = max(abs(step) * 1e-9, 1e-12)
                if let i = out.firstIndex(where: { abs($0.0 - at) <= near }) {
                    out[i].1 = c.label
                } else {
                    out.append((at, c.label))
                }
            }
            values = out.sorted { $0.0 < $1.0 }
        }
    }
}

/// A tick label typed for a value.
struct CustomAxisTick: Decodable, Hashable {
    let value: Double
    let label: String

    init(from decoder: Decoder) throws {
        var c = try decoder.unkeyedContainer()
        value = try c.decode(Double.self)
        label = try c.decode(String.self)
    }
}

/// How a plot with its own settings draws one axis: tick spacing (nil:
/// automatic), grid lines, whether ticks are labelled and their format.
struct ChartAxisStyle: Decodable, Hashable {
    let step: Double?
    /// "major", "major-and-minor" or "none".
    let grid: String
    let tick_labels: Bool
    /// "auto", "decimals", "percent" or "scientific".
    let format: String
    let digits: Int
    /// Tick labels typed for values.
    let custom: [CustomAxisTick]?

    func label(_ v: Double, step: Double) -> String {
        let d = min(max(digits, 0), 10)
        let text: String
        switch format {
        case "decimals": text = String(format: "%.\(d)f", v)
        case "percent": text = String(format: "%.\(d)f%%", v * 100)
        case "scientific":
            text = String(format: "%.\(d)e", v)
                .replacingOccurrences(of: "e+0", with: "e").replacingOccurrences(of: "e-0", with: "e-")
                .replacingOccurrences(of: "e+", with: "e")
        default: return Ticks.label(v, step: step)
        }
        return text.replacingOccurrences(of: "-", with: "−")
    }
}

struct ChartAxes: Decodable, Hashable {
    let x: ChartAxisStyle
    let y: ChartAxisStyle
}

// MARK: - Drawing

/// Draws one panel's marks and axes into a canvas.
struct PanelPainter {
    let panel: PanelData
    let geo: PlotGeometry
    let scheme: ColorScheme
    let image: UIImage?
    /// Points per data unit of a bare panel's labels (diagrams are laid out
    /// in points).
    var labelScale: CGFloat = 1
    /// The widest a label may be, in points (a tree's node boxes); longer
    /// labels are set smaller to fit.
    var labelWidth: CGFloat?
    /// The plot's own tick, grid and label settings.
    var axes: ChartAxes?

    static let tickSize: CGFloat = 10.5
    static let tickFont = Font.system(size: tickSize).monospacedDigit()

    /// An axis title of a side `length` long, centred on the plot at
    /// `middle` unless that runs over an end.
    private static func title(_ text: String, length: CGFloat, middle: CGFloat) -> (text: String, font: Font, at: CGFloat) {
        let set = LabelFit.fit(text, width: length - 4, size: 12, least: 9, most: 1, bold: true)
        let line = set.lines.first ?? ""
        let half = LabelFit.width(line, size: set.size, bold: true) / 2 + 2
        return (line, .system(size: set.size, weight: .medium), min(max(middle, half), max(length - half, half)))
    }

    func drawChrome(_ ctx: inout GraphicsContext, xTicks: AxisTicks, yTicks: AxisTicks, size: CGSize) {
        guard !panel.bare else { return }
        let canvas = Path(roundedRect: geo.plot, cornerRadius: 6)
        ctx.fill(canvas, with: .color(Color.primary.opacity(scheme == .dark ? 0.06 : 0.035)))
        // Horizontal major rules only, behind the data (unless the plot's
        // settings say otherwise).
        if axes?.x.grid ?? "none" != "none" {
            for (v, _) in xTicks.values {
                let x = geo.sx(v)
                guard x >= geo.plot.minX - 0.5, x <= geo.plot.maxX + 0.5 else { continue }
                var rule = Path()
                rule.move(to: CGPoint(x: x, y: geo.plot.minY))
                rule.addLine(to: CGPoint(x: x, y: geo.plot.maxY))
                ctx.stroke(rule, with: .color(Color.primary.opacity(0.09)), lineWidth: 0.8)
            }
        }
        if !(panel.y_ticks?.isEmpty ?? false), axes?.y.grid ?? "major" != "none" {
            for (v, _) in yTicks.values {
                let y = geo.sy(v)
                guard y >= geo.plot.minY - 0.5, y <= geo.plot.maxY + 0.5 else { continue }
                var rule = Path()
                rule.move(to: CGPoint(x: geo.plot.minX, y: y))
                rule.addLine(to: CGPoint(x: geo.plot.maxX, y: y))
                ctx.stroke(rule, with: .color(Color.primary.opacity(0.09)), lineWidth: 0.8)
            }
        }
        let ink = Color.secondary
        let shown = axes?.y.tick_labels == false ? [] : yTicks.values.map { (y: geo.sy($0.0), label: $0.1) }
            .filter { $0.y >= geo.plot.minY - 1 && $0.y <= geo.plot.maxY + 1 }
        // Names too wide for the margin take a second line where the rows
        // leave room for it, else smaller type.
        let room = geo.plot.minX - 5 - (panel.y_title.isEmpty ? 1 : 17)
        let heights = shown.map(\.y).sorted()
        let apart = zip(heights.dropFirst(), heights).map { $0 - $1 }.min() ?? geo.plot.height
        let most = apart >= 2 * LabelFit.lineHeight(Self.tickSize) + 2 ? 2 : 1
        for (y, label) in shown {
            let set = LabelFit.fit(label, width: room, size: Self.tickSize, least: 8, most: most)
            let line = LabelFit.lineHeight(set.size)
            for (i, text) in set.lines.enumerated() {
                let dy = (CGFloat(i) - CGFloat(set.lines.count - 1) / 2) * line
                ctx.draw(Text(text).font(.system(size: set.size).monospacedDigit()).foregroundColor(ink),
                         at: CGPoint(x: geo.plot.minX - 5, y: y + dy), anchor: .trailing)
            }
        }
        // Labels far enough apart not to collide.
        var lastRight = -CGFloat.infinity
        for (v, label) in xTicks.values where axes?.x.tick_labels ?? true {
            let x = geo.sx(v)
            guard x >= geo.plot.minX - 1, x <= geo.plot.maxX + 1 else { continue }
            let width = CGFloat(label.count) * 6.2
            guard x - width / 2 > lastRight + 4 else { continue }
            lastRight = x + width / 2
            ctx.draw(Text(label).font(Self.tickFont).foregroundColor(ink),
                     at: CGPoint(x: x, y: geo.plot.maxY + 4), anchor: .top)
        }
        if !panel.x_title.isEmpty {
            let t = Self.title(panel.x_title, length: size.width, middle: geo.plot.midX)
            ctx.draw(Text(t.text).font(t.font).foregroundColor(.primary),
                     at: CGPoint(x: t.at, y: size.height - 2), anchor: .bottom)
        }
        if !panel.y_title.isEmpty {
            var layer = ctx
            let t = Self.title(panel.y_title, length: size.height, middle: geo.plot.midY)
            layer.translateBy(x: 8, y: t.at)
            layer.rotate(by: .degrees(-90))
            layer.draw(Text(t.text).font(t.font).foregroundColor(.primary), at: .zero, anchor: .center)
        }
    }

    func drawMarks(_ ctx: inout GraphicsContext) {
        var inner = ctx
        if !panel.bare {
            inner.clip(to: Path(roundedRect: geo.plot.insetBy(dx: -2, dy: -2), cornerRadius: 6))
        }
        if let image, let img = panel.image, img.x.count == 2, img.y.count == 2,
           let x0 = img.x[0], let x1 = img.x[1], let y0 = img.y[0], let y1 = img.y[1] {
            let rect = CGRect(x: geo.sx(x0), y: geo.sy(y1), width: geo.sx(x1) - geo.sx(x0), height: geo.sy(y0) - geo.sy(y1))
            inner.draw(Image(uiImage: image).interpolation(.none), in: rect)
        }
        for mark in panel.marks {
            draw(mark, &inner)
        }
        for label in panel.labels {
            guard let p = geo.point(label.at) else { continue }
            let anchor = UnitPoint(x: label.align, y: 1 - label.valign)
            var size = CGFloat(label.size) * labelScale * 1.15
            let text = { (size: CGFloat) in
                Text(label.text)
                    .font(.system(size: size, weight: label.bold ? .semibold : .regular))
                    .foregroundColor(label.c.resolve(scheme))
            }
            var resolved = inner.resolve(text(size))
            if let limit = labelWidth {
                let width = resolved.measure(in: CGSize(width: CGFloat.infinity, height: .infinity)).width
                if width > limit {
                    size = max(size * limit / width, 5)
                    resolved = inner.resolve(text(size))
                }
            }
            inner.draw(resolved, at: p, anchor: anchor)
        }
    }

    private func path(_ points: [DataPoint]) -> Path {
        var p = Path()
        var pen = false
        for d in points {
            guard let s = geo.point(d) else { pen = false; continue }
            if pen { p.addLine(to: s) } else { p.move(to: s); pen = true }
        }
        return p
    }

    static func marker(_ shape: MarkerShape, at c: CGPoint, r: CGFloat) -> (Path, Bool) {
        var p = Path()
        switch shape {
        case .circle: p.addEllipse(in: CGRect(x: c.x - r, y: c.y - r, width: 2 * r, height: 2 * r)); return (p, true)
        case .square: p.addRect(CGRect(x: c.x - r * 0.9, y: c.y - r * 0.9, width: 1.8 * r, height: 1.8 * r)); return (p, true)
        case .diamond:
            p.addLines([CGPoint(x: c.x, y: c.y - r * 1.25), CGPoint(x: c.x + r * 1.25, y: c.y),
                        CGPoint(x: c.x, y: c.y + r * 1.25), CGPoint(x: c.x - r * 1.25, y: c.y)])
            p.closeSubpath(); return (p, true)
        case .up:
            p.addLines([CGPoint(x: c.x, y: c.y - r * 1.2), CGPoint(x: c.x + r * 1.1, y: c.y + r * 0.8), CGPoint(x: c.x - r * 1.1, y: c.y + r * 0.8)])
            p.closeSubpath(); return (p, true)
        case .down:
            p.addLines([CGPoint(x: c.x, y: c.y + r * 1.2), CGPoint(x: c.x + r * 1.1, y: c.y - r * 0.8), CGPoint(x: c.x - r * 1.1, y: c.y - r * 0.8)])
            p.closeSubpath(); return (p, true)
        case .plus:
            p.move(to: CGPoint(x: c.x - r, y: c.y)); p.addLine(to: CGPoint(x: c.x + r, y: c.y))
            p.move(to: CGPoint(x: c.x, y: c.y - r)); p.addLine(to: CGPoint(x: c.x, y: c.y + r)); return (p, false)
        case .cross:
            p.move(to: CGPoint(x: c.x - r, y: c.y - r)); p.addLine(to: CGPoint(x: c.x + r, y: c.y + r))
            p.move(to: CGPoint(x: c.x - r, y: c.y + r)); p.addLine(to: CGPoint(x: c.x + r, y: c.y - r)); return (p, false)
        case .asterisk:
            for a in stride(from: 0.0, to: Double.pi, by: Double.pi / 3) {
                let d = CGPoint(x: CGFloat(cos(a)) * r, y: CGFloat(sin(a)) * r)
                p.move(to: CGPoint(x: c.x - d.x, y: c.y - d.y)); p.addLine(to: CGPoint(x: c.x + d.x, y: c.y + d.y))
            }
            return (p, false)
        }
    }

    private func draw(_ mark: ChartMark, _ ctx: inout GraphicsContext) {
        switch mark {
        case let .points(points, color, shape, radius, filled):
            let c = color.resolve(scheme)
            for d in points {
                guard let s = geo.point(d) else { continue }
                let (p, fills) = Self.marker(shape, at: s, r: radius)
                if fills && filled {
                    if scheme == .dark {
                        let halo = Self.marker(shape, at: s, r: radius + 1.6).0
                        ctx.fill(halo, with: .color(c.opacity(0.22)))
                    }
                    ctx.fill(p, with: .color(c))
                } else {
                    ctx.stroke(p, with: .color(c), lineWidth: 1.3)
                }
            }
        case let .line(points, color, width, dash):
            ctx.stroke(path(points), with: .color(color.resolve(scheme)),
                       style: StrokeStyle(lineWidth: width, lineCap: .round, lineJoin: .round, dash: dash.pattern(width: width)))
        case let .band(lower, upper, color):
            var p = Path()
            let pts = (lower + upper.reversed()).compactMap(geo.point)
            if let first = pts.first {
                p.move(to: first)
                pts.dropFirst().forEach { p.addLine(to: $0) }
                p.closeSubpath()
                ctx.fill(p, with: .color(color.resolve(scheme)))
            }
        case let .polygon(points, fill, stroke):
            var p = path(points)
            p.closeSubpath()
            ctx.fill(p, with: .color(fill.resolve(scheme)))
            ctx.stroke(p, with: .color(stroke.resolve(scheme)), lineWidth: 1)
        case let .area(rings, color):
            var p = Path()
            for ring in rings {
                var r = path(ring)
                r.closeSubpath()
                p.addPath(r)
            }
            ctx.fill(p, with: .color(color.resolve(scheme)), style: FillStyle(eoFill: true))
        case let .segments(segments, color, width):
            var p = Path()
            for s in segments where s.count == 2 {
                guard let a = geo.point(s[0]), let b = geo.point(s[1]) else { continue }
                p.move(to: a)
                p.addLine(to: b)
            }
            ctx.stroke(p, with: .color(color.resolve(scheme)), lineWidth: width)
        case let .arrow(from, to, color, width):
            guard let a = geo.point(from), let b = geo.point(to) else { return }
            var p = Path()
            p.move(to: a)
            p.addLine(to: b)
            let angle = atan2(b.y - a.y, b.x - a.x)
            for side in [-0.45, 0.45] {
                p.move(to: b)
                p.addLine(to: CGPoint(x: b.x - 8 * cos(angle + side), y: b.y - 8 * sin(angle + side)))
            }
            ctx.stroke(p, with: .color(color.resolve(scheme)), lineWidth: width)
        case let .rule(at, vertical, color, width, dash, label):
            guard let at, at.isFinite else { return }
            var p = Path()
            let c = color.resolve(scheme)
            if vertical {
                let x = geo.sx(at)
                p.move(to: CGPoint(x: x, y: geo.plot.minY)); p.addLine(to: CGPoint(x: x, y: geo.plot.maxY))
                if !label.isEmpty {
                    ctx.draw(Text(label).font(.system(size: 10)).foregroundColor(c), at: CGPoint(x: x + 3, y: geo.plot.minY + 3), anchor: .topLeading)
                }
            } else {
                let y = geo.sy(at)
                p.move(to: CGPoint(x: geo.plot.minX, y: y)); p.addLine(to: CGPoint(x: geo.plot.maxX, y: y))
                if !label.isEmpty {
                    ctx.draw(Text(label).font(.system(size: 10)).foregroundColor(c), at: CGPoint(x: geo.plot.maxX - 3, y: y - 2), anchor: .bottomTrailing)
                }
            }
            if width > 0 {
                ctx.stroke(p, with: .color(c), style: StrokeStyle(lineWidth: width, dash: dash.pattern(width: width)))
            }
        case let .span(from, to, vertical, color):
            guard let from, let to else { return }
            let rect = vertical
                ? CGRect(x: min(geo.sx(from), geo.sx(to)), y: geo.plot.minY, width: abs(geo.sx(to) - geo.sx(from)), height: geo.plot.height)
                : CGRect(x: geo.plot.minX, y: min(geo.sy(from), geo.sy(to)), width: geo.plot.width, height: abs(geo.sy(to) - geo.sy(from)))
            ctx.fill(Path(rect), with: .color(color.resolve(scheme)))
        case let .text(at, text, color, anchor):
            guard let p = geo.point(at) else { return }
            let t = Text(text).font(.system(size: 10)).foregroundColor(color.resolve(scheme))
            switch anchor {
            case "end": ctx.draw(t, at: CGPoint(x: p.x - 2, y: p.y - 2), anchor: .bottomTrailing)
            case "start": ctx.draw(t, at: CGPoint(x: p.x + 4, y: p.y), anchor: .leading)
            case "above": ctx.draw(t, at: CGPoint(x: p.x, y: p.y - 4), anchor: .bottom)
            default: ctx.draw(t, at: p, anchor: .center)
            }
        case .unknown:
            break
        }
    }
}

// MARK: - One panel

/// A panel with axes, the selected rows ringed, and the plot gestures.
struct PanelView: View {
    let panel: PanelData
    let targets: ChartTargets
    let form: String
    let selectedColor: ChartColor?
    @ObservedObject var rows: TableRows
    @Binding var viewport: Viewport?
    /// Drags start at once (full screen) rather than after a short press.
    var immediate = false
    /// Double-tapping a tree node with branches hides or shows them.
    var toggleNode: ((Int) -> Void)?
    /// The plot's own tick, grid and label settings.
    var axes: ChartAxes?

    @Environment(\.colorScheme) private var scheme
    @AppStorage(PlotSelectionShape.storageKey) private var selectionShape = PlotSelectionShape.box.rawValue
    @State private var image: UIImage?
    @State private var drag: DragKind?
    @State private var box: CGRect?
    @State private var lasso: [CGPoint] = []
    @State private var readout: PointReadout?

    private enum DragKind {
        case box(CGPoint)
        case lasso
        case ruler(horizontal: Bool, end: Int, start: Viewport, grabbed: Double)
    }

    private var view: Viewport { viewport ?? Viewport(x: panel.xRange, y: panel.yRange) }

    /// Points per data unit for bare panels (laid out in points): a little
    /// larger than the page, so their small print reads on a phone.
    private static let bareScale: CGFloat = 1.15

    var body: some View {
        Group {
            if panel.bare {
                bare
            } else {
                GeometryReader { geo in
                    plot(size: geo.size)
                }
                .frame(height: plotHeight)
            }
        }
        .task(id: panel.image?.png) { image = panel.decodedImage }
    }

    private var plotHeight: CGFloat {
        let w = UIScreen.main.bounds.width - 40
        return min(max(w * 0.74, 230), immediate ? 560 : 420)
    }

    // A diagram (tree, cause-and-effect) at its own size, scrolling sideways
    // when wider than the card.
    private var bare: some View {
        let w = CGFloat(panel.xRange.upperBound - panel.xRange.lowerBound) * Self.bareScale
        let h = CGFloat(panel.yRange.upperBound - panel.yRange.lowerBound) * Self.bareScale
        let size = CGSize(width: w + 8, height: h + 8)
        let geo = PlotGeometry(plot: CGRect(x: 4, y: 4, width: w, height: h), vx: panel.xRange, vy: panel.yRange)
        // A tree opens with its root (the first label) in view.
        let root = form == "tree" ? panel.labels.first.flatMap { geo.point($0.at)?.x } : nil
        return ScrollViewReader { proxy in
            ScrollView(.horizontal, showsIndicators: true) {
                VStack(alignment: .leading, spacing: 0) {
                    if let root {
                        // A marker laid out in the content at the root, for
                        // scrollTo (ids inside overlays are not found).
                        HStack(spacing: 0) {
                            Color.clear.frame(width: max(root - 0.5, 0), height: 0)
                            Color.clear.frame(width: 1, height: 0).id("root")
                        }
                    }
                    Canvas { ctx, _ in
                        var painter = PanelPainter(panel: panel, geo: geo, scheme: scheme, image: image)
                        painter.labelScale = Self.bareScale
                        if form == "tree" { painter.labelWidth = (Self.treeBoxWidth - 8) * Self.bareScale }
                        painter.drawMarks(&ctx)
                        drawSelection(&ctx, geo: geo)
                    }
                    .frame(width: size.width, height: size.height)
                    .contentShape(Rectangle())
                    .gesture(taps(geo))
                }
            }
            // After the card has laid out (scrolling at once does nothing).
            .task(id: root) {
                guard root != nil else { return }
                for delay in [150, 450] as [UInt64] {
                    try? await Task.sleep(nanoseconds: delay * 1_000_000)
                    proxy.scrollTo("root", anchor: .center)
                }
            }
        }
    }

    /// A tree node box's width in page points (`TREE_BOX` in the engine).
    private static let treeBoxWidth: CGFloat = 138

    private func margins(_ size: CGSize, _ yTicks: AxisTicks) -> CGRect {
        let widest = axes?.y.tick_labels == false ? 0 : yTicks.values.map { LabelFit.width($0.1, size: PanelPainter.tickSize) }.max() ?? 0
        // Names of categories may take up to a third of the card.
        let cap = panel.y_ticks == nil ? 96 : max(96, size.width / 3)
        let left = (panel.y_title.isEmpty ? 4 : 20) + min(widest, cap) + 7
        let bottom: CGFloat = (panel.x_title.isEmpty ? 4 : 20) + 18
        return CGRect(x: left, y: 8, width: max(size.width - left - 10, 40), height: max(size.height - bottom - 8, 40))
    }

    private func geometry(_ size: CGSize) -> (PlotGeometry, AxisTicks, AxisTicks) {
        let v = view
        let probe = AxisTicks(range: v.y, labelled: panel.y_ticks, time: panel.y_time, flip: panel.flip_y, target: 5,
                              style: axes?.y)
        let rect = margins(size, probe)
        let geo = PlotGeometry(plot: rect, vx: v.x, vy: v.y)
        let xTicks = AxisTicks(range: v.x, labelled: panel.x_ticks, time: panel.x_time, flip: false,
                               target: max(2, Int(rect.width / 70)), style: axes?.x)
        let yTicks = AxisTicks(range: v.y, labelled: panel.y_ticks, time: panel.y_time, flip: panel.flip_y,
                               target: max(2, Int(rect.height / 48)), style: axes?.y)
        return (geo, xTicks, yTicks)
    }

    private func plot(size: CGSize) -> some View {
        let (geo, xTicks, yTicks) = geometry(size)
        return Canvas { ctx, size in
            var painter = PanelPainter(panel: panel, geo: geo, scheme: scheme, image: image)
            painter.axes = axes
            painter.drawChrome(&ctx, xTicks: xTicks, yTicks: yTicks, size: size)
            painter.drawMarks(&ctx)
            var clipped = ctx
            clipped.clip(to: Path(roundedRect: geo.plot.insetBy(dx: -8, dy: -8), cornerRadius: 6))
            drawSelection(&clipped, geo: geo)
            if let box {
                let p = Path(box)
                ctx.fill(p, with: .color(selected.opacity(0.10)))
                ctx.stroke(p, with: .color(selected), style: StrokeStyle(lineWidth: 1, dash: [4, 3]))
            }
            if lasso.count > 1 {
                var p = Path()
                p.addLines(lasso)
                p.closeSubpath()
                ctx.fill(p, with: .color(selected.opacity(0.10)))
                ctx.stroke(p, with: .color(selected), style: StrokeStyle(lineWidth: 1, dash: [4, 3]))
            }
            if let readout, let x = readout.x, let y = readout.y {
                let c = CGPoint(x: geo.sx(x), y: geo.sy(y))
                ctx.stroke(Path(ellipseIn: CGRect(x: c.x - 8, y: c.y - 8, width: 16, height: 16)),
                           with: .color(Color.primary.opacity(0.6)), lineWidth: 1)
            }
        }
        .overlay(alignment: .topLeading) {
            if let readout {
                ReadoutCard(readout: readout)
                    .padding(.leading, geo.plot.minX + 4)
                    .padding(.top, geo.plot.minY + 4)
                    .onTapGesture { self.readout = nil }
            }
        }
        .contentShape(Rectangle())
        .modifier(PlotDrags(gesture: drags(geo), exclusive: immediate,
                            onChange: { dragChanged($0, geo: geo) },
                            onEnd: { value, done in
                                if done { dragEnded(value, geo: geo) } else { cancelDrag() }
                            }))
        .simultaneousGesture(taps(geo))
        .preference(key: PlotDragging.self, value: drag != nil)
        .accessibilityElement()
        .accessibilityLabel(accessibilityText)
        .accessibilityAction(named: "Reset view") { viewport = nil }
    }

    private var accessibilityText: String {
        var parts: [String] = []
        if !panel.y_title.isEmpty { parts.append(panel.y_title) }
        if !panel.x_title.isEmpty { parts.append("by \(panel.x_title)") }
        let n = targets.points.filter { $0.rows.contains(where: rows.selected.contains) }.count
        if n > 0 { parts.append("\(n) selected") }
        return parts.joined(separator: " ")
    }

    private var selected: Color {
        selectedColor?.resolve(scheme) ?? Color(red: 0.92, green: 0.45, blue: 0.08)
    }

    // MARK: selection

    private func drawSelection(_ ctx: inout GraphicsContext, geo: PlotGeometry) {
        let chosen = rows.selected
        guard !chosen.isEmpty else { return }
        let ring = selected
        for t in targets.points where t.rows.contains(where: chosen.contains) {
            guard let x = t.x, let y = t.y else { continue }
            let c = CGPoint(x: geo.sx(x), y: geo.sy(y))
            ctx.stroke(Path(ellipseIn: CGRect(x: c.x - 6, y: c.y - 6, width: 12, height: 12)), with: .color(ring), lineWidth: 2)
        }
        for b in targets.boxes {
            guard let x0 = b.x0, let x1 = b.x1, let y0 = b.y0, let y1 = b.y1, !b.rows.isEmpty else { continue }
            let k = b.rows.filter(chosen.contains).count
            guard k > 0 else { continue }
            let rect = CGRect(x: geo.sx(x0), y: geo.sy(y1), width: geo.sx(x1) - geo.sx(x0), height: geo.sy(y0) - geo.sy(y1))
            if form == "tree" {
                ctx.stroke(Path(roundedRect: rect.insetBy(dx: -2, dy: -2), cornerRadius: 3), with: .color(ring),
                           lineWidth: k == b.rows.count ? 2.5 : 1.2)
            } else {
                // The selected share of a bar, filled from its base.
                let h = rect.height * CGFloat(k) / CGFloat(b.rows.count)
                let part = CGRect(x: rect.minX, y: rect.maxY - h, width: rect.width, height: h)
                ctx.fill(Path(part), with: .color(ring.opacity(0.55)))
            }
        }
    }

    /// The rows drawn at a screen point: the nearest point within reach,
    /// else the bar or node under it.
    private func hit(_ at: CGPoint, geo: PlotGeometry) -> [Int]? {
        var best: (CGFloat, [Int])?
        for t in targets.points {
            guard let x = t.x, let y = t.y else { continue }
            let d = hypot(geo.sx(x) - at.x, geo.sy(y) - at.y)
            if d < 18, d < (best?.0 ?? .infinity) { best = (d, t.rows) }
        }
        if let best { return best.1 }
        for b in targets.boxes {
            guard let x0 = b.x0, let x1 = b.x1, let y0 = b.y0, let y1 = b.y1 else { continue }
            let rect = CGRect(x: geo.sx(x0), y: geo.sy(y1), width: geo.sx(x1) - geo.sx(x0), height: geo.sy(y0) - geo.sy(y1))
            if rect.insetBy(dx: -3, dy: -3).contains(at) { return b.rows }
        }
        return nil
    }

    private func node(_ at: CGPoint, geo: PlotGeometry) -> Int? {
        targets.boxes.first { b in
            guard let x0 = b.x0, let x1 = b.x1, let y0 = b.y0, let y1 = b.y1, b.branches == true else { return false }
            return CGRect(x: geo.sx(x0), y: geo.sy(y1), width: geo.sx(x1) - geo.sx(x0), height: geo.sy(y0) - geo.sy(y1)).contains(at)
        }?.node
    }

    private func rowsIn(_ rect: CGRect, geo: PlotGeometry) -> [Int] {
        var out = Set<Int>()
        for t in targets.points {
            guard let x = t.x, let y = t.y else { continue }
            if rect.contains(CGPoint(x: geo.sx(x), y: geo.sy(y))) { out.formUnion(t.rows) }
        }
        for b in targets.boxes {
            guard let x0 = b.x0, let x1 = b.x1, let y0 = b.y0, let y1 = b.y1 else { continue }
            let r = CGRect(x: geo.sx(x0), y: geo.sy(y1), width: geo.sx(x1) - geo.sx(x0), height: geo.sy(y0) - geo.sy(y1))
            if rect.intersects(r) { out.formUnion(b.rows) }
        }
        return out.sorted()
    }

    // MARK: gestures

    private func taps(_ geo: PlotGeometry) -> some Gesture {
        SpatialTapGesture(count: 2)
            .onEnded { e in
                if form == "tree", let toggleNode, let n = node(e.location, geo: geo) {
                    toggleNode(n)
                } else {
                    viewport = nil
                }
            }
            .exclusively(before: SpatialTapGesture(count: 1).onEnded { e in
                let hits = hit(e.location, geo: geo)
                showReadout(at: e.location, geo: geo)
                Task {
                    if let hits { await rows.select(hits) } else { await rows.clear() }
                }
            })
    }

    private func drags(_ geo: PlotGeometry) -> some Gesture {
        LongPressGesture(minimumDuration: immediate ? 0 : PlotDrags<DragGesture>.hold, maximumDistance: immediate ? 50 : 8)
            .sequenced(before: DragGesture(minimumDistance: immediate ? 3 : 0))
            .onChanged { value in
                guard case .second(true, let d?) = value else { return }
                dragChanged(PlotDragValue(d), geo: geo)
            }
            .onEnded { value in
                guard case .second(true, let d?) = value else { cancelDrag(); return }
                dragEnded(PlotDragValue(d), geo: geo)
            }
    }

    /// A drag the system took away leaves no box or outline behind.
    private func cancelDrag() {
        drag = nil
        box = nil
        lasso = []
    }

    private func dragChanged(_ d: PlotDragValue, geo: PlotGeometry) {
        if drag == nil {
            let s = d.startLocation
            if geo.plot.contains(s) {
                readout = nil
                if selectionShape == PlotSelectionShape.lasso.rawValue, !panel.bare {
                    drag = .lasso
                    lasso = [s]
                } else {
                    drag = .box(s)
                }
            } else if s.y > geo.plot.maxY, s.x >= geo.plot.minX - 10 {
                let f = (s.x - geo.plot.minX) / geo.plot.width
                drag = .ruler(horizontal: true, end: f < 0.18 ? 0 : f > 0.82 ? 1 : -1, start: view, grabbed: geo.dx(s.x))
            } else if s.x < geo.plot.minX, s.y <= geo.plot.maxY + 10 {
                let f = (geo.plot.maxY - s.y) / geo.plot.height
                drag = .ruler(horizontal: false, end: f < 0.18 ? 0 : f > 0.82 ? 1 : -1, start: view, grabbed: geo.dy(s.y))
            } else {
                return
            }
            UIImpactFeedbackGenerator(style: .light).impactOccurred()
        }
        switch drag {
        case .lasso?:
            let p = CGPoint(x: min(max(d.location.x, geo.plot.minX), geo.plot.maxX),
                            y: min(max(d.location.y, geo.plot.minY), geo.plot.maxY))
            if let last = lasso.last, hypot(p.x - last.x, p.y - last.y) >= 3 { lasso.append(p) }
        case let .box(start)?:
            box = CGRect(x: min(start.x, d.location.x), y: min(start.y, d.location.y),
                         width: abs(d.location.x - start.x), height: abs(d.location.y - start.y)).intersection(geo.plot)
        case let .ruler(horizontal, end, start, grabbed)?:
            let range = horizontal ? start.x : start.y
            let lo = range.lowerBound, hi = range.upperBound
            let f = horizontal
                ? Double((d.location.x - geo.plot.minX) / geo.plot.width)
                : Double((geo.plot.maxY - d.location.y) / geo.plot.height)
            var next: ClosedRange<Double>?
            switch end {
            case 0 where f < 0.95:
                let newLo = (grabbed - f * hi) / (1 - f)
                if newLo < hi { next = newLo...hi }
            case 1 where f > 0.05:
                let newHi = lo + (grabbed - lo) / f
                if newHi > lo { next = lo...newHi }
            case -1:
                let shift = horizontal
                    ? -Double(d.translation.width / geo.plot.width) * (hi - lo)
                    : Double(d.translation.height / geo.plot.height) * (hi - lo)
                next = (lo + shift)...(hi + shift)
            default:
                break
            }
            if let next, next.upperBound - next.lowerBound > 1e-12 * max(1, abs(next.lowerBound)) {
                viewport = horizontal ? Viewport(x: next, y: start.y) : Viewport(x: start.x, y: next)
            }
        case nil:
            break
        }
    }

    private func dragEnded(_ d: PlotDragValue, geo: PlotGeometry) {
        if case .box? = drag, let box, box.width > 2 || box.height > 2 {
            let picked = rowsIn(box, geo: geo)
            Task { await rows.select(picked) }
        }
        if case .lasso? = drag, lasso.count > 2 {
            let picked = rowsIn(lasso: lasso, geo: geo)
            Task { await rows.select(picked) }
        }
        drag = nil
        box = nil
        lasso = []
    }

    /// The rows drawn inside a freehand outline: points inside it, and bars
    /// or nodes whose centre is.
    private func rowsIn(lasso outline: [CGPoint], geo: PlotGeometry) -> [Int] {
        var shape = Path()
        shape.addLines(outline)
        shape.closeSubpath()
        var out = Set<Int>()
        for t in targets.points {
            guard let x = t.x, let y = t.y else { continue }
            if shape.contains(CGPoint(x: geo.sx(x), y: geo.sy(y)), eoFill: true) { out.formUnion(t.rows) }
        }
        for b in targets.boxes {
            guard let x0 = b.x0, let x1 = b.x1, let y0 = b.y0, let y1 = b.y1 else { continue }
            let c = CGPoint(x: (geo.sx(x0) + geo.sx(x1)) / 2, y: (geo.sy(y0) + geo.sy(y1)) / 2)
            if shape.contains(c, eoFill: true) { out.formUnion(b.rows) }
        }
        return out.sorted()
    }

    // MARK: tapped points

    /// Show the row and values of the point under a tap (nothing when the
    /// tap missed every point).
    private func showReadout(at location: CGPoint, geo: PlotGeometry) {
        var best: (CGFloat, PointTarget)?
        for t in targets.points {
            guard let x = t.x, let y = t.y, t.rows.count == 1 else { continue }
            let d = hypot(geo.sx(x) - location.x, geo.sy(y) - location.y)
            if d < 18, d < (best?.0 ?? .infinity) { best = (d, t) }
        }
        guard let t = best?.1, let row = t.rows.first, let x = t.x, let y = t.y, !panel.bare else {
            readout = nil
            return
        }
        // On a broken axis the target carries its data value.
        let xText = t.vx.map(Self.number) ?? value(x, horizontal: true)
        let yText = t.vy.map(Self.number) ?? value(y, horizontal: false)
        var lines: [(String, String)] = []
        if !panel.x_title.isEmpty || panel.x_ticks != nil { lines.append((panel.x_title.isEmpty ? "X" : panel.x_title, xText)) }
        if !panel.y_title.isEmpty || form == "plot" { lines.append((panel.y_title.isEmpty ? "Y" : panel.y_title, yText)) }
        let shown = PointReadout(row: row, x: x, y: y, lines: lines)
        readout = shown
        let table = rows.table
        Task {
            struct Info: Decodable { let excluded: Bool; let values: [[String]] }
            guard let info: Info = try? await Engine.call("point_info", ["table": table, "row": row]),
                  readout?.row == row else { return }
            var more = shown
            more.lines += info.values.compactMap { $0.count == 2 ? ($0[0], $0[1]) : nil }
            more.excluded = info.excluded
            readout = more
        }
    }

    /// A value along an axis as its tick labels show it.
    private func value(_ v: Double, horizontal: Bool) -> String {
        let ticks = horizontal ? panel.x_ticks : panel.y_ticks
        if let label = ticks?.first(where: { t in t.at.map { abs($0 - v) < 0.5 } ?? false })?.label { return label }
        if let time = horizontal ? panel.x_time : panel.y_time {
            return Ticks.time(v...(v + 1), axis: time, target: 1).first?.1 ?? String(v)
        }
        return Self.number(!horizontal && panel.flip_y ? -v : v)
    }

    private static func number(_ v: Double) -> String {
        String(format: "%.6g", v).replacingOccurrences(of: "-", with: "−")
    }
}

// MARK: - Key and colour bar

/// Entries wrapped into rows.
struct FlowLayout: Layout {
    var spacing: CGFloat = 12
    var lineSpacing: CGFloat = 4

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width ?? .infinity
        var x: CGFloat = 0, y: CGFloat = 0, line: CGFloat = 0, widest: CGFloat = 0
        for s in subviews {
            let size = s.sizeThatFits(.unspecified)
            if x > 0, x + size.width > width { x = 0; y += line + lineSpacing; line = 0 }
            x += size.width + spacing
            widest = max(widest, x - spacing)
            line = max(line, size.height)
        }
        return CGSize(width: min(widest, width), height: y + line)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var x = bounds.minX, y = bounds.minY, line: CGFloat = 0
        for s in subviews {
            let size = s.sizeThatFits(.unspecified)
            if x > bounds.minX, x + size.width > bounds.maxX { x = bounds.minX; y += line + lineSpacing; line = 0 }
            s.place(at: CGPoint(x: x, y: y), proposal: .unspecified)
            x += size.width + spacing
            line = max(line, size.height)
        }
    }
}

struct ChartKey: View {
    let entries: [KeyEntry]
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        FlowLayout {
            ForEach(entries.indices, id: \.self) { i in
                let e = entries[i]
                HStack(spacing: 5) {
                    Canvas { ctx, size in
                        let c = e.c.resolve(scheme)
                        let mid = CGPoint(x: size.width / 2, y: size.height / 2)
                        switch e.glyph.t {
                        case "line":
                            var p = Path()
                            p.move(to: CGPoint(x: 1, y: mid.y)); p.addLine(to: CGPoint(x: size.width - 1, y: mid.y))
                            ctx.stroke(p, with: .color(c), style: StrokeStyle(lineWidth: 2, dash: (e.glyph.dash ?? .solid).pattern(width: 2)))
                        case "area":
                            let r = Path(roundedRect: CGRect(x: 3, y: 2, width: size.width - 6, height: size.height - 4), cornerRadius: 2)
                            ctx.fill(r, with: .color((e.glyph.fill ?? e.c).resolve(scheme)))
                            ctx.stroke(r, with: .color(c), lineWidth: 1)
                        default:
                            let (p, fills) = PanelPainter.marker(e.glyph.shape ?? .circle, at: mid, r: 4)
                            if fills && (e.glyph.filled ?? true) { ctx.fill(p, with: .color(c)) } else { ctx.stroke(p, with: .color(c), lineWidth: 1.3) }
                        }
                    }
                    .frame(width: 20, height: 12)
                    .accessibilityHidden(true)
                    Text(e.label).font(.caption).foregroundStyle(Color.secondary)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct ColorBarView: View {
    let bar: ColorBarData
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            if !bar.title.isEmpty { Text(bar.title).font(.caption).foregroundStyle(Color.secondary) }
            HStack(spacing: 0) {
                ForEach(bar.colors.indices, id: \.self) { i in
                    Rectangle().fill(bar.colors[i].resolve(scheme))
                }
            }
            .frame(height: 10)
            .clipShape(RoundedRectangle(cornerRadius: 2))
            if let first = bar.labels.first, let last = bar.labels.last {
                HStack {
                    Text(first)
                    Spacer()
                    if bar.labels.count > 2 { Text(bar.labels[bar.labels.count / 2]) }
                    Spacer()
                    Text(last)
                }
                .font(.caption2.monospacedDigit())
                .foregroundStyle(Color.secondary)
            }
        }
    }
}

// MARK: - A chart section

/// A plot section: its panels, key and colour bar.
struct ChartSection: View {
    let chart: ChartData
    @ObservedObject var rows: TableRows
    @Binding var viewports: [Int: Viewport]
    var immediate = false
    var toggleNode: ((Int) -> Void)?

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            ForEach(chart.panels.indices, id: \.self) { i in
                let panel = chart.panels[i]
                if !panel.title.isEmpty {
                    Text(panel.title).font(.subheadline.weight(.semibold))
                }
                PanelView(panel: panel, targets: i == 0 ? chart.targets : ChartTargets(points: [], boxes: []),
                          form: chart.form, selectedColor: chart.selected, rows: rows,
                          viewport: Binding(get: { viewports[i] }, set: { viewports[i] = $0 }),
                          immediate: immediate, toggleNode: toggleNode, axes: chart.axes)
                if let bar = panel.color_bar { ColorBarView(bar: bar) }
            }
            let key = chart.panels.flatMap(\.key).reduce(into: [KeyEntry]()) { out, e in
                if !out.contains(where: { $0.label == e.label }) { out.append(e) }
            }
            if !key.isEmpty { ChartKey(entries: key) }
        }
    }
}

/// A plot full screen, with drags that start at once.
struct FullScreenChart: View {
    let title: String
    let chart: ChartData
    @ObservedObject var rows: TableRows
    @Binding var viewports: [Int: Viewport]
    var toggleNode: ((Int) -> Void)?
    /// The report plot shown, for its plot menu items (copy, save,
    /// settings, styles).
    var plot: PlotRef?
    /// Runs after the plot's settings change.
    var changed: () -> Void = {}
    @Environment(\.dismiss) private var dismiss

    /// What one plot with its key takes, about.
    private static func height(width: CGFloat) -> CGFloat { min(max((width - 40) * 0.74, 230), 560) + 80 }

    var body: some View {
        NavigationStack {
            GeometryReader { page in
                let diagram = chart.form == "tree" || chart.form == "diagram"
                // Taller than the screen: the page scrolls, and a drag on a
                // plot starts after a short press, as in a report.
                let tall = !diagram && (chart.panels.count > 1 || page.size.height < Self.height(width: page.size.width))
                ScrollView {
                    ChartSection(chart: chart, rows: rows, viewports: $viewports, immediate: !tall, toggleNode: toggleNode)
                        .padding(16)
                }
                .scrollDisabled(!diagram && !tall)
                .pausesForPlotDrags()
            }
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
                ToolbarItem(placement: .primaryAction) {
                    Menu {
                        Button("Reset view") { viewports = [:] }
                        if let plot {
                            PlotMenuItems(plot: plot.showing(viewports[0]), host: .fullScreen)
                        }
                        Section { RowMenuItems(rows: rows) }
                    } label: {
                        Icon(name: "ellipsis", size: 22)
                    }
                    .accessibilityLabel("Plot options")
                }
            }
        }
        .plotTools(host: .fullScreen, changed: changed)
    }
}

// MARK: - Scrolling past plots

/// True while a plot in the view is being dragged (box selection or an axis
/// ruler), so the page around it stops scrolling for that drag.
struct PlotDragging: PreferenceKey {
    static var defaultValue = false
    static func reduce(value: inout Bool, nextValue: () -> Bool) { value = value || nextValue() }
}

/// Where a plot drag started and where the finger is now.
struct PlotDragValue {
    var startLocation: CGPoint
    var location: CGPoint
    var translation: CGSize {
        CGSize(width: location.x - startLocation.x, height: location.y - startLocation.y)
    }

    init(start: CGPoint, location: CGPoint) {
        startLocation = start
        self.location = location
    }

    init(_ d: DragGesture.Value) {
        self.init(start: d.startLocation, location: d.location)
    }
}

/// A plot's press-and-drag gesture. In a scrolling page a drag starts only
/// after the finger is held still, so a moving finger scrolls the page. On
/// iOS 18 and later this is UIKit's own long press, which yields to the
/// scroll view's pan exactly as other apps' press-and-hold does; earlier
/// systems use the SwiftUI gesture beside the page's scrolling. In the
/// full-screen view (`exclusive`) the SwiftUI gesture takes every drag at
/// once.
struct PlotDrags<G: Gesture>: ViewModifier {
    /// How long a finger rests on a plot before a drag starts; a finger
    /// that moves sooner scrolls the page. Long enough that a swipe started
    /// after a brief rest still scrolls.
    static var hold: TimeInterval { 0.38 }

    let gesture: G
    let exclusive: Bool
    var onChange: (PlotDragValue) -> Void = { _ in }
    /// Called when the drag ends (`true`) or is cancelled (`false`).
    var onEnd: (PlotDragValue, Bool) -> Void = { _, _ in }

    func body(content: Content) -> some View {
        if exclusive {
            content.gesture(gesture)
        } else if #available(iOS 18.0, *) {
            content.gesture(HeldDrag(minimumDuration: Self.hold, onChange: onChange, onEnd: onEnd))
        } else {
            content.simultaneousGesture(gesture)
        }
    }
}

/// A press held still, then dragged: UIKit's long-press recognizer, which
/// fails as soon as the finger moves before the press is recognised, so
/// the enclosing scroll view keeps every swipe.
@available(iOS 18.0, *)
struct HeldDrag: UIGestureRecognizerRepresentable {
    var minimumDuration: TimeInterval
    var onChange: (PlotDragValue) -> Void
    var onEnd: (PlotDragValue, Bool) -> Void

    final class Coordinator {
        var start: CGPoint = .zero
    }

    func makeCoordinator(converter: CoordinateSpaceConverter) -> Coordinator {
        Coordinator()
    }

    func makeUIGestureRecognizer(context: Context) -> UILongPressGestureRecognizer {
        let g = UILongPressGestureRecognizer()
        g.minimumPressDuration = minimumDuration
        g.allowableMovement = 8
        return g
    }

    func updateUIGestureRecognizer(_ g: UILongPressGestureRecognizer, context: Context) {
        g.minimumPressDuration = minimumDuration
    }

    func handleUIGestureRecognizerAction(_ g: UILongPressGestureRecognizer, context: Context) {
        let p = context.converter.localLocation
        let c = context.coordinator
        switch g.state {
        case .began:
            c.start = p
            onChange(PlotDragValue(start: p, location: p))
        case .changed:
            onChange(PlotDragValue(start: c.start, location: p))
        case .ended:
            onEnd(PlotDragValue(start: c.start, location: p), true)
        case .cancelled, .failed:
            onEnd(PlotDragValue(start: c.start, location: p), false)
        default:
            break
        }
    }
}

extension View {
    /// Stop this scroll view while a plot inside it is dragged.
    func pausesForPlotDrags() -> some View {
        modifier(PausesForPlotDrags())
    }
}

private struct PausesForPlotDrags: ViewModifier {
    @State private var dragging = false

    func body(content: Content) -> some View {
        content
            .scrollDisabled(dragging)
            .onPreferenceChange(PlotDragging.self) { dragging = $0 }
    }
}

// MARK: - A tapped point's values

/// The row and values of a tapped point.
struct PointReadout: Equatable {
    let row: Int
    let x: Double?
    let y: Double?
    var lines: [(String, String)]
    var excluded = false

    static func == (a: PointReadout, b: PointReadout) -> Bool {
        a.row == b.row && a.x == b.x && a.y == b.y && a.excluded == b.excluded
            && a.lines.map { $0.0 + "\u{1f}" + $0.1 } == b.lines.map { $0.0 + "\u{1f}" + $0.1 }
    }
}

/// A small card over the plot with a tapped point's row and values.
struct ReadoutCard: View {
    let readout: PointReadout

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text("Row \(readout.row + 1)").font(.caption.weight(.semibold)).foregroundStyle(Color.primary)
            ForEach(readout.lines.indices, id: \.self) { i in
                Text("\(readout.lines[i].0): \(readout.lines[i].1)").font(.caption.monospacedDigit()).foregroundStyle(Color.primary)
                    .lineLimit(1)
            }
            if readout.excluded {
                Text("Excluded from analyses").font(.caption).foregroundStyle(Color.secondary)
            }
        }
        .padding(.horizontal, 8)
        .padding(.vertical, 6)
        .frame(maxWidth: 220, alignment: .leading)
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 8))
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isButton)
        .accessibilityHint("Closes the details")
    }
}
