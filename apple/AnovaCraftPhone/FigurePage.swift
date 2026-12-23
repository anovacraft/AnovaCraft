// The figure page (Visualize ▸ Figure page on the desktop): several plots,
// from any open table, on one page in a grid with panel letters, exported as
// one PNG, SVG, PDF or EPS file. The phone keeps the list of panels; the
// engine (crates/app-agent/src/phone/figure.rs) draws the page.

import SwiftUI

/// Where a panel's plot comes from.
enum FigureSource: Hashable {
    /// A graph builder graph (its specification).
    case graph(JSONValue)
    /// A report's plot section.
    case section(report: Int, section: String)
}

struct FigurePanel: Identifiable, Hashable {
    let id = UUID()
    let table: String
    let title: String
    let source: FigureSource
    var span = 1

    init(table: String, title: String, source: FigureSource) {
        self.table = table
        self.title = title
        self.source = source
    }

    /// The panel for the engine, or nil when its table or report is gone.
    @MainActor
    func json(_ library: Library) -> [String: Any]? {
        guard let info = library.owner(of: table)?.table(table) else { return nil }
        switch source {
        case .graph(let spec):
            return ["table": table, "spec": spec.any, "span": span]
        case .section(let report, let section):
            guard info.reports.contains(where: { $0.index == report }) else { return nil }
            return ["table": table, "report": report, "section": section, "span": span]
        }
    }
}

struct PageSize: Hashable {
    let name: String
    let width: Double
    let height: Double?
}

/// The page, its panels and how it is written.
@MainActor
final class FigurePage: ObservableObject {
    static let shared = FigurePage()

    static let sizes = [
        PageSize(name: "One journal column (89 mm wide)", width: 89, height: nil),
        PageSize(name: "One and a half columns (120 mm wide)", width: 120, height: nil),
        PageSize(name: "Two journal columns (183 mm wide)", width: 183, height: nil),
        PageSize(name: "A4 portrait", width: 210, height: 297),
        PageSize(name: "A4 landscape", width: 297, height: 210),
        PageSize(name: "US Letter portrait", width: 215.9, height: 279.4),
        PageSize(name: "US Letter landscape", width: 279.4, height: 215.9),
    ]

    @Published var panels: [FigurePanel] = []
    @Published var widthMM = 183.0
    @Published var heightMM = 120.0
    @Published var columns = 2
    @Published var gapMM = 2.0
    @Published var title = ""
    @Published var letters = "upper"
    @Published var letterSize = 12.0
    @Published var ownTitles = false
    @Published var format = "pdf"
    @Published var dpi = 300.0
    @Published var cmyk = false
    @Published var transparent = false
    @Published var font = "sans"

    func add(_ panel: FigurePanel) { panels.append(panel) }

    var page: [String: Any] {
        ["width_mm": widthMM, "height_mm": heightMM, "columns": columns, "gap_mm": gapMM, "title": title,
         "letters": letters, "letter_size": letterSize, "own_titles": ownTitles]
    }

    var output: [String: Any] {
        ["format": format, "dpi": dpi, "cmyk": cmyk, "transparent": transparent, "font": font]
    }

    func args(_ library: Library) -> [String: Any] {
        ["panels": panels.compactMap { $0.json(library) }, "page": page, "output": output]
    }

    /// Panels whose table was closed or whose report is gone.
    func missing(_ library: Library) -> Int { panels.filter { $0.json(library) == nil }.count }
}

/// A figure file as written: the panels it lacks.
private struct WrittenFigure: Decodable {
    let missing: Int
}

struct FigurePreview: Decodable {
    let png: String
    let missing: Int
}

/// The figure page screen: preview, panels, page and file settings.
struct FigurePageScreen: View {
    @EnvironmentObject private var library: Library
    @ObservedObject private var figure = FigurePage.shared
    @State private var preview: UIImage?
    @State private var missing = 0
    @State private var failure: String?
    @State private var pending: PendingExport?

    private let letterChoices = [("upper", "A, B, C"), ("lower", "a, b, c"), ("upper_paren", "(A), (B), (C)"),
                                 ("lower_paren", "(a), (b), (c)"), ("none", "No letters")]

    var body: some View {
        Form {
            if figure.panels.isEmpty {
                Section {
                    Text("Add plots from a report's plot (touch and hold) or from the graph builder's ⋯ menu.")
                        .foregroundStyle(Color.secondary)
                }
            } else {
                Section {
                    if let preview {
                        Image(uiImage: preview).resizable().scaledToFit()
                            .background(Color.white)
                            .accessibilityLabel("Figure page preview")
                    } else if let failure {
                        Text(failure).foregroundStyle(Color.secondary)
                    } else {
                        ProgressView().frame(maxWidth: .infinity, minHeight: 160)
                    }
                    if missing > 0 {
                        Text(missing == 1 ? "1 panel could not be drawn." : "\(missing) panels could not be drawn.")
                            .font(.footnote).foregroundStyle(Color.secondary)
                    }
                }
                panelsSection
            }
            pageSection
            fileSection
        }
        .navigationTitle("Figure page")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button("Export") { Task { await export() } }
                    .disabled(figure.panels.isEmpty)
            }
        }
        .exporting($pending)
        .task(id: signature) { await redraw() }
    }

    /// Changes that redraw the preview.
    private var signature: String {
        let panels = figure.panels.map { "\($0.id)-\($0.span)" }.joined(separator: ",")
        return "\(panels)|\(figure.widthMM)|\(figure.heightMM)|\(figure.columns)|\(figure.gapMM)|\(figure.title)|\(figure.letters)|\(figure.letterSize)|\(figure.ownTitles)"
    }

    private var panelsSection: some View {
        Section {
            ForEach($figure.panels) { $panel in
                let i = figure.panels.firstIndex(where: { $0.id == panel.id }) ?? 0
                VStack(alignment: .leading, spacing: 4) {
                    Text("\(letter(i))  \(panel.title)").lineLimit(2)
                    if figure.columns > 1 {
                        Stepper("Columns spanned: \(panel.span)", value: $panel.span, in: 1...figure.columns)
                            .font(.subheadline)
                    }
                }
            }
            .onDelete { figure.panels.remove(atOffsets: $0) }
            .onMove { figure.panels.move(fromOffsets: $0, toOffset: $1) }
        } header: {
            HStack {
                Text("Panels")
                Spacer()
                EditButton().font(.subheadline)
            }
        }
    }

    private var pageSection: some View {
        Section("Page") {
            Menu {
                ForEach(FigurePage.sizes, id: \.self) { size in
                    Button(size.name) {
                        figure.widthMM = size.width
                        if let h = size.height { figure.heightMM = h }
                    }
                }
            } label: {
                LabeledValue(label: "Start from", value: "Choose a size")
            }
            MillimetreField(label: "Width", value: $figure.widthMM, range: 20...600)
            MillimetreField(label: "Height", value: $figure.heightMM, range: 20...600)
            Stepper("Columns: \(figure.columns)", value: $figure.columns, in: 1...6)
            MillimetreField(label: "Space between", value: $figure.gapMM, range: 0...30)
            TextField("Title", text: $figure.title)
            Picker("Panel letters", selection: $figure.letters) {
                ForEach(letterChoices, id: \.0) { Text($0.1).tag($0.0) }
            }
            Stepper("Letter size: \(Int(figure.letterSize)) pt", value: $figure.letterSize, in: 6...36)
            Toggle("Plots keep their own titles", isOn: $figure.ownTitles)
        }
    }

    private var fileSection: some View {
        Section("File") {
            Picker("Format", selection: $figure.format) {
                ForEach(["pdf", "png", "svg", "eps"], id: \.self) { Text($0.uppercased()).tag($0) }
            }
            if figure.format == "png" {
                Stepper("Resolution: \(Int(figure.dpi)) ppi", value: $figure.dpi, in: 72...1200, step: 50)
            }
            Picker("Font", selection: $figure.font) {
                Text("Sans serif").tag("sans")
                Text("Serif").tag("serif")
            }
            if figure.format == "pdf" || figure.format == "eps" {
                Toggle("CMYK colour", isOn: $figure.cmyk)
            }
            Toggle("Transparent background", isOn: $figure.transparent)
        }
    }

    private func letter(_ i: Int) -> String {
        let upper = String(Character(Unicode.Scalar(UInt8(65 + i % 26))))
        switch figure.letters {
        case "lower": return upper.lowercased()
        case "upper_paren": return "(\(upper))"
        case "lower_paren": return "(\(upper.lowercased()))"
        case "none": return "\(i + 1)."
        default: return upper
        }
    }

    private func redraw() async {
        guard !figure.panels.isEmpty else { preview = nil; return }
        // Let quick changes (steppers, typing) settle first.
        try? await Task.sleep(nanoseconds: 250_000_000)
        if Task.isCancelled { return }
        var args = figure.args(library)
        args["output"] = ["preview_dpi": 110]
        do {
            let p: FigurePreview = try await Engine.call("figure_page", args)
            preview = Data(base64Encoded: p.png).flatMap(UIImage.init(data:))
            missing = p.missing + figure.missing(library)
            failure = nil
        } catch {
            preview = nil
            failure = error.localizedDescription
        }
    }

    private func export() async {
        let base = figure.title.isEmpty ? "Figure" : figure.title
        let out = temporaryFile("\(base).\(figure.format)")
        var args = figure.args(library)
        args["path"] = out.path
        do {
            let written: WrittenFigure = try await Engine.call("figure_page", args)
            missing = written.missing + figure.missing(library)
            pending = PendingExport(url: out)
        } catch {
            library.failure = error.localizedDescription
        }
    }
}

/// A length in millimetres typed as a number.
struct MillimetreField: View {
    let label: String
    @Binding var value: Double
    let range: ClosedRange<Double>
    @State private var text = ""

    var body: some View {
        HStack {
            Text(label)
            Spacer()
            TextField(label, text: $text)
                .keyboardType(.decimalPad)
                .multilineTextAlignment(.trailing)
                .frame(maxWidth: 90)
                .onSubmit(commit)
                .onChange(of: text) { _ in commit() }
            Text("mm").foregroundStyle(Color.secondary)
        }
        .onAppear { text = Self.format(value) }
        .onChange(of: value) { v in if TypedNumber.parse(text) != v { text = Self.format(v) } }
    }

    private func commit() {
        if let v = TypedNumber.parse(text), range.contains(v) { value = v }
    }

    static func format(_ v: Double) -> String {
        v == v.rounded() ? String(Int(v)) : String(format: "%.1f", v)
    }
}

/// Touch-and-hold item on a report's plot that adds it to the figure page.
struct AddToFigureButton: View {
    let table: String
    let report: Int
    let section: String
    @EnvironmentObject private var library: Library

    var body: some View {
        Button("Add to figure page") {
            FigurePage.shared.add(FigurePanel(table: table, title: section, source: .section(report: report, section: section)))
        }
    }
}
