// The interactive parts of a several-responses report, as cards after its
// sections: the linked Response Explorer (each factor's panel for every
// response and the overall desirability, one control moving all of them),
// the goals, the constraints on the factors, and the simulation setup.
// Changes are saved with the report, which then computes again (its Best
// Settings and simulation sections follow).
//
// As on the desktop (CLAUDE.md rule 5), the best settings come from the
// search, and the constraints are typed in their own card only; nothing
// draws or lists them beside the suggested settings.

import SwiftUI

struct SeveralData: Decodable {
    struct GoalData: Decodable, Equatable {
        var goal: String
        var low: Double?
        var high: Double?
        var target: Double?
        var importance: Double
        var shape: Double
        var shape_above: Double
    }
    struct Variation: Decodable, Equatable {
        var variation: String
        var spread: Double
    }
    struct SimulationData: Decodable, Equatable {
        var runs: Int
        var seed: UInt64
        var factors: [Variation]
        var noise: [Double]
        var limits: [[Double?]]
        var region: [[Double]]?
    }
    struct Row: Decodable {
        let response: String
        let predicted: Double?
        let interval: [Double?]?
        let panels: [PanelData]
    }

    let responses: [String]
    let factors: [ExplorerFactor]
    let settings: [Double]
    let defaults: [Double]
    let predicted: [Double?]
    let desirability: [Double?]
    let overall: Double?
    let has_goal: Bool
    let goals: [GoalData]
    let rmse: [Double?]
    let constraints: String
    let simulation: SimulationData?
    let rows: [Row]
    let level: Double?
}

private struct SeveralReply: Decodable { let several: SeveralData }

private struct Solution: Decodable {
    let settings: [Double]
    let overall: Double?
}

private struct Solutions: Decodable { let solutions: [Solution] }

struct SeveralResponsesCards: View {
    let table: String
    let report: Int
    /// Changes when the report's rows or options change, to fit again.
    let revision: Int
    /// After a change was saved: compute the report again.
    let saved: () -> Void
    @EnvironmentObject private var library: Library
    @Environment(\.tabPages) private var pages

    @State private var data: SeveralData?
    @State private var failure: String?
    @State private var message: String?
    @State private var pending: [Double]?
    @State private var busy = false
    @State private var commit: Task<Void, Never>?
    @State private var solutions: [Solution]?
    @State private var searching = false
    @State private var goals: [SeveralData.GoalData] = []
    @State private var goalError: String?
    @State private var constraints = ""
    @State private var constraintError: String?
    @State private var simulation: SeveralData.SimulationData?
    @State private var open: Set<String> = ["explorer", "goals", "simulation"]

    var body: some View {
        Group {
            if let data {
                card("Linked Response Explorer", "explorer") { explorer(data) }
                card("Goals (desirability)", "goals") { goalsEditor(data) }
                card("Constraints on the factors", "constraints") { constraintsEditor(data) }
                card("Simulation Setup", "simulation") { simulationEditor(data) }
            } else if let failure {
                Text(failure).font(.footnote).foregroundStyle(Color.secondary)
            } else {
                ProgressView().frame(maxWidth: .infinity, minHeight: 120)
            }
        }
        .task(id: revision) { await load(nil) }
        .alert("Several responses", isPresented: Binding(get: { message != nil }, set: { if !$0 { message = nil } })) {
            Button("OK", role: .cancel) {}
        } message: {
            Text(message ?? "")
        }
    }

    private func card<C: View>(_ title: String, _ key: String, @ViewBuilder _ content: @escaping () -> C) -> some View {
        SectionCard(title: title, isOpen: open.contains(key), toggle: {
            if open.contains(key) { open.remove(key) } else { open.insert(key) }
        }, menu: { EmptyView() }) {
            content()
        }
    }

    // MARK: - Loading and saving

    private func adopt(_ d: SeveralData) {
        data = d
        failure = nil
        goals = d.goals
        goalError = nil
        if constraintError == nil { constraints = d.constraints }
        simulation = d.simulation
        if !d.constraints.isEmpty { open.insert("constraints") }
    }

    private func load(_ settings: [Double]?) async {
        var args: [String: Any] = ["table": table, "report": report]
        if let settings { args["settings"] = settings }
        do {
            let reply: SeveralReply = try await Engine.call("several", args)
            if settings == nil { adopt(reply.several) } else { data = reply.several }
        } catch {
            if data == nil { failure = error.localizedDescription } else { message = error.localizedDescription }
        }
    }

    /// Save `changes` with the report; answer whether they were taken.
    @discardableResult
    private func save(_ changes: [String: Any]) async -> Bool {
        var args: [String: Any] = ["table": table, "report": report]
        args.merge(changes) { $1 }
        do {
            let reply: SeveralReply = try await Engine.call("several_set", args)
            adopt(reply.several)
            saved()
            return true
        } catch {
            message = error.localizedDescription
            return false
        }
    }

    // MARK: - Linked explorer

    /// Move factor `j` to `value` at once (only the latest move waits while
    /// one computes), and save the settings once the moves pause.
    private func move(_ j: Int, _ value: Double) {
        guard let d = data, j < d.settings.count else { return }
        var next = pending ?? d.settings
        next[j] = value
        pending = next
        if !busy { Task { await drain() } }
        commit?.cancel()
        commit = Task {
            try? await Task.sleep(nanoseconds: 900_000_000)
            guard !Task.isCancelled else { return }
            while busy { try? await Task.sleep(nanoseconds: 100_000_000) }
            if let s = data?.settings { await save(["settings": s]) }
        }
    }

    private func drain() async {
        busy = true
        while let next = pending {
            pending = nil
            await load(next)
        }
        busy = false
    }

    private func setAll(_ settings: [Double]) {
        commit?.cancel()
        Task { await save(["settings": settings]) }
    }

    private func explorer(_ d: SeveralData) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            VStack(alignment: .leading, spacing: 3) {
                ForEach(d.rows.indices, id: \.self) { i in
                    predictionLine(d.rows[i])
                }
                if let level = d.level {
                    Text("Brackets: \(Int((level * 100).rounded()))% confidence intervals")
                        .font(.caption)
                        .foregroundStyle(Color.secondary)
                }
            }
            HStack(spacing: 10) {
                Button {
                    Task { await findBest() }
                } label: {
                    if searching { ProgressView() } else { Text("Find best settings") }
                }
                .buttonStyle(.bordered)
                .disabled(!d.has_goal || searching)
                Button("Reset settings") { setAll(d.defaults) }
                    .font(.footnote)
                    .disabled(d.defaults == d.settings)
                Spacer(minLength: 0)
                FigureSaveMenu(name: "Linked Response Explorer") { path in
                    try await Engine.run("several_figure", ["table": table, "report": report,
                                                            "settings": d.settings, "path": path])
                }
            }
            if let solutions, !solutions.isEmpty {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        Text("Set to:").font(.footnote).foregroundStyle(Color.secondary)
                        ForEach(solutions.indices, id: \.self) { k in
                            Button("#\(k + 1) (D = \(solutions[k].overall.map { Self.format($0, 3) } ?? "—"))") {
                                setAll(solutions[k].settings)
                            }
                            .font(.footnote)
                            .buttonStyle(.bordered)
                        }
                    }
                }
            }
            ForEach(d.factors.indices, id: \.self) { j in
                VStack(alignment: .leading, spacing: 4) {
                    Text(d.factors[j].name).font(.subheadline.weight(.semibold))
                    ForEach(d.rows.indices, id: \.self) { i in
                        if j < d.rows[i].panels.count {
                            FactorPanel(factor: d.factors[j], panel: d.rows[i].panels[j],
                                        setting: j < d.settings.count ? d.settings[j] : 0,
                                        height: 120, showsControl: false) { move(j, $0) }
                        }
                    }
                    FactorControl(factor: d.factors[j], setting: j < d.settings.count ? d.settings[j] : 0) {
                        move(j, $0)
                    }
                }
            }
        }
    }

    private func predictionLine(_ row: SeveralData.Row) -> some View {
        var text = "\(row.response) = \(row.predicted.map { ExplorerSection.format($0) } ?? "—")"
        if let i = row.interval, i.count == 2, let lo = i[0], let hi = i[1] {
            text += " [\(ExplorerSection.format(lo)), \(ExplorerSection.format(hi))]"
        }
        return Text(text).font(.footnote.weight(.semibold).monospacedDigit())
    }

    private func findBest() async {
        searching = true
        defer { searching = false }
        do {
            var args: [String: Any] = ["table": table, "report": report]
            if let s = data?.settings { args["settings"] = s }
            let found: Solutions = try await Engine.call("several_best", args)
            solutions = found.solutions
        } catch {
            message = error.localizedDescription
        }
    }

    static func format(_ v: Double, _ digits: Int) -> String {
        String(format: "%.\(digits)g", v).replacingOccurrences(of: "-", with: "−")
    }

    // MARK: - Goals

    private static let goalChoices = [("maximize", "Maximize"), ("minimize", "Minimize"), ("target", "Target"), ("none", "None")]

    private func goalsEditor(_ d: SeveralData) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            ForEach(goals.indices, id: \.self) { i in
                if i < d.responses.count { goalRows(i, d) }
            }
            Text("Overall desirability: \(d.overall.map { Self.format($0, 4) } ?? "—")")
                .font(.subheadline.weight(.semibold).monospacedDigit())
            if let goalError {
                Text("\(goalError) (not applied)").font(.footnote).foregroundStyle(Color.red)
            }
        }
    }

    @ViewBuilder private func goalRows(_ i: Int, _ d: SeveralData) -> some View {
        let g = goals[i]
        let active = g.goal != "none"
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text(d.responses[i]).font(.subheadline.weight(.semibold))
                Spacer()
                Picker("Goal", selection: Binding(get: { g.goal }, set: { v in
                    goals[i].goal = v
                    if v == "target", goals[i].target == nil, let lo = g.low, let hi = g.high {
                        goals[i].target = (lo + hi) / 2
                    }
                    commitGoals()
                })) {
                    ForEach(Self.goalChoices, id: \.0) { Text($0.1).tag($0.0) }
                }
                .pickerStyle(.menu)
            }
            if active {
                ValueRow(label: "Lower limit", value: g.low) { goals[i].low = $0; commitGoals() }
                if g.goal == "target" {
                    ValueRow(label: "Target", value: g.target) { goals[i].target = $0; commitGoals() }
                }
                ValueRow(label: "Upper limit", value: g.high) { goals[i].high = $0; commitGoals() }
                ValueRow(label: "Importance", value: g.importance) { goals[i].importance = $0 ?? 1; commitGoals() }
                ValueRow(label: g.goal == "target" ? "Shape below target" : "Shape", value: g.shape) {
                    goals[i].shape = $0 ?? 1; commitGoals()
                }
                if g.goal == "target" {
                    ValueRow(label: "Shape above target", value: g.shape_above) {
                        goals[i].shape_above = $0 ?? 1; commitGoals()
                    }
                }
            }
            HStack {
                Text("Predicted").foregroundStyle(Color.secondary)
                Spacer()
                Text(d.predicted[safe: i].flatMap { $0 }.map { ExplorerSection.format($0) } ?? "—").monospacedDigit()
            }
            .font(.footnote)
            HStack {
                Text("Desirability").foregroundStyle(Color.secondary)
                Spacer()
                Text(d.desirability[safe: i].flatMap { $0 }.map { Self.format($0, 4) } ?? "—").monospacedDigit()
            }
            .font(.footnote)
        }
    }

    private func commitGoals() {
        let list: [[String: Any]] = goals.map { g in
            var o: [String: Any] = ["goal": g.goal, "importance": g.importance, "shape": g.shape, "shape_above": g.shape_above]
            if let v = g.low { o["low"] = v }
            if let v = g.high { o["high"] = v }
            if let v = g.target { o["target"] = v }
            return o
        }
        Task {
            var args: [String: Any] = ["table": table, "report": report, "goals": list]
            if let s = data?.settings { args["settings"] = s }
            do {
                let reply: SeveralReply = try await Engine.call("several_set", args)
                adopt(reply.several)
                solutions = nil
                saved()
            } catch {
                goalError = error.localizedDescription
            }
        }
    }

    // MARK: - Constraints

    private func constraintsEditor(_ d: SeveralData) -> some View {
        let names = d.factors.filter { $0.kind == "continuous" }.map(\.name)
        let example = names.count >= 2 ? "\(names[0]) + \(names[1]) <= …" : ""
        return VStack(alignment: .leading, spacing: 8) {
            TextField(example, text: $constraints, axis: .vertical)
                .font(.footnote.monospaced())
                .lineLimit(2...8)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .padding(8)
                .background(Color(.tertiarySystemFill), in: RoundedRectangle(cornerRadius: 8))
            HStack {
                if let constraintError {
                    Text("\(constraintError) (not applied)").font(.footnote).foregroundStyle(Color.red)
                }
                Spacer()
                Button("Apply") {
                    Task {
                        var args: [String: Any] = ["table": table, "report": report, "constraints": constraints]
                        if let s = data?.settings { args["settings"] = s }
                        do {
                            let reply: SeveralReply = try await Engine.call("several_set", args)
                            constraintError = nil
                            adopt(reply.several)
                            solutions = nil
                            saved()
                        } catch {
                            constraintError = error.localizedDescription
                        }
                    }
                }
                .disabled(constraints == d.constraints && constraintError == nil)
            }
        }
    }

    // MARK: - Simulation

    private static let variations = [("fixed", "Fixed"), ("normal", "Normal (SD)"),
                                     ("uniform", "Uniform (± half-width)"), ("triangular", "Triangular (± half-width)")]

    private func simulationEditor(_ d: SeveralData) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Toggle("Simulate variation around the current settings", isOn: Binding(get: { simulation != nil }, set: { on in
                let setup: Any = on ? newSetup(d) : NSNull()
                Task { await save(["simulation": setup]) }
            }))
            .font(.subheadline)
            if let sim = simulation {
                Text("Factor variation").font(.subheadline.weight(.semibold))
                ForEach(d.factors.indices, id: \.self) { j in
                    if j < sim.factors.count { variationRow(j, d, sim) }
                }
                Text("Responses").font(.subheadline.weight(.semibold))
                ForEach(d.responses.indices, id: \.self) { i in
                    if i < sim.noise.count { responseRows(i, d, sim) }
                }
                ValueRow(label: "Runs", value: Double(sim.runs), whole: true) { v in
                    guard let v else { return }
                    simulation?.runs = Int(min(max(v, 100), 1_000_000))
                    commitSimulation()
                }
                ValueRow(label: "Seed", value: Double(sim.seed), whole: true) { v in
                    guard let v, v >= 0 else { return }
                    simulation?.seed = UInt64(min(v.rounded(), 9_007_199_254_740_992))
                    commitSimulation()
                }
                regionEditor(d, sim)
                HStack(spacing: 10) {
                    Button("Find robust settings") { Task { await robust() } }
                        .buttonStyle(.bordered)
                    Button("Save simulated runs as a new table") { Task { await saveRuns() } }
                        .buttonStyle(.bordered)
                }
                .font(.footnote)
            }
        }
    }

    private func newSetup(_ d: SeveralData) -> [String: Any] {
        ["runs": 10_000, "seed": 1,
         "factors": d.factors.map { _ in ["variation": "fixed", "spread": 0.0] },
         "noise": d.responses.map { _ in 0.0 },
         "limits": d.responses.map { _ in [NSNull(), NSNull()] }]
    }

    private func range(_ f: ExplorerFactor) -> (Double, Double)? {
        guard let r = f.range, r.count == 2 else { return nil }
        return (r[0], r[1])
    }

    @ViewBuilder private func variationRow(_ j: Int, _ d: SeveralData, _ sim: SeveralData.SimulationData) -> some View {
        let f = d.factors[j]
        let v = sim.factors[j]
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(f.name).font(.footnote)
                Spacer()
                if f.kind == "continuous" {
                    Picker("Distribution", selection: Binding(get: { v.variation }, set: { key in
                        simulation?.factors[j].variation = key
                        if key != "fixed", v.spread == 0, let r = range(f) {
                            // A starting spread: a twentieth of the factor's range.
                            simulation?.factors[j].spread = max((r.1 - r.0) / 20, .ulpOfOne)
                        }
                        commitSimulation()
                    })) {
                        ForEach(Self.variations, id: \.0) { Text($0.1).tag($0.0) }
                    }
                    .pickerStyle(.menu)
                } else {
                    Text("fixed at its level").font(.footnote).foregroundStyle(Color.secondary)
                }
            }
            if f.kind == "continuous", v.variation != "fixed" {
                ValueRow(label: v.variation == "normal" ? "SD" : "Half-width", value: v.spread) { x in
                    simulation?.factors[j].spread = max(x ?? 0, 0)
                    commitSimulation()
                }
            }
        }
    }

    @ViewBuilder private func responseRows(_ i: Int, _ d: SeveralData, _ sim: SeveralData.SimulationData) -> some View {
        let limits = sim.limits[safe: i] ?? [nil, nil]
        let predicted = d.predicted[safe: i].flatMap { $0 } ?? 0
        VStack(alignment: .leading, spacing: 4) {
            Text(d.responses[i]).font(.footnote.weight(.semibold))
            HStack {
                ValueRow(label: "Noise SD", value: sim.noise[i]) { x in
                    simulation?.noise[i] = max(x ?? 0, 0)
                    commitSimulation()
                }
                if let rmse = d.rmse[safe: i].flatMap({ $0 }) {
                    Button("Use RMSE") {
                        simulation?.noise[i] = rmse
                        commitSimulation()
                    }
                    .font(.footnote)
                }
            }
            limitRow("Lower spec limit", limits.first ?? nil, near: predicted) { x in
                simulation?.limits[i] = [x, limits.count > 1 ? limits[1] : nil]
                commitSimulation()
            }
            limitRow("Upper spec limit", limits.count > 1 ? limits[1] : nil, near: predicted) { x in
                simulation?.limits[i] = [limits.first ?? nil, x]
                commitSimulation()
            }
        }
    }

    /// An optional limit: a switch, and its value when on.
    private func limitRow(_ label: String, _ value: Double?, near: Double, change: @escaping (Double?) -> Void) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Toggle(label, isOn: Binding(get: { value != nil }, set: { change($0 ? near : nil) }))
                .font(.footnote)
            if let value {
                ValueRow(label: "Value", value: value) { x in if let x { change(x) } }
                    .padding(.leading, 12)
            }
        }
    }

    @ViewBuilder private func regionEditor(_ d: SeveralData, _ sim: SeveralData.SimulationData) -> some View {
        Toggle("Check a specification region around the settings", isOn: Binding(get: { sim.region != nil }, set: { on in
            simulation?.region = on ? around(d) : nil
            commitSimulation()
        }))
        .font(.footnote)
        if let region = sim.region, region.count == d.factors.count {
            ForEach(d.factors.indices, id: \.self) { j in
                if d.factors[j].kind == "continuous" {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(d.factors[j].name).font(.footnote)
                        ValueRow(label: "Region low", value: region[j][safe: 0]) { x in
                            if let x { simulation?.region?[j][0] = x; commitSimulation() }
                        }
                        ValueRow(label: "Region high", value: region[j][safe: 1]) { x in
                            if let x { simulation?.region?[j][1] = x; commitSimulation() }
                        }
                    }
                }
            }
            Button("Center on the current settings") {
                simulation?.region = around(d)
                commitSimulation()
            }
            .font(.footnote)
        }
    }

    /// Each continuous factor's setting ± a twentieth of its range.
    private func around(_ d: SeveralData) -> [[Double]] {
        d.factors.indices.map { j in
            guard let r = range(d.factors[j]), j < d.settings.count else { return [0, 0] }
            let h = (r.1 - r.0) / 20, x = d.settings[j]
            return [max(x - h, r.0), min(x + h, r.1)]
        }
    }

    private func commitSimulation() {
        guard let s = simulation else { return }
        var o: [String: Any] = [
            "runs": s.runs, "seed": s.seed,
            "factors": s.factors.map { ["variation": $0.variation, "spread": $0.spread] },
            "noise": s.noise,
            "limits": s.limits.map { pair -> [Any] in pair.map { limit -> Any in limit ?? NSNull() } },
        ]
        o["region"] = s.region.map { $0 as Any } ?? NSNull()
        Task { await save(["simulation": o]) }
    }

    private func robust() async {
        do {
            let reply: SeveralReply = try await Engine.call("several_robust", ["table": table, "report": report])
            adopt(reply.several)
            saved()
        } catch {
            message = error.localizedDescription
        }
    }

    private func saveRuns() async {
        do {
            var args: [String: Any] = ["table": table, "report": report]
            if let s = data?.settings { args["settings"] = s }
            let made: OpenedTables = try await Engine.call("several_save_runs", args)
            for t in made.tables {
                let d = OpenDocument(name: t.name, url: nil, isProject: false, tables: [t], scoped: false)
                library.documents.append(d)
                library.push(Route.document(d.id), on: pages)
            }
        } catch {
            message = error.localizedDescription
        }
    }
}

/// A labelled number that is typed: committed when editing ends, an empty
/// field giving nil.
struct ValueRow: View {
    let label: String
    let value: Double?
    var whole = false
    let commit: (Double?) -> Void
    @State private var text = ""
    @FocusState private var focused: Bool

    var body: some View {
        HStack {
            Text(label).font(.footnote).foregroundStyle(Color.secondary)
            Spacer(minLength: 8)
            TextField("—", text: $text)
                .font(.footnote.monospacedDigit())
                .multilineTextAlignment(.trailing)
                .keyboardType(.numbersAndPunctuation)
                .frame(maxWidth: 130)
                .focused($focused)
                .onSubmit(send)
                .onChange(of: focused) { f in if !f { send() } }
        }
        .onAppear { text = shown }
        .onChange(of: value) { _ in if !focused { text = shown } }
    }

    private var shown: String {
        guard let value else { return "" }
        if whole { return String(format: "%.0f", value) }
        return ExplorerSection.format(value).replacingOccurrences(of: "−", with: "-")
    }

    private func send() {
        let t = text.trimmingCharacters(in: .whitespaces)
        if t == shown { return }
        if t.isEmpty { commit(nil); return }
        guard let v = TypedNumber.parse(t) else { text = shown; return }
        commit(v)
    }
}
