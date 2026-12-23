// Saving an interactive view (the Response Explorer, the linked explorer
// of several responses, the 3-D surface) as a figure file: a menu of the
// four formats, then the share sheet with the file.

import SwiftUI

/// The figure formats every plot saves in.
enum FigureFormat: String, CaseIterable, Identifiable {
    case png, svg, pdf, eps
    var id: String { rawValue }
    var label: String {
        switch self {
        case .png: return "PNG picture"
        case .svg: return "SVG"
        case .pdf: return "PDF"
        case .eps: return "EPS"
        }
    }
}

/// A share-icon menu that writes the figure with `write` (given the file's
/// path) and offers it to share or save.
struct FigureSaveMenu: View {
    let name: String
    let write: (String) async throws -> Void
    @State private var file: URL?
    @State private var failure: String?

    var body: some View {
        Menu {
            Section("Save as") {
                ForEach(FigureFormat.allCases) { f in
                    Button(f.label) { Task { await save(f) } }
                }
            }
        } label: {
            Icon(name: "share", size: 18)
                .foregroundStyle(Color.accentColor)
                .frame(width: 36, height: 32)
                .contentShape(Rectangle())
        }
        .accessibilityLabel("Save \(name) as a figure")
        .sheet(item: Binding(get: { file.map(SharedFile.init) }, set: { if $0 == nil { file = nil } })) { f in
            ActivityView(items: [f.url])
        }
        .alert("Could not save the figure", isPresented: Binding(get: { failure != nil }, set: { if !$0 { failure = nil } })) {
            Button("OK", role: .cancel) {}
        } message: {
            Text(failure ?? "")
        }
    }

    private func save(_ format: FigureFormat) async {
        let base = fileName(name)
        let url = FileManager.default.temporaryDirectory.appendingPathComponent(base).appendingPathExtension(format.rawValue)
        try? FileManager.default.removeItem(at: url)
        do {
            try await write(url.path)
            file = url
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// A drawing recorded as shapes in canvas points (y down), so the engine
/// can write it as a figure file in any format (`scene_figure`). Colours
/// are concrete, in the light appearance figure files use.
struct SceneRecording {
    private(set) var shapes: [[String: Any]] = []

    private static func rgba(_ c: (Double, Double, Double, Double)) -> [Double] {
        [c.0 * 255, c.1 * 255, c.2 * 255, c.3 * 255]
    }

    private static func pts(_ p: [CGPoint]) -> [[Double]] { p.map { [Double($0.x), Double($0.y)] } }

    mutating func fill(_ points: [CGPoint], _ c: (Double, Double, Double, Double)) {
        guard points.count >= 3 else { return }
        shapes.append(["fill": Self.pts(points), "color": Self.rgba(c)])
    }

    mutating func line(_ points: [CGPoint], _ c: (Double, Double, Double, Double), width: Double, dashed: Bool = false) {
        guard points.count >= 2 else { return }
        shapes.append(["line": Self.pts(points), "color": Self.rgba(c), "width": width, "dashed": dashed])
    }

    /// A circle as a polygon.
    mutating func circle(_ centre: CGPoint, _ r: CGFloat, fill c: (Double, Double, Double, Double)?,
                         stroke s: (Double, Double, Double, Double)? = nil, width: Double = 1) {
        let ring = (0...24).map { k -> CGPoint in
            let a = Double(k) / 24 * 2 * .pi
            return CGPoint(x: centre.x + r * CGFloat(cos(a)), y: centre.y + r * CGFloat(sin(a)))
        }
        if let c { fill(ring, c) }
        if let s { line(ring, s, width: width) }
    }

    mutating func text(_ text: String, at: CGPoint, anchor: UnitPoint, size: Double,
                       _ c: (Double, Double, Double, Double), bold: Bool = false) {
        shapes.append(["text": text, "at": [Double(at.x), Double(at.y)], "anchor": [Double(anchor.x), Double(anchor.y)],
                       "size": size, "color": Self.rgba(c), "bold": bold])
    }

    /// Write the drawing, `size` points, as a figure file at `path`.
    func save(title: String, size: CGSize, path: String) async throws {
        try await Engine.run("scene_figure", ["shapes": shapes, "width": Double(size.width),
                                              "height": Double(size.height), "title": title, "path": path])
    }
}
