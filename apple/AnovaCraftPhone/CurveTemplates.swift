// Curve templates on the iPhone (the desktop's Model ▸ Curve templates):
// ready-made nonlinear regressions for laboratory experiments, chosen by
// kind of experiment. The form asks for the columns the template reads, any
// constants it needs, and optionally starting values, bounds, sharing
// across data sets, weights and the standard-curve acceptance limits. The
// engine (crates/app-agent/src/phone/extras/curves.rs) builds and runs the
// fit.

import SwiftUI

struct TemplateRole: Decodable, Hashable {
    let label: String
    let indicator: Bool
}

struct TemplateDataSets: Decodable, Hashable {
    let required: Bool
    let label: String
}

struct TemplateConstant: Decodable, Hashable {
    let key: String
    let label: String
    let `default`: Double?
    let required: Bool
}

struct TemplateParameter: Decodable, Hashable {
    let name: String
    let meaning: String
    let lower: Double?
    let upper: Double?
    let shared: Bool
}

struct CurveTemplate: Decodable, Hashable, Identifiable {
    let key: String
    let label: String
    let equation: String
    let description: String
    let x: String
    let y: String
    let second: TemplateRole?
    let data_sets: TemplateDataSets
    let constants: [TemplateConstant]
    let parameters: [TemplateParameter]
    let weighting: String
    let extra: String
    var id: String { key }
}

struct TemplateGroupInfo: Decodable, Hashable {
    let label: String
    let templates: [CurveTemplate]
}

struct TemplateDefaults: Decodable, Hashable {
    let cv_limit: Double
    let tolerance: Double
    let end_tolerance: Double
    let min_percent: Double
    let min_levels: Int
}

struct TemplateList: Decodable {
    let groups: [TemplateGroupInfo]
    let defaults: TemplateDefaults
}

/// The row at the top of the nonlinear regression form.
struct CurveTemplateLink: View {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    let done: (Int) -> Void

    var body: some View {
        Section {
            NavigationLink {
                CurveTemplatePicker(doc: doc, table: table, done: done)
            } label: {
                RowLabel("Curve templates", icon: "flask-conical")
            }
        }
    }
}

/// The templates by kind of experiment.
struct CurveTemplatePicker: View {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    let done: (Int) -> Void
    @State private var list: TemplateList?
    @State private var failure: String?

    var body: some View {
        List {
            if let list {
                ForEach(list.groups, id: \.label) { g in
                    Section(g.label) {
                        ForEach(g.templates) { t in
                            NavigationLink {
                                CurveTemplateForm(doc: doc, table: table, template: t, defaults: list.defaults, done: done)
                            } label: {
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(t.label).foregroundStyle(Color.primary)
                                    Text(t.equation).font(.caption.monospaced()).foregroundStyle(Color.secondary)
                                        .lineLimit(2)
                                }
                            }
                        }
                    }
                }
            } else if let failure {
                Text(failure).foregroundStyle(Color.secondary)
            } else {
                ProgressView().frame(maxWidth: .infinity)
            }
        }
        .navigationTitle("Curve templates")
        .navigationBarTitleDisplayMode(.inline)
        .task {
            do { list = try await Engine.call("curve_templates") } catch { failure = error.localizedDescription }
        }
    }
}

/// One parameter's typed values.
private struct ParameterEntry: Hashable {
    var start = ""
    var lower = ""
    var upper = ""
    var shared = true
}

/// One template's form.
struct CurveTemplateForm: View {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    let template: CurveTemplate
    let defaults: TemplateDefaults
    let done: (Int) -> Void
    @State private var response = ""
    @State private var x = ""
    @State private var second = ""
    @State private var group = ""
    @State private var dilution = ""
    @State private var standard = ""
    @State private var standards: [String] = []
    @State private var constants: [String] = []
    @State private var parameters: [String: ParameterEntry] = [:]
    @State private var weighting = "equal"
    @State private var weightColumn = ""
    @State private var level = 0.95
    @State private var profile = true
    @State private var cvLimit = ""
    @State private var tolerance = ""
    @State private var endTolerance = ""
    @State private var minPercent = ""
    @State private var minLevels = ""
    @State private var running = false
    @State private var failure: String?

    private var numeric: [ColumnInfo] { table.columns.filter(\.numeric) }

    var body: some View {
        Form {
            Section {
                Text(template.equation).font(.callout.monospaced())
                Text(template.description).font(.callout).foregroundStyle(Color.secondary)
            }
            Section("Columns") {
                columnPicker(template.y, $response, numeric, required: true)
                columnPicker(template.x, $x, numeric, required: true)
                if let role = template.second {
                    columnPicker(role.label, $second, role.indicator ? table.columns : numeric, required: true)
                }
                columnPicker(template.data_sets.label, $group, table.columns, required: template.data_sets.required)
                if template.extra == "standard_curve" {
                    columnPicker("Dilution factor", $dilution, numeric, required: false)
                }
                if template.extra == "potency", !standards.isEmpty {
                    Picker("Standard preparation", selection: $standard) {
                        Text("First data set").tag("")
                        ForEach(standards, id: \.self) { Text($0).tag($0) }
                    }
                }
            }
            if !template.constants.isEmpty {
                Section("Constants") {
                    ForEach(Array(template.constants.enumerated()), id: \.offset) { i, c in
                        numberRow(c.required ? c.label : "\(c.label) (optional)", text: constantBinding(i))
                    }
                }
            }
            Section("Parameters") {
                ForEach(template.parameters, id: \.name) { p in
                    NavigationLink {
                        ParameterEditor(parameter: p, entry: parameterBinding(p), sharing: !group.isEmpty)
                    } label: {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(p.name).font(.body.monospaced()).foregroundStyle(Color.primary)
                            Text(p.meaning).font(.caption).foregroundStyle(Color.secondary)
                        }
                    }
                }
            }
            Section("Fit") {
                Picker("Weights", selection: $weighting) {
                    Text("Equal").tag("equal")
                    Text("1 / Y²").tag("inverse_y2")
                    Text("1 / Y").tag("inverse_y")
                    Text("From a column").tag("column")
                }
                if weighting == "column" {
                    columnPicker("Weight column", $weightColumn, numeric, required: true)
                }
                Picker("Confidence", selection: $level) {
                    Text("90%").tag(0.90)
                    Text("95%").tag(0.95)
                    Text("99%").tag(0.99)
                }
                Toggle("Profile likelihood intervals", isOn: $profile)
            }
            if template.extra == "standard_curve" {
                Section("Acceptance of the standards") {
                    numberRow("Within ± %", text: $tolerance)
                    numberRow("At the lowest and highest standard ± %", text: $endTolerance)
                    numberRow("Standards that must pass %", text: $minPercent)
                    numberRow("Concentration levels that must pass", text: $minLevels)
                    numberRow("Quantitation range: CV at most %", text: $cvLimit)
                }
            }
            if let failure {
                Section { Text(failure).foregroundStyle(.red) }
            }
            Section {
                Button {
                    Task { await run() }
                } label: {
                    HStack {
                        Spacer()
                        if running { ProgressView() } else { Text("Fit curve").fontWeight(.semibold) }
                        Spacer()
                    }
                }
                .tint(Color.primary)
                .disabled(running || !ready)
                .keyboardShortcut(.return, modifiers: .command)
            }
        }
        .navigationTitle(template.label)
        .navigationBarTitleDisplayMode(.inline)
        .onAppear(perform: start)
        .task(id: group) { await readStandards() }
    }

    private var ready: Bool {
        !response.isEmpty && !x.isEmpty && (template.second == nil || !second.isEmpty)
            && (!template.data_sets.required || !group.isEmpty) && (weighting != "column" || !weightColumn.isEmpty)
            && template.constants.indices.allSatisfy { i in
                let t = constants[safe: i]?.trimmingCharacters(in: .whitespaces) ?? ""
                return t.isEmpty ? !template.constants[i].required : TypedNumber.parse(t) != nil
            }
    }

    private func columnPicker(_ label: String, _ value: Binding<String>, _ columns: [ColumnInfo], required: Bool) -> some View {
        Picker(required ? label : "\(label) (optional)", selection: value) {
            Text(required ? "Choose" : "None").tag("")
            ForEach(columns, id: \.name) { Text($0.name).tag($0.name) }
        }
        .pickerStyle(.navigationLink)
    }

    private func numberRow(_ label: String, text: Binding<String>) -> some View {
        HStack {
            Text(label)
            Spacer()
            TextField("Value", text: text)
                .keyboardType(.numbersAndPunctuation)
                .multilineTextAlignment(.trailing)
                .frame(maxWidth: 120)
        }
    }

    private func constantBinding(_ i: Int) -> Binding<String> {
        Binding(get: { constants[safe: i] ?? "" }, set: { if constants.indices.contains(i) { constants[i] = $0 } })
    }

    private func parameterBinding(_ p: TemplateParameter) -> Binding<ParameterEntry> {
        Binding(get: { parameters[p.name] ?? ParameterEntry() }, set: { parameters[p.name] = $0 })
    }

    private func start() {
        guard constants.isEmpty, parameters.isEmpty else { return }
        constants = template.constants.map { $0.default.map(FieldSpec.format) ?? "" }
        for p in template.parameters {
            parameters[p.name] = ParameterEntry(start: "", lower: p.lower.map(FieldSpec.format) ?? "",
                                                upper: p.upper.map(FieldSpec.format) ?? "", shared: p.shared)
        }
        weighting = template.weighting
        cvLimit = FieldSpec.format(defaults.cv_limit)
        tolerance = FieldSpec.format(defaults.tolerance)
        endTolerance = FieldSpec.format(defaults.end_tolerance)
        minPercent = FieldSpec.format(defaults.min_percent)
        minLevels = String(defaults.min_levels)
        let n = numeric.map(\.name)
        if n.count >= 2 { response = n[n.count - 1]; x = n[0] }
    }

    private func readStandards() async {
        guard template.extra == "potency", !group.isEmpty else { standards = []; standard = ""; return }
        if let list: LevelList = try? await Engine.call("levels", ["table": table.id, "column": group]) {
            standards = list.levels
            if !standards.contains(standard) { standard = "" }
        }
    }

    private func number(_ s: String) -> Any { TypedNumber.parse(s) ?? NSNull() }

    private func run() async {
        running = true
        failure = nil
        defer { running = false }
        var args: [String: Any] = [
            "table": table.id, "template": template.key, "response": response, "x": x,
            "constants": constants.map(number),
            "parameters": template.parameters.map { p -> [String: Any] in
                let e = parameters[p.name] ?? ParameterEntry()
                return ["name": p.name, "start": number(e.start), "lower": number(e.lower), "upper": number(e.upper),
                        "shared": e.shared]
            },
            "weighting": weighting, "level": level, "profile": profile,
        ]
        if template.second != nil { args["second"] = second }
        if !group.isEmpty { args["group"] = group }
        if !dilution.isEmpty { args["dilution"] = dilution }
        if !standard.isEmpty { args["standard"] = standard }
        if weighting == "column" { args["weight_column"] = weightColumn }
        if template.extra == "standard_curve" {
            args["cv_limit"] = number(cvLimit)
            args["tolerance"] = number(tolerance)
            args["end_tolerance"] = number(endTolerance)
            args["min_percent"] = number(minPercent)
            args["min_levels"] = Int(minLevels) ?? defaults.min_levels
        }
        do {
            let result: FormRun = try await Engine.call("run_curve_template", args)
            await doc.refresh(table.id)
            done(result.report)
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// A parameter's start, bounds and sharing.
private struct ParameterEditor: View {
    let parameter: TemplateParameter
    @Binding var entry: ParameterEntry
    let sharing: Bool

    var body: some View {
        Form {
            Section {
                Text(parameter.meaning).foregroundStyle(Color.secondary)
            }
            Section {
                field("Start (empty: from the data)", $entry.start)
                field("Lower bound", $entry.lower)
                field("Upper bound", $entry.upper)
            }
            if sharing {
                Toggle("Shared across data sets", isOn: $entry.shared)
            }
        }
        .navigationTitle(parameter.name)
        .navigationBarTitleDisplayMode(.inline)
    }

    private func field(_ label: String, _ text: Binding<String>) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(label).font(.caption).foregroundStyle(Color.secondary)
            TextField("None", text: text).keyboardType(.numbersAndPunctuation)
        }
    }
}
