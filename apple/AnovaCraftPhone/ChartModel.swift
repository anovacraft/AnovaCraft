// Chart data from the engine (crates/app-agent/src/phone/chart.rs): each
// plot section's panels with their marks in data units, axes, key and
// colour bar, and the places rows are drawn ("targets") for tapping and
// box selection. Swift only draws them.

import SwiftUI

/// A colour as the engine sends it: `rrggbbaa` hex for the light canvas
/// and its dark counterpart.
struct ChartColor: Decodable, Hashable {
    let light: Color
    let dark: Color

    init(from decoder: Decoder) throws {
        var c = try decoder.unkeyedContainer()
        light = Self.parse(try c.decode(String.self))
        dark = Self.parse(try c.decode(String.self))
    }

    func resolve(_ scheme: ColorScheme) -> Color { scheme == .dark ? dark : light }

    private static func parse(_ hex: String) -> Color {
        let v = UInt32(hex, radix: 16) ?? 0
        return Color(.sRGB,
                     red: Double((v >> 24) & 0xff) / 255,
                     green: Double((v >> 16) & 0xff) / 255,
                     blue: Double((v >> 8) & 0xff) / 255,
                     opacity: Double(v & 0xff) / 255)
    }
}

/// A point in data units; `nil` coordinates break a line.
struct DataPoint: Decodable, Hashable {
    let x: Double?
    let y: Double?

    init(from decoder: Decoder) throws {
        var c = try decoder.unkeyedContainer()
        x = try c.decodeIfPresent(Double.self)
        y = try c.decodeIfPresent(Double.self)
    }

    var finite: (Double, Double)? {
        guard let x, let y, x.isFinite, y.isFinite else { return nil }
        return (x, y)
    }
}

enum Dash: String, Decodable {
    case solid, dashed, dotted, dashdot

    func pattern(width: CGFloat) -> [CGFloat] {
        switch self {
        case .solid: return []
        case .dashed: return [6, 4]
        case .dotted: return [max(width, 1), 3]
        case .dashdot: return [6, 3, max(width, 1), 3]
        }
    }
}

enum MarkerShape: String, Decodable {
    case circle, square, diamond, up, down, plus, cross, asterisk
}

/// One drawable item of a panel.
enum ChartMark: Decodable {
    case points(points: [DataPoint], color: ChartColor, shape: MarkerShape, radius: CGFloat, filled: Bool)
    case line(points: [DataPoint], color: ChartColor, width: CGFloat, dash: Dash)
    case band(lower: [DataPoint], upper: [DataPoint], color: ChartColor)
    case polygon(points: [DataPoint], fill: ChartColor, stroke: ChartColor)
    case area(rings: [[DataPoint]], color: ChartColor)
    case segments(segments: [[DataPoint]], color: ChartColor, width: CGFloat)
    case arrow(from: DataPoint, to: DataPoint, color: ChartColor, width: CGFloat)
    case rule(at: Double?, vertical: Bool, color: ChartColor, width: CGFloat, dash: Dash, label: String)
    case span(from: Double?, to: Double?, vertical: Bool, color: ChartColor)
    case text(at: DataPoint, text: String, color: ChartColor, anchor: String)
    case unknown

    private enum Keys: String, CodingKey {
        case t, p, c, shape, r, filled, w, dash, lower, upper, fill, stroke, rings, s, from, to, at, vertical, label, text, anchor
    }

    init(from decoder: Decoder) throws {
        let k = try decoder.container(keyedBy: Keys.self)
        let w = { CGFloat((try? k.decode(Double.self, forKey: .w)) ?? 1) }
        let dash = { (try? k.decode(Dash.self, forKey: .dash)) ?? .solid }
        switch try k.decode(String.self, forKey: .t) {
        case "points":
            self = .points(points: try k.decode([DataPoint].self, forKey: .p), color: try k.decode(ChartColor.self, forKey: .c),
                           shape: (try? k.decode(MarkerShape.self, forKey: .shape)) ?? .circle,
                           radius: CGFloat((try? k.decode(Double.self, forKey: .r)) ?? 3.5),
                           filled: (try? k.decode(Bool.self, forKey: .filled)) ?? true)
        case "line":
            self = .line(points: try k.decode([DataPoint].self, forKey: .p), color: try k.decode(ChartColor.self, forKey: .c),
                         width: w(), dash: dash())
        case "band":
            self = .band(lower: try k.decode([DataPoint].self, forKey: .lower), upper: try k.decode([DataPoint].self, forKey: .upper),
                         color: try k.decode(ChartColor.self, forKey: .c))
        case "polygon":
            self = .polygon(points: try k.decode([DataPoint].self, forKey: .p), fill: try k.decode(ChartColor.self, forKey: .fill),
                            stroke: try k.decode(ChartColor.self, forKey: .stroke))
        case "area":
            self = .area(rings: try k.decode([[DataPoint]].self, forKey: .rings), color: try k.decode(ChartColor.self, forKey: .c))
        case "segments":
            self = .segments(segments: try k.decode([[DataPoint]].self, forKey: .s), color: try k.decode(ChartColor.self, forKey: .c),
                             width: w())
        case "arrow":
            self = .arrow(from: try k.decode(DataPoint.self, forKey: .from), to: try k.decode(DataPoint.self, forKey: .to),
                          color: try k.decode(ChartColor.self, forKey: .c), width: w())
        case "rule":
            self = .rule(at: try k.decodeIfPresent(Double.self, forKey: .at), vertical: try k.decode(Bool.self, forKey: .vertical),
                         color: try k.decode(ChartColor.self, forKey: .c), width: w(), dash: dash(),
                         label: (try? k.decode(String.self, forKey: .label)) ?? "")
        case "span":
            self = .span(from: try k.decodeIfPresent(Double.self, forKey: .from), to: try k.decodeIfPresent(Double.self, forKey: .to),
                         vertical: try k.decode(Bool.self, forKey: .vertical), color: try k.decode(ChartColor.self, forKey: .c))
        case "text":
            self = .text(at: try k.decode(DataPoint.self, forKey: .at), text: try k.decode(String.self, forKey: .text),
                         color: try k.decode(ChartColor.self, forKey: .c), anchor: (try? k.decode(String.self, forKey: .anchor)) ?? "centre")
        default:
            self = .unknown
        }
    }
}

/// Text placed in data units (diagram boxes, word clouds, headings).
struct ChartLabel: Decodable {
    let at: DataPoint
    let text: String
    let size: Double
    let c: ChartColor
    let align: Double
    let valign: Double
    let bold: Bool
}

struct KeyGlyph: Decodable {
    /// "line", "area" or "marker".
    let t: String
    let dash: Dash?
    let fill: ChartColor?
    let shape: MarkerShape?
    let filled: Bool?
}

struct KeyEntry: Decodable {
    let label: String
    let c: ChartColor
    let glyph: KeyGlyph
}

struct ColorBarData: Decodable {
    let title: String
    let colors: [ChartColor]
    let labels: [String]
}

struct PanelImage: Decodable {
    let png: String
    let x: [Double?]
    let y: [Double?]
}

/// A date-time axis: how its values (seconds since 1970) are shown.
struct TimeAxis: Decodable, Hashable {
    /// "date", "datetime", "time" or "duration".
    let format: String
    let offset: Int
}

/// Labelled ticks: (position, label).
struct LabelledTick: Decodable, Hashable {
    let at: Double?
    let label: String

    init(from decoder: Decoder) throws {
        var c = try decoder.unkeyedContainer()
        at = try c.decodeIfPresent(Double.self)
        label = try c.decode(String.self)
    }
}

struct PanelData: Decodable {
    let title: String
    let x_title: String
    let y_title: String
    let x_range: [Double]
    let y_range: [Double]
    let x_ticks: [LabelledTick]?
    let y_ticks: [LabelledTick]?
    let x_time: TimeAxis?
    let y_time: TimeAxis?
    let bare: Bool
    let flip_y: Bool
    let marks: [ChartMark]
    let labels: [ChartLabel]
    let key: [KeyEntry]
    let color_bar: ColorBarData?
    let image: PanelImage?

    var xRange: ClosedRange<Double> { x_range[0]...max(x_range[1], x_range[0] + 1e-12) }
    var yRange: ClosedRange<Double> { y_range[0]...max(y_range[1], y_range[0] + 1e-12) }

    /// The picture behind the marks, decoded once.
    var decodedImage: UIImage? {
        guard let image, let data = Data(base64Encoded: image.png) else { return nil }
        return UIImage(data: data)
    }
}

/// Where rows are drawn: a point, or a box (bars, tree nodes).
struct PointTarget: Decodable {
    let x: Double?
    let y: Double?
    let rows: [Int]
    /// Data values of a point drawn on a broken axis (`x`, `y` are where
    /// it is drawn).
    let vx: Double?
    let vy: Double?
}

struct BoxTarget: Decodable {
    let x0: Double?
    let y0: Double?
    let x1: Double?
    let y1: Double?
    let rows: [Int]
    /// A tree node's index, and whether it has branches to hide.
    let node: Int?
    let branches: Bool?
}

struct ChartTargets: Decodable {
    let points: [PointTarget]
    let boxes: [BoxTarget]
}

struct ChartData: Decodable {
    /// "plot", "tree", "diagram", "words" or "map".
    let form: String
    let panels: [PanelData]
    let targets: ChartTargets
    /// The colour that marks selected rows.
    let selected: ChartColor?
    /// The plot's own tick, grid and label settings (only when it has any).
    let axes: ChartAxes?
}

// MARK: - The Response Explorer

struct ExplorerFactor: Decodable, Hashable {
    let name: String
    /// "continuous" or "categorical".
    let kind: String
    let range: [Double]?
    let levels: [String]?
}

struct ExplorerData: Decodable {
    let title: String
    let response: String
    let factors: [ExplorerFactor]
    let settings: [Double]
    /// The starting settings ("Reset settings").
    let defaults: [Double]?
    let predicted: Double?
    let interval: [Double?]?
    let level: Double?
    let note: String?
    let panels: [PanelData]
}

struct ExplorerReply: Decodable { let explorer: ExplorerData? }

// MARK: - Row states and report options

struct RowStatesReply: Decodable {
    let total: Int
    let selected: [Int]
    let excluded: [Int]
    let hidden: [Int]
    let reports_changed: Bool?
}

struct ReportSwitch: Decodable, Hashable, Identifiable {
    let key: String
    let label: String
    let on: Bool
    var id: String { key }
}

struct ReportOptions: Decodable { let switches: [ReportSwitch] }

/// A column a report can add to its table (the "Save …" items).
struct ReportColumnOffer: Decodable, Hashable, Identifiable {
    let key: String
    let label: String
    let name: String
    var id: String { key }
}

struct ReportColumnOffers: Decodable { let columns: [ReportColumnOffer] }
