// A report plot's own settings on the iPhone, kept in the report's plot
// styles exactly as the desktop keeps them (crates/app-agent/src/phone/
// plot_settings.rs): titles, axis ranges, tick spacing, grid lines, number
// format, the key, and reference lines and bands. Also Copy plot style and
// Paste plot style, the columns listed for a tapped point, and the plot
// menu items each plot card offers (PlotMenuItems), whose sheets one
// modifier on the report page shows (plotTools).

import SwiftUI

// MARK: - What the engine answers

struct PlotAxisSettings: Codable, Equatable {
    var title: String?
    var default_title: String
    var show_title: Bool
    var min: Double?
    var max: Double?
    var step: Double?
    var minor: String
    var grid: String
    var tick_labels: Bool
    var tick_marks: Bool
    var direction: String
    var format: String
    var digits: Int?
}

/// A reference value: a typed number or a statistic of the plotted data.
enum ReferenceValue: Codable, Equatable {
    case fixed(Double)
    case stat(String, Double?)

    init(from decoder: Decoder) throws {
        if let v = try? decoder.singleValueContainer().decode(Double.self) {
            self = .fixed(v)
            return
        }
        struct Stat: Decodable { let stat: String; let parameter: Double? }
        let s = try Stat(from: decoder)
        self = .stat(s.stat, s.parameter)
    }

    func encode(to encoder: Encoder) throws {
        switch self {
        case let .fixed(v):
            var c = encoder.singleValueContainer()
            try c.encode(v)
        case let .stat(key, parameter):
            struct Stat: Encodable { let stat: String; let parameter: Double? }
            try Stat(stat: key, parameter: parameter).encode(to: encoder)
        }
    }
}

struct ReferenceLineSetting: Codable, Equatable {
    var orientation = "horizontal"
    var value = ReferenceValue.fixed(0)
    var label = ""
    var show_value = true
    var color: String?
    var width = 1.5
    var pattern = "dashed"
    var scope = "whole"
}

struct ReferenceBandSetting: Codable, Equatable {
    var orientation = "horizontal"
    var from = ReferenceValue.fixed(0)
    var to = ReferenceValue.fixed(1)
    var label = ""
    var color: String?
    var opacity = 0.18
    var edges = true
    var edge_labels = true
    var scope = "whole"
}

struct ReferenceSettings: Codable, Equatable {
    var lines: [ReferenceLineSetting]
    var bands: [ReferenceBandSetting]
}

struct FigureSizeSetting: Codable, Equatable {
    var width: Double
    var height: Double
    /// "mm" or "in".
    var unit: String
}

struct FigureLook: Codable, Equatable {
    /// "sans" or "serif".
    var font: String
    var text_size: Double
    var transparent: Bool
    var ppi: Double
    var size: FigureSizeSetting?
}

struct ReferenceStatChoice: Codable, Hashable {
    let key: String
    let label: String
    let parameter: Double?
}

struct PlotSettingsData: Codable, Equatable {
    var title: String?
    var default_title: String
    var show_title: Bool
    var show_key: Bool
    var equal_scale: Bool
    var x: PlotAxisSettings
    var y: PlotAxisSettings
    var reference: ReferenceSettings
    /// The plot can carry reference lines (one x–y panel).
    var xy: Bool
    var export: FigureLook
    var changed: Bool
    var stats: [ReferenceStatChoice]
}

/// A value as JSON, or null.
private func orNull<T>(_ v: T?) -> Any { v.map { $0 as Any } ?? NSNull() }

/// The members `set_plot_settings` reads (cleared titles and ranges as null).
private func settingsArg(_ s: PlotSettingsData) -> [String: Any] {
    func axis(_ a: PlotAxisSettings) -> [String: Any] {
        ["title": orNull(a.title), "show_title": a.show_title, "min": orNull(a.min), "max": orNull(a.max),
         "step": orNull(a.step), "minor": a.minor, "grid": a.grid, "tick_labels": a.tick_labels,
         "tick_marks": a.tick_marks, "direction": a.direction, "format": a.format, "digits": a.digits ?? 1]
    }
    return ["title": orNull(s.title), "show_title": s.show_title, "show_key": s.show_key,
            "equal_scale": s.equal_scale, "x": axis(s.x), "y": axis(s.y), "reference": plain(s.reference)]
}

/// `value` as JSON.
private func plain<T: Encodable>(_ value: T) -> Any {
    guard let data = try? JSONEncoder().encode(value),
          let any = try? JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed]) else { return NSNull() }
    return any
}

// MARK: - Plot tools: requests from menus, sheets on the page

/// One plot of a report.
struct PlotRef: Identifiable, Equatable {
    let table: String
    let report: Int
    let section: Int
    let title: String
    /// The axis ranges shown now (nil: fitted to the data).
    let view: Viewport?
    /// The tables of its project (for pasting a style onto every plot).
    var tables: [String] = []
    var id: String { "\(table)/\(report)/\(section)" }

    /// This plot showing `view`.
    func showing(_ view: Viewport?) -> PlotRef {
        PlotRef(table: table, report: report, section: section, title: title, view: view, tables: tables)
    }

    var args: [String: Any] { ["table": table, "report": report, "section": section] }

    /// `view` as the engine reads it.
    var viewArg: [Double]? {
        view.map { [$0.x.lowerBound, $0.x.upperBound, $0.y.lowerBound, $0.y.upperBound] }
    }
}

/// A copied plot style, until another is copied.
struct CopiedPlotStyle {
    let style: Any
    let from: String
}

@MainActor
final class PlotTools: ObservableObject {
    static let shared = PlotTools()

    enum Sheet: Identifiable {
        case settings(PlotRef)
        case save(PlotRef)
        case paste(PlotRef)
        case columns(String)

        var id: String {
            switch self {
            case let .settings(p): return "settings \(p.id)"
            case let .save(p): return "save \(p.id)"
            case let .paste(p): return "paste \(p.id)"
            case let .columns(t): return "columns \(t)"
            }
        }
    }

    /// Where a menu asked for the sheet: the report page or a full-screen
    /// plot over it (each shows only its own).
    enum Host { case page, fullScreen }

    @Published var sheet: Sheet?
    @Published var host = Host.page
    @Published var copied: CopiedPlotStyle?
    @Published var notice: String?

    func copyStyle(_ plot: PlotRef) async {
        struct Copied: Decodable {
            let from: String
        }
        do {
            let data = try await Engine.raw("copy_plot_style", plot.args)
            let object = try JSONSerialization.jsonObject(with: data) as? [String: Any]
            let from = try JSONDecoder().decode(Copied.self, from: data).from
            if let style = object?["style"] {
                copied = CopiedPlotStyle(style: style, from: from)
                notice = "Plot style copied."
            }
        } catch {
            notice = error.localizedDescription
        }
    }
}

extension Engine {
    /// The raw JSON answer of `command`, for answers kept as they are.
    static func raw(_ command: String, _ args: [String: Any] = [:]) async throws -> Data {
        let json = try JSONSerialization.data(withJSONObject: args)
        let argsText = String(data: json, encoding: .utf8) ?? "{}"
        return try await Task.detached(priority: .userInitiated) {
            try callNow(command, argsText)
        }.value
    }
}

/// How a drag inside a plot selects rows.
enum PlotSelectionShape: String {
    case box, lasso
    static let storageKey = "plotSelectionShape"
}

/// The plot items of a plot card's ⋯ menu.
struct PlotMenuItems: View {
    let plot: PlotRef
    var host = PlotTools.Host.page
    @ObservedObject private var tools = PlotTools.shared
    @AppStorage(PlotSelectionShape.storageKey) private var shape = PlotSelectionShape.box.rawValue

    var body: some View {
        Section {
            Button("Copy plot") { tools.host = host; Task { await copyPlot(plot) } }
            Button("Save plot as…") { show(.save(plot)) }
            AddToFigureButton(table: plot.table, report: plot.report, section: plot.title)
        }
        Section {
            Button("Plot settings…") { show(.settings(plot)) }
            Button("Copy plot style") { tools.host = host; Task { await tools.copyStyle(plot) } }
            if tools.copied != nil {
                Button("Paste plot style…") { show(.paste(plot)) }
            }
        }
        Section {
            Picker("Selection shape", selection: $shape) {
                Text("Box").tag(PlotSelectionShape.box.rawValue)
                Text("Lasso").tag(PlotSelectionShape.lasso.rawValue)
            }
            Button("Columns shown for a tapped point…") { show(.columns(plot.table)) }
        }
    }

    private func show(_ sheet: PlotTools.Sheet) {
        tools.host = host
        tools.sheet = sheet
    }
}

/// Put the plot on the clipboard as PNG and PDF, drawn as its saved look
/// says, so other apps paste whichever they read.
@MainActor
func copyPlot(_ plot: PlotRef) async {
    struct Copied: Decodable { let png: String; let pdf: String }
    var args = plot.args
    args["formats"] = ["png", "pdf"]
    if let v = plot.viewArg { args["view"] = v }
    do {
        let c: Copied = try await Engine.call("export_plot", args)
        guard let png = Data(base64Encoded: c.png), let pdf = Data(base64Encoded: c.pdf) else { return }
        UIPasteboard.general.setItems([["public.png": png, "com.adobe.pdf": pdf]])
        PlotTools.shared.notice = "Plot copied."
    } catch {
        PlotTools.shared.notice = error.localizedDescription
    }
}

extension View {
    /// The sheets of the plot menu items, on a report page or a full-screen
    /// plot (`host`); `changed` runs after a plot's settings change, so the
    /// page draws them.
    func plotTools(host: PlotTools.Host = .page, changed: @escaping () -> Void) -> some View {
        modifier(PlotToolSheets(host: host, changed: changed))
    }
}

private struct PlotToolSheets: ViewModifier {
    @EnvironmentObject private var library: Library
    let host: PlotTools.Host
    let changed: () -> Void
    @ObservedObject private var tools = PlotTools.shared

    func body(content: Content) -> some View {
        content
            .sheet(item: Binding(get: { tools.host == host ? tools.sheet : nil }, set: { tools.sheet = $0 })) { sheet in
                Group {
                    switch sheet {
                    case let .settings(plot):
                        PlotSettingsSheet(plot: plot, changed: changed)
                    case let .save(plot):
                        SavePlotSheet(plot: plot)
                    case let .paste(plot):
                        PasteStyleSheet(plot: plot, changed: changed)
                    case let .columns(table):
                        PointColumnsSheet(table: table)
                    }
                }
                .environmentObject(library)
            }
            .alert(tools.notice ?? "", isPresented: Binding(get: { tools.notice != nil && tools.host == host },
                                                           set: { if !$0 { tools.notice = nil } })) {
                Button("OK", role: .cancel) {}
            }
    }
}

// MARK: - Plot settings

struct PlotSettingsSheet: View {
    let plot: PlotRef
    let changed: () -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var settings: PlotSettingsData?
    @State private var loaded: PlotSettingsData?
    @State private var failure: String?
    @State private var editingLine: Int?
    @State private var editingBand: Int?

    var body: some View {
        NavigationStack {
            Group {
                if let binding = Binding($settings) {
                    form(binding)
                } else if let failure {
                    Text(failure).foregroundStyle(Color.secondary).padding(32)
                } else {
                    ProgressView()
                }
            }
            .navigationTitle("Plot settings")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { Task { await apply() } }.disabled(settings == nil)
                }
            }
        }
        .task { await load() }
    }

    private func form(_ s: Binding<PlotSettingsData>) -> some View {
        Form {
            Section("Title") {
                Toggle("Show title", isOn: s.show_title)
                OptionalTextField(label: "Title", placeholder: s.wrappedValue.default_title, text: s.title)
            }
            AxisSettingsSection(heading: "Horizontal axis", axis: s.x)
            AxisSettingsSection(heading: "Vertical axis", axis: s.y)
            Section {
                Toggle("Show key", isOn: s.show_key)
                Toggle("Equal scale on both axes", isOn: s.equal_scale)
            }
            if s.wrappedValue.xy {
                Section("Reference lines") {
                    ForEach(s.wrappedValue.reference.lines.indices, id: \.self) { i in
                        Button { editingLine = i } label: {
                            Text(lineText(s.wrappedValue.reference.lines[i], stats: s.wrappedValue.stats))
                                .foregroundStyle(Color.primary)
                        }
                    }
                    .onDelete { s.wrappedValue.reference.lines.remove(atOffsets: $0) }
                    Button {
                        s.wrappedValue.reference.lines.append(ReferenceLineSetting())
                        editingLine = s.wrappedValue.reference.lines.count - 1
                    } label: { RowLabel("Add line", icon: "plus") }
                }
                Section("Reference bands") {
                    ForEach(s.wrappedValue.reference.bands.indices, id: \.self) { i in
                        Button { editingBand = i } label: {
                            Text(bandText(s.wrappedValue.reference.bands[i], stats: s.wrappedValue.stats))
                                .foregroundStyle(Color.primary)
                        }
                    }
                    .onDelete { s.wrappedValue.reference.bands.remove(atOffsets: $0) }
                    Button {
                        s.wrappedValue.reference.bands.append(ReferenceBandSetting())
                        editingBand = s.wrappedValue.reference.bands.count - 1
                    } label: { RowLabel("Add band", icon: "plus") }
                }
            }
            if s.wrappedValue.changed {
                Section {
                    Button("Reset plot settings", role: .destructive) { Task { await reset() } }
                }
            }
        }
        .sheet(item: Binding(get: { editingLine.map(IndexItem.init) }, set: { editingLine = $0?.id })) { item in
            if item.id < s.wrappedValue.reference.lines.count {
                ReferenceLineEditor(line: s.reference.lines[item.id], stats: s.wrappedValue.stats)
            }
        }
        .sheet(item: Binding(get: { editingBand.map(IndexItem.init) }, set: { editingBand = $0?.id })) { item in
            if item.id < s.wrappedValue.reference.bands.count {
                ReferenceBandEditor(band: s.reference.bands[item.id], stats: s.wrappedValue.stats)
            }
        }
    }

    private func load() async {
        do {
            let s: PlotSettingsData = try await Engine.call("plot_settings", plot.args)
            settings = s
            loaded = s
        } catch {
            failure = error.localizedDescription
        }
    }

    private func apply() async {
        guard let settings else { return }
        guard settings != loaded else { dismiss(); return }
        var args = plot.args
        args["settings"] = settingsArg(settings)
        do {
            try await Engine.run("set_plot_settings", args)
            changed()
            dismiss()
        } catch {
            ErrorAlert.show(error.localizedDescription)
        }
    }

    private func reset() async {
        do {
            try await Engine.run("reset_plot_settings", plot.args)
            changed()
            dismiss()
        } catch {
            ErrorAlert.show(error.localizedDescription)
        }
    }
}

private struct IndexItem: Identifiable { let id: Int }

/// "Horizontal at 12.5", "Vertical at mean".
private func valueText(_ v: ReferenceValue, stats: [ReferenceStatChoice]) -> String {
    switch v {
    case let .fixed(x): return Ticks.label(x, step: x == 0 ? 1 : pow(10, floor(log10(abs(x)))) / 100)
    case let .stat(key, p):
        let label = stats.first { $0.key == key }?.label ?? key
        return p.map { "\(label) (\(Ticks.label($0, step: 0.01)))" } ?? label
    }
}

private func lineText(_ l: ReferenceLineSetting, stats: [ReferenceStatChoice]) -> String {
    let at = "\(l.orientation == "vertical" ? "Vertical" : "Horizontal") at \(valueText(l.value, stats: stats))"
    return l.label.isEmpty ? at : "\(l.label): \(at)"
}

private func bandText(_ b: ReferenceBandSetting, stats: [ReferenceStatChoice]) -> String {
    let span = "\(valueText(b.from, stats: stats)) to \(valueText(b.to, stats: stats))"
    let at = "\(b.orientation == "vertical" ? "Vertical" : "Horizontal"), \(span)"
    return b.label.isEmpty ? at : "\(b.label): \(at)"
}

/// One axis's settings.
private struct AxisSettingsSection: View {
    let heading: String
    @Binding var axis: PlotAxisSettings

    var body: some View {
        Section(heading) {
            Toggle("Show axis title", isOn: $axis.show_title)
            OptionalTextField(label: "Axis title", placeholder: axis.default_title, text: $axis.title)
            OptionalNumberField(label: "Minimum", value: $axis.min)
            OptionalNumberField(label: "Maximum", value: $axis.max)
            OptionalNumberField(label: "Tick spacing", value: $axis.step)
            Picker("Grid lines", selection: $axis.grid) {
                Text("None").tag("none")
                Text("Major").tag("major")
                Text("Major and minor").tag("major-and-minor")
            }
            Picker("Minor ticks", selection: $axis.minor) {
                Text("None").tag("none")
                Text("Automatic").tag("auto")
                if axis.minor == "custom" { Text("As set on the desktop").tag("custom") }
            }
            Picker("Tick marks", selection: $axis.direction) {
                Text("Inside").tag("inside")
                Text("Outside").tag("outside")
                Text("Both").tag("both")
            }
            Toggle("Tick labels", isOn: $axis.tick_labels)
            Picker("Number format", selection: $axis.format) {
                Text("Automatic").tag("auto")
                Text("Decimals").tag("decimals")
                Text("Percent").tag("percent")
                Text("Scientific").tag("scientific")
            }
            if axis.format != "auto" {
                Stepper("Digits: \(axis.digits ?? 1)", value: Binding(get: { axis.digits ?? 1 }, set: { axis.digits = $0 }), in: 0...10)
            }
        }
    }
}

/// A text that may be left empty for its default (shown as the placeholder).
struct OptionalTextField: View {
    let label: String
    let placeholder: String
    @Binding var text: String?

    var body: some View {
        TextField(label, text: Binding(get: { text ?? "" }, set: { text = $0.isEmpty ? nil : $0 }),
                  prompt: Text(placeholder.isEmpty ? label : placeholder))
            .accessibilityLabel(label)
    }
}

/// A number that may be left empty (automatic).
struct OptionalNumberField: View {
    let label: String
    @Binding var value: Double?
    @State private var text = ""
    @FocusState private var focused: Bool

    var body: some View {
        HStack {
            Text(label)
            Spacer()
            TextField("Automatic", text: $text)
                .focused($focused)
                .keyboardType(.numbersAndPunctuation)
                .multilineTextAlignment(.trailing)
                .frame(maxWidth: 130)
                .onChange(of: text) { t in
                    if t.trimmingCharacters(in: .whitespaces).isEmpty { value = nil } else if let v = TypedNumber.parse(t) { value = v }
                }
                .accessibilityLabel(label)
        }
        .onAppear { text = value.map(Self.format) ?? "" }
        // A value set elsewhere shows, but not while this one is typed.
        .onChange(of: value) { v in if !focused, v != TypedNumber.parse(text) { text = v.map(Self.format) ?? "" } }
        .onChange(of: focused) { f in if !f, value != TypedNumber.parse(text) { text = value.map(Self.format) ?? "" } }
    }

    static func format(_ v: Double) -> String {
        v == v.rounded() && abs(v) < 1e15 ? String(Int(v)) : TypedNumber.text(v)
    }
}

// MARK: - Reference lines and bands

/// Where a reference value comes from, for its picker.
private struct ReferenceValuePicker: View {
    let label: String
    @Binding var value: ReferenceValue
    let stats: [ReferenceStatChoice]

    private var source: Binding<String> {
        Binding(get: {
            if case let .stat(key, _) = value { return key }
            return "value"
        }, set: { key in
            if key == "value" {
                value = .fixed(0)
            } else {
                value = .stat(key, stats.first { $0.key == key }?.parameter)
            }
        })
    }

    var body: some View {
        Picker(label, selection: source) {
            Text("Typed value").tag("value")
            ForEach(stats, id: \.key) { s in Text(s.label).tag(s.key) }
        }
        switch value {
        case .fixed:
            OptionalNumberField(label: "Value", value: Binding(get: {
                if case let .fixed(v) = value { return v }
                return nil
            }, set: { value = .fixed($0 ?? 0) }))
        case let .stat(key, p):
            if p != nil || stats.first(where: { $0.key == key })?.parameter != nil {
                OptionalNumberField(label: key == "quantile" ? "Proportion" : "Standard deviations",
                                    value: Binding(get: { p }, set: { value = .stat(key, $0) }))
                    .id(key)
            }
        }
    }
}

/// Colours offered for reference lines and bands (nil: the plot's own).
private let referenceColors: [(String, String?)] = [
    ("Automatic", nil), ("Red", "#c0392b"), ("Orange", "#d9822b"), ("Green", "#1e8a4c"),
    ("Blue", "#2463b5"), ("Purple", "#6d28d9"), ("Grey", "#6b7280"), ("Black", "#111111"),
]

private struct ColorPickerRow: View {
    @Binding var color: String?

    var body: some View {
        Picker("Colour", selection: Binding(get: { color ?? "" }, set: { color = $0.isEmpty ? nil : $0 })) {
            ForEach(referenceColors, id: \.0) { name, hex in Text(name).tag(hex ?? "") }
            if let color, !referenceColors.contains(where: { $0.1 == color }) { Text(color).tag(color) }
        }
    }
}

private struct ReferenceLineEditor: View {
    @Binding var line: ReferenceLineSetting
    let stats: [ReferenceStatChoice]
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            Form {
                Picker("Direction", selection: $line.orientation) {
                    Text("Horizontal").tag("horizontal")
                    Text("Vertical").tag("vertical")
                }
                ReferenceValuePicker(label: "At", value: $line.value, stats: stats)
                TextField("Label", text: $line.label)
                Toggle("Show the value", isOn: $line.show_value)
                ColorPickerRow(color: $line.color)
                Picker("Pattern", selection: $line.pattern) {
                    Text("Solid").tag("solid")
                    Text("Dashed").tag("dashed")
                    Text("Dotted").tag("dotted")
                    Text("Dash-dot").tag("dash-dot")
                }
                Stepper("Width: \(String(format: "%.1f", line.width))", value: $line.width, in: 0.5...6, step: 0.5)
            }
            .navigationTitle("Reference line")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } } }
        }
    }
}

private struct ReferenceBandEditor: View {
    @Binding var band: ReferenceBandSetting
    let stats: [ReferenceStatChoice]
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            Form {
                Picker("Direction", selection: $band.orientation) {
                    Text("Horizontal").tag("horizontal")
                    Text("Vertical").tag("vertical")
                }
                Section("From") { ReferenceValuePicker(label: "From", value: $band.from, stats: stats) }
                Section("To") { ReferenceValuePicker(label: "To", value: $band.to, stats: stats) }
                Section {
                    TextField("Label", text: $band.label)
                    ColorPickerRow(color: $band.color)
                    HStack {
                        Text("Opacity")
                        Slider(value: $band.opacity, in: 0.05...0.8)
                    }
                    Toggle("Edge lines", isOn: $band.edges)
                    Toggle("Edge values", isOn: $band.edge_labels)
                }
            }
            .navigationTitle("Reference band")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } } }
        }
    }
}

// MARK: - Paste plot style

struct PasteStyleSheet: View {
    let plot: PlotRef
    let changed: () -> Void
    @ObservedObject private var tools = PlotTools.shared
    @Environment(\.dismiss) private var dismiss
    @State private var ranges = false
    @State private var axes = true
    @State private var text = true
    @State private var reference = false
    @State private var key = true
    @State private var onto = "plot"

    var body: some View {
        NavigationStack {
            Form {
                if let from = tools.copied?.from {
                    Section { LabeledContent("Copied from", value: from) }
                }
                Section("Paste") {
                    Toggle("Axis ranges", isOn: $ranges)
                    Toggle("Ticks, grid and spines", isOn: $axes)
                    Toggle("Font and size", isOn: $text)
                    Toggle("Reference lines", isOn: $reference)
                    Toggle("Key", isOn: $key)
                }
                Section("Onto") {
                    Picker("Onto", selection: $onto) {
                        Text("This plot").tag("plot")
                        Text("Every plot in this report").tag("report")
                        Text(plot.tables.count > 1 ? "Every plot in the project" : "Every plot of this table").tag("tables")
                    }
                    .pickerStyle(.inline)
                    .labelsHidden()
                }
            }
            .navigationTitle("Paste plot style")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Paste") { Task { await paste() } }
                        .disabled(!(ranges || axes || text || reference || key) || tools.copied == nil)
                }
            }
        }
    }

    private func paste() async {
        guard let style = tools.copied?.style else { return }
        var args = plot.args
        args["style"] = style
        args["parts"] = ["ranges": ranges, "axes": axes, "text": text, "reference": reference, "key": key]
        args["onto"] = onto
        args["tables"] = plot.tables.isEmpty ? [plot.table] : plot.tables
        do {
            try await Engine.run("paste_plot_style", args)
            changed()
            dismiss()
        } catch {
            ErrorAlert.show(error.localizedDescription)
        }
    }
}

// MARK: - Columns listed for a tapped point

struct HoverColumn: Decodable, Hashable { let name: String; let on: Bool }
private struct HoverColumns: Decodable { let columns: [HoverColumn] }

struct PointColumnsSheet: View {
    let table: String
    @Environment(\.dismiss) private var dismiss
    @State private var columns: [HoverColumn] = []

    var body: some View {
        NavigationStack {
            List(columns, id: \.name) { c in
                Toggle(c.name, isOn: Binding(get: { c.on }, set: { on in Task { await set(c.name, on) } }))
            }
            .navigationTitle("Columns for a tapped point")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } } }
        }
        .task {
            if let c: HoverColumns = try? await Engine.call("hover_columns", ["table": table]) { columns = c.columns }
        }
    }

    private func set(_ name: String, _ on: Bool) async {
        do {
            let c: HoverColumns = try await Engine.call("set_hover_column", ["table": table, "column": name, "on": on])
            columns = c.columns
        } catch {
            ErrorAlert.show(error.localizedDescription)
        }
    }
}
