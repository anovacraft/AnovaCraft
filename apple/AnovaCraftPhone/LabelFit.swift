// Fitting names into the room a drawing has: measured text, set smaller or
// on more lines when it is too wide, and axis names of the 3-D drawings kept
// on the canvas and off the tick labels.

import SwiftUI

enum LabelFit {
    static func width(_ text: String, size: CGFloat, bold: Bool = false) -> CGFloat {
        let font = UIFont.monospacedDigitSystemFont(ofSize: size, weight: bold ? .medium : .regular)
        return ceil((text as NSString).size(withAttributes: [.font: font]).width)
    }

    /// The height of a line in `size` type.
    static func lineHeight(_ size: CGFloat) -> CGFloat { ceil(size * 1.2) }

    /// `text` in lines at most `width` wide, broken between words. A word
    /// wider than that keeps its own line.
    static func lines(_ text: String, width: CGFloat, size: CGFloat, bold: Bool = false) -> [String] {
        var out: [String] = []
        for word in text.split(separator: " ").map(String.init) {
            if let last = out.last, Self.width(last + " " + word, size: size, bold: bold) <= width {
                out[out.count - 1] = last + " " + word
            } else {
                out.append(word)
            }
        }
        return out
    }

    /// `text` within `width` on at most `most` lines: at `size` when it
    /// fits, else smaller down to `least`, else its end cut with an ellipsis.
    static func fit(_ text: String, width: CGFloat, size: CGFloat, least: CGFloat, most: Int,
                    bold: Bool = false) -> (lines: [String], size: CGFloat) {
        guard Self.width(text, size: size, bold: bold) > width else { return ([text], size) }
        var type = size
        while type >= least {
            let set = lines(text, width: width, size: type, bold: bold)
            if set.count <= most, set.allSatisfy({ Self.width($0, size: type, bold: bold) <= width }) { return (set, type) }
            type -= 0.5
        }
        let set = lines(text, width: width, size: least, bold: bold)
        var kept = Array(set.prefix(most - 1))
        var rest = set.dropFirst(kept.count).joined(separator: " ")
        if Self.width(rest, size: least, bold: bold) > width {
            while !rest.isEmpty, Self.width(rest + "…", size: least, bold: bold) > width { rest.removeLast() }
            rest += "…"
        }
        kept.append(rest)
        return (kept.map { line in
            var line = line
            guard Self.width(line, size: least, bold: bold) > width else { return line }
            while !line.isEmpty, Self.width(line + "…", size: least, bold: bold) > width { line.removeLast() }
            return line + "…"
        }, least)
    }
}

extension GraphicsContext {
    /// An axis name over a 3-D drawing, its edge softened with the page's
    /// colour so it stays readable where the data runs behind it.
    func drawAxisName(_ text: Text, at: CGPoint) {
        var layer = self
        // Two of them: one alone is too faint over pale points.
        layer.addFilter(.shadow(color: Color(.systemBackground), radius: 1.5))
        layer.addFilter(.shadow(color: Color(.systemBackground), radius: 3))
        layer.draw(text, at: at, anchor: .center)
    }
}

/// The tick labels along an upright axis that have room: none closer than a
/// line to the last one, and none when the axis is seen end on.
struct UprightLabels {
    private let room: CGFloat
    private let shown: Bool
    private var last: CGFloat?

    init(from bottom: CGPoint, to top: CGPoint, size: CGFloat) {
        room = LabelFit.lineHeight(size)
        shown = abs(top.y - bottom.y) >= room
    }

    mutating func fits(_ y: CGFloat) -> Bool {
        guard shown, last.map({ abs($0 - y) >= room }) ?? true else { return false }
        last = y
        return true
    }
}

/// Places the axis names of a 3-D drawing: inside the canvas, clear of the
/// tick labels and of each other.
struct AxisNamePlacer {
    let canvas: CGSize
    private var taken: [CGRect] = []

    struct Placed {
        let lines: [(text: String, at: CGPoint)]
        let size: CGFloat
    }

    init(canvas: CGSize) { self.canvas = canvas }

    private static func rect(_ size: CGSize, at: CGPoint, anchor: UnitPoint) -> CGRect {
        CGRect(x: at.x - anchor.x * size.width, y: at.y - anchor.y * size.height, width: size.width, height: size.height)
    }

    /// Note a tick label drawn at `at`.
    mutating func tick(_ text: String, at: CGPoint, anchor: UnitPoint, size: CGFloat) {
        let box = CGSize(width: LabelFit.width(text, size: size), height: LabelFit.lineHeight(size))
        taken.append(Self.rect(box, at: at, anchor: anchor))
    }

    /// Where `name` goes when it belongs at `at`, `down` or up from its
    /// axis: there if it fits, else the nearest free place on the canvas.
    /// It takes at most `share` of the canvas's width.
    mutating func place(_ name: String, at: CGPoint, anchor: UnitPoint, down: Bool, share: CGFloat) -> Placed {
        let edge: CGFloat = 3
        let set = LabelFit.fit(name, width: canvas.width * share - 2 * edge, size: 11, least: 9, most: 2, bold: true)
        let line = LabelFit.lineHeight(set.size)
        let box = CGSize(width: set.lines.map { LabelFit.width($0, size: set.size, bold: true) }.max() ?? 0,
                         height: line * CGFloat(set.lines.count))
        func inside(_ r: CGRect) -> CGRect {
            CGRect(x: min(max(r.minX, edge), max(canvas.width - edge - r.width, edge)),
                   y: min(max(r.minY, edge), max(canvas.height - edge - r.height, edge)), width: r.width, height: r.height)
        }
        func free(_ r: CGRect) -> Bool { !taken.contains { $0.intersects(r.insetBy(dx: -5, dy: 0)) } }
        let start = inside(Self.rect(box, at: at, anchor: anchor))
        var best = start
        if !free(start) {
            let steps = stride(from: CGFloat(3), through: canvas.height, by: 3)
            let ways: [CGFloat] = down ? [1, -1] : [-1, 1]
            let places = ways.flatMap { way in steps.map { inside(start.offsetBy(dx: 0, dy: way * $0)) } }
            best = places.first(where: free) ?? start
        }
        taken.append(best)
        let lines = set.lines.enumerated().map { i, text in
            (text: text, at: CGPoint(x: best.midX, y: best.minY + line * (CGFloat(i) + 0.5)))
        }
        return Placed(lines: lines, size: set.size)
    }
}
