// Save plot as… on the iPhone: a report plot written as PNG, SVG, PDF or EPS
// at a chosen size on paper (millimetres or inches, with journal column
// widths), resolution, font, text size and background, with a preview.
// The plot keeps these choices in its style, as on the desktop, so Copy
// plot and the next save use them too.

import SwiftUI

private struct PlotPreview: Decodable { let png: String }

struct SavePlotSheet: View {
    let plot: PlotRef
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    @State private var look: FigureLook?
    @State private var format = "png"
    @State private var preview: UIImage?
    @State private var pending: PendingExport?
    @State private var lockRatio = true

    private static let widths: [(String, Double)] = [
        ("One journal column (89 mm)", 89),
        ("One and a half columns (120 mm)", 120),
        ("Two journal columns (183 mm)", 183),
    ]

    var body: some View {
        NavigationStack {
            Group {
                if let binding = Binding($look) {
                    form(binding)
                } else {
                    ProgressView()
                }
            }
            .navigationTitle("Save plot")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { Task { await save() } }.disabled(look == nil)
                }
            }
        }
        .exporting($pending) { _ in dismiss() }
        .task {
            if let s: PlotSettingsData = try? await Engine.call("plot_settings", plot.args) { look = s.export }
        }
        .task(id: look) { await refresh() }
    }

    private func form(_ look: Binding<FigureLook>) -> some View {
        Form {
            Section {
                if let preview {
                    Image(uiImage: preview)
                        .resizable()
                        .scaledToFit()
                        .frame(maxWidth: .infinity, maxHeight: 260)
                        .background(look.wrappedValue.transparent ? Color.clear : Color.white)
                        .accessibilityLabel("Preview")
                } else {
                    ProgressView().frame(maxWidth: .infinity, minHeight: 160)
                }
            }
            Section {
                Picker("Format", selection: $format) {
                    Text("PNG").tag("png")
                    Text("SVG").tag("svg")
                    Text("PDF").tag("pdf")
                    Text("EPS").tag("eps")
                }
                .pickerStyle(.segmented)
                if format == "png" {
                    Stepper("Resolution: \(Int(look.wrappedValue.ppi)) ppi", value: look.ppi, in: 72...1200, step: 50)
                }
            }
            Section("Size") {
                Toggle("Size on paper", isOn: Binding(get: { look.wrappedValue.size != nil }, set: { on in
                    look.wrappedValue.size = on ? FigureSizeSetting(width: 120, height: 85, unit: "mm") : nil
                }))
                if let size = look.wrappedValue.size {
                    Menu {
                        ForEach(Self.widths, id: \.0) { name, mm in
                            Button(name) { setWidth(look, mm: mm) }
                        }
                    } label: {
                        RowLabel("Journal width", icon: "ruler")
                    }
                    Picker("Unit", selection: Binding(get: { size.unit }, set: { setUnit(look, $0) })) {
                        Text("Millimetres").tag("mm")
                        Text("Inches").tag("in")
                    }
                    SideField(label: "Width", value: size.width, unit: size.unit) { w in
                        guard var s = look.wrappedValue.size else { return }
                        if lockRatio, s.width > 0 { s.height = w * s.height / s.width }
                        s.width = w
                        look.wrappedValue.size = s
                    }
                    SideField(label: "Height", value: size.height, unit: size.unit) { h in
                        guard var s = look.wrappedValue.size else { return }
                        if lockRatio, s.height > 0 { s.width = h * s.width / s.height }
                        s.height = h
                        look.wrappedValue.size = s
                    }
                    Toggle("Keep proportions", isOn: $lockRatio)
                }
            }
            Section("Text") {
                Picker("Font", selection: look.font) {
                    Text("Sans serif").tag("sans")
                    Text("Serif").tag("serif")
                }
                Stepper("Text size: \(Int((look.wrappedValue.text_size * 100).rounded()))%", value: look.text_size,
                        in: 0.5...3, step: 0.1)
                Toggle("Transparent background", isOn: look.transparent)
            }
        }
    }

    private func setWidth(_ look: Binding<FigureLook>, mm: Double) {
        guard var s = look.wrappedValue.size else { return }
        let width = s.unit == "in" ? mm / 25.4 : mm
        if lockRatio, s.width > 0 { s.height = width * s.height / s.width }
        s.width = width
        look.wrappedValue.size = s
    }

    private func setUnit(_ look: Binding<FigureLook>, _ unit: String) {
        guard var s = look.wrappedValue.size, s.unit != unit else { return }
        let k = unit == "in" ? 1 / 25.4 : 25.4
        s = FigureSizeSetting(width: s.width * k, height: s.height * k, unit: unit)
        look.wrappedValue.size = s
    }

    private func lookArg(_ look: FigureLook) -> [String: Any] {
        var out: [String: Any] = ["font": look.font, "text_size": look.text_size, "transparent": look.transparent, "ppi": look.ppi]
        if let s = look.size {
            out["size"] = ["width": s.width, "height": s.height, "unit": s.unit]
        } else {
            out["size"] = NSNull()
        }
        return out
    }

    private func refresh() async {
        guard let look else { return }
        try? await Task.sleep(nanoseconds: 250_000_000)
        guard !Task.isCancelled else { return }
        var args = plot.args
        args["format"] = "png"
        args["look"] = lookArg(look)
        args["preview"] = true
        if let v = plot.viewArg { args["view"] = v }
        if let p: PlotPreview = try? await Engine.call("export_plot", args), let data = Data(base64Encoded: p.png) {
            preview = UIImage(data: data)
        }
    }

    private func save() async {
        guard let look else { return }
        let base = plot.title
        let out = temporaryFile("\(base.isEmpty ? "Plot" : base).\(format)")
        var args = plot.args
        args["path"] = out.path
        args["format"] = format
        args["look"] = lookArg(look)
        args["keep"] = true
        if let v = plot.viewArg { args["view"] = v }
        do {
            let _: WrittenPath = try await Engine.call("export_plot", args)
            pending = PendingExport(url: out)
        } catch {
            library.failure = error.localizedDescription
        }
    }
}

/// A side of the figure, typed in its unit.
private struct SideField: View {
    let label: String
    let value: Double
    let unit: String
    let set: (Double) -> Void
    @State private var text = ""
    @FocusState private var focused: Bool

    var body: some View {
        HStack {
            Text(label)
            Spacer()
            TextField(label, text: $text)
                .keyboardType(.decimalPad)
                .multilineTextAlignment(.trailing)
                .frame(maxWidth: 90)
                .focused($focused)
                .onSubmit(commit)
                .onChange(of: focused) { f in if !f { commit() } }
            Text(unit).foregroundStyle(Color.secondary)
        }
        .onAppear { text = Self.format(value) }
        .onChange(of: value) { v in if !focused { text = Self.format(v) } }
    }

    private func commit() {
        // Left as shown: the value keeps the digits the field rounds.
        guard text != Self.format(value) else { return }
        if let v = TypedNumber.parse(text), v > 0 { set(v) } else { text = Self.format(value) }
    }

    static func format(_ v: Double) -> String { String(format: v >= 10 ? "%.0f" : "%.2f", v) }
}
