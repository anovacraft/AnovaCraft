// The Response Explorer: one panel per factor showing the predicted
// response (with its confidence band) as that factor varies while the
// others stay at their settings. Each panel's setting line follows the
// finger (tap, or press and drag), and a slider or level picker under it
// sets the same value; every panel and the prediction update together.
// All panels share one vertical scale, so effects compare directly. The
// panels do not pan or zoom. A continuous factor's value can also be typed
// (tap the number by its slider); Reset settings returns to the starting
// settings, and the share menu saves every panel as one figure.

import SwiftUI

struct ExplorerSection: View {
    let table: String
    let report: Int
    /// Changes when the report's rows or options change, to fit again.
    let revision: Int
    /// The card's heading ("Response Explorer", "Curve Explorer", …).
    @Binding var title: String
    /// Hears the factor settings after each change (the 3-D profiler
    /// follows them).
    var onSettings: ([Double]) -> Void = { _ in }
    @State private var data: ExplorerData?
    @State private var failure: String?
    @State private var pending: (Int, Double)?
    @State private var busy = false

    var body: some View {
        Group {
            if let data {
                VStack(alignment: .leading, spacing: 14) {
                    HStack(alignment: .top, spacing: 4) {
                        prediction(data)
                        Spacer(minLength: 8)
                        Button("Reset settings") { reset(data) }
                            .font(.footnote)
                            .disabled(data.defaults == nil || data.defaults == data.settings)
                        FigureSaveMenu(name: data.title) { path in
                            try await Engine.run("explorer_figure", ["table": table, "report": report,
                                                                     "settings": data.settings, "path": path])
                        }
                    }
                    ForEach(data.factors.indices, id: \.self) { j in
                        if j < data.panels.count {
                            FactorPanel(factor: data.factors[j], panel: data.panels[j],
                                        setting: j < data.settings.count ? data.settings[j] : 0) { set(j, $0) }
                        }
                    }
                    if let note = data.note, !note.isEmpty {
                        Text(note).font(.footnote).foregroundStyle(Color.secondary)
                    }
                }
            } else if let failure {
                Text(failure).font(.footnote).foregroundStyle(Color.secondary)
            } else {
                ProgressView().frame(maxWidth: .infinity, minHeight: 120)
            }
        }
        .task(id: revision) { await load(settings: data?.settings, set: nil) }
    }

    private func prediction(_ d: ExplorerData) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(d.response).font(.caption).foregroundStyle(Color.secondary)
            HStack(alignment: .firstTextBaseline, spacing: 8) {
                Text(d.predicted.map(Self.format) ?? "—")
                    .font(.title3.weight(.semibold).monospacedDigit())
                if let i = d.interval, i.count == 2, let lo = i[0], let hi = i[1] {
                    let level = d.level.map { "\(Int(($0 * 100).rounded()))% " } ?? ""
                    Text("\(level)CI \(Self.format(lo)) to \(Self.format(hi))")
                        .font(.footnote.monospacedDigit())
                        .foregroundStyle(Color.secondary)
                }
            }
        }
        .accessibilityElement(children: .combine)
    }

    static func format(_ v: Double) -> String {
        let a = abs(v)
        let s = a != 0 && (a >= 1e6 || a < 1e-3) ? String(format: "%.4g", v) : String(format: "%.4f", v)
            .replacingOccurrences(of: #"(\.\d*?)0+$"#, with: "$1", options: .regularExpression)
            .replacingOccurrences(of: #"\.$"#, with: "", options: .regularExpression)
        return s.replacingOccurrences(of: "-", with: "−")
    }

    /// Back to the starting settings.
    private func reset(_ d: ExplorerData) {
        guard let defaults = d.defaults else { return }
        Task { await load(settings: defaults, set: nil) }
    }

    /// Move factor `j` to `value`; while a step is computing, only the
    /// latest move waits.
    private func set(_ j: Int, _ value: Double) {
        pending = (j, value)
        guard !busy else { return }
        Task { await drain() }
    }

    private func drain() async {
        busy = true
        while let next = pending {
            pending = nil
            await load(settings: data?.settings, set: next)
        }
        busy = false
    }

    private func load(settings: [Double]?, set: (Int, Double)?) async {
        var args: [String: Any] = ["table": table, "report": report]
        if let settings { args["settings"] = settings }
        if let set { args["set"] = ["factor": set.0, "value": set.1] }
        do {
            let reply: ExplorerReply = try await Engine.call("explorer", args)
            if let e = reply.explorer {
                data = e
                failure = nil
                onSettings(e.settings)
                if title != e.title { title = e.title }
            } else { failure = "The model has no factors to explore." }
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// One factor's panel, with its setting line under the finger and a
/// slider or level picker (left out where several panels of one factor
/// share a control, as in the linked explorer).
struct FactorPanel: View {
    let factor: ExplorerFactor
    let panel: PanelData
    let setting: Double
    var height: CGFloat = 170
    var showsControl = true
    let change: (Double) -> Void
    @Environment(\.colorScheme) private var scheme
    @State private var dragging = false
    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            GeometryReader { g in
                let geo = geometry(g.size)
                Canvas { ctx, size in
                    let painter = PanelPainter(panel: panel, geo: geo, scheme: scheme, image: nil)
                    let yTicks = AxisTicks(range: panel.yRange, labelled: nil, time: nil, flip: false, target: 4)
                    let xTicks = AxisTicks(range: panel.xRange, labelled: panel.x_ticks, time: nil, flip: false, target: 4)
                    painter.drawChrome(&ctx, xTicks: xTicks, yTicks: yTicks, size: size)
                    painter.drawMarks(&ctx)
                }
                .contentShape(Rectangle())
                .gesture(SpatialTapGesture().onEnded { e in pick(geo.dx(e.location.x)) })
                .modifier(PlotDrags(
                    gesture: LongPressGesture(minimumDuration: PlotDrags<DragGesture>.hold, maximumDistance: 8)
                        .sequenced(before: DragGesture(minimumDistance: 0))
                        .onChanged { v in
                            if case .second(true, let d?) = v { dragging = true; pick(geo.dx(d.location.x)) }
                        }
                        .onEnded { _ in dragging = false },
                    exclusive: false,
                    onChange: { d in dragging = true; pick(geo.dx(d.location.x)) },
                    onEnd: { _, _ in dragging = false }))
                .preference(key: PlotDragging.self, value: dragging)
            }
            .frame(height: height)
            .accessibilityElement()
            .accessibilityLabel("\(factor.name) setting")
            .accessibilityValue(valueText)
            .accessibilityAdjustableAction { direction in
                switch direction {
                case .increment: nudge(1)
                case .decrement: nudge(-1)
                @unknown default: break
                }
            }
            if showsControl {
                FactorControl(factor: factor, setting: setting, change: change)
            }
        }
    }

    private var valueText: String {
        if factor.kind == "categorical", let levels = factor.levels {
            let i = Int(setting.rounded())
            return i >= 0 && i < levels.count ? levels[i] : ""
        }
        return ExplorerSection.format(setting)
    }

    private func nudge(_ sign: Double) {
        if factor.kind == "categorical", let levels = factor.levels {
            change(min(max(setting.rounded() + sign, 0), Double(levels.count - 1)))
        } else if let r = factor.range, r.count == 2 {
            change(min(max(setting + sign * (r[1] - r[0]) / 20, r[0]), r[1]))
        }
    }

    private func pick(_ x: Double) {
        if factor.kind == "categorical", let levels = factor.levels {
            // Levels sit at 1, 2, … on the axis.
            change(min(max((x - 1).rounded(), 0), Double(levels.count - 1)))
        } else {
            change(x)
        }
    }

    private func geometry(_ size: CGSize) -> PlotGeometry {
        let left: CGFloat = 20 + 44
        let bottom: CGFloat = 38
        let rect = CGRect(x: left, y: 6, width: max(size.width - left - 8, 40), height: max(size.height - bottom - 6, 40))
        return PlotGeometry(plot: rect, vx: panel.xRange, vy: panel.yRange)
    }
}

/// A factor's slider (with its value, which can be typed) or level picker.
struct FactorControl: View {
    let factor: ExplorerFactor
    let setting: Double
    let change: (Double) -> Void
    @State private var sliding: Double?
    @State private var typing = false
    @State private var typed = ""

    @ViewBuilder var body: some View {
        if factor.kind == "categorical", let levels = factor.levels {
            let binding = Binding(get: { Int(setting.rounded()) }, set: { change(Double($0)) })
            if levels.count <= 4 {
                Picker(factor.name, selection: binding) {
                    ForEach(levels.indices, id: \.self) { Text(levels[$0]).tag($0) }
                }
                .pickerStyle(.segmented)
            } else {
                Picker(factor.name, selection: binding) {
                    ForEach(levels.indices, id: \.self) { Text(levels[$0]).tag($0) }
                }
                .pickerStyle(.menu)
            }
        } else if let r = factor.range, r.count == 2, r[1] > r[0] {
            HStack(spacing: 10) {
                Text(factor.name).font(.footnote).lineLimit(1)
                Slider(value: Binding(get: { sliding ?? setting }, set: { sliding = $0; change($0) }), in: r[0]...r[1]) { editing in
                    if !editing { sliding = nil }
                }
                .accessibilityLabel(factor.name)
                Button {
                    typed = ExplorerSection.format(setting).replacingOccurrences(of: "−", with: "-")
                    typing = true
                } label: {
                    Text(ExplorerSection.format(sliding ?? setting))
                        .font(.footnote.monospacedDigit())
                        .foregroundStyle(Color.primary)
                        .frame(minWidth: 56, alignment: .trailing)
                        .padding(.vertical, 4)
                        .overlay(alignment: .bottom) { Rectangle().fill(Color.secondary.opacity(0.5)).frame(height: 1) }
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Type the value of \(factor.name)")
                .alert(factor.name, isPresented: $typing) {
                    TextField("Value", text: $typed)
                        .keyboardType(.numbersAndPunctuation)
                    Button("Set") { commit(r) }
                    Button("Cancel", role: .cancel) {}
                } message: {
                    Text("\(ExplorerSection.format(r[0])) to \(ExplorerSection.format(r[1]))")
                }
            }
        }
    }

    private func commit(_ r: [Double]) {
        guard let v = TypedNumber.parse(typed) else { return }
        change(min(max(v, r[0]), r[1]))
    }
}
