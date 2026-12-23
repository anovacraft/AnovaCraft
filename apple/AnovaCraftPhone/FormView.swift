// Analysis forms drawn from the engine's descriptions (crates/app-agent/src/forms):
// every analysis the engine runs has one. A form's values go back as JSON and the
// engine turns them into the analysis's settings, checking each column, so the
// report is the one the desktop dialog makes with the same choices.

import SwiftUI

// MARK: - Descriptions

/// Any JSON value (choice values and defaults can be numbers, text, true/false or null).
enum JSONValue: Codable, Hashable {
    case null
    case bool(Bool)
    case number(Double)
    case string(String)
    case array([JSONValue])
    case object([String: JSONValue])

    init(from decoder: Decoder) throws {
        let c = try decoder.singleValueContainer()
        if c.decodeNil() { self = .null }
        else if let b = try? c.decode(Bool.self) { self = .bool(b) }
        else if let x = try? c.decode(Double.self) { self = .number(x) }
        else if let s = try? c.decode(String.self) { self = .string(s) }
        else if let a = try? c.decode([JSONValue].self) { self = .array(a) }
        else { self = .object(try c.decode([String: JSONValue].self)) }
    }

    func encode(to encoder: Encoder) throws {
        var c = encoder.singleValueContainer()
        switch self {
        case .null: try c.encodeNil()
        case .bool(let b): try c.encode(b)
        case .number(let x): try c.encode(x)
        case .string(let s): try c.encode(s)
        case .array(let a): try c.encode(a)
        case .object(let o): try c.encode(o)
        }
    }

    /// The value for JSONSerialization.
    var any: Any {
        switch self {
        case .null: return NSNull()
        case .bool(let b): return b
        case .number(let x): return x
        case .string(let s): return s
        case .array(let a): return a.map(\.any)
        case .object(let o): return o.mapValues(\.any)
        }
    }

    var string: String? { if case .string(let s) = self { return s } else { return nil } }
    var strings: [String] {
        if case .array(let a) = self { return a.compactMap(\.string) }
        return string.map { [$0] } ?? []
    }
    var isEmpty: Bool {
        switch self {
        case .null: return true
        case .string(let s): return s.trimmingCharacters(in: .whitespaces).isEmpty
        case .array(let a): return a.isEmpty
        default: return false
        }
    }
}

struct ChoiceSpec: Decodable, Hashable {
    let value: JSONValue
    let label: String
}

struct WhenSpec: Decodable, Hashable {
    let key: String
    let `is`: [JSONValue]
}

/// One field of a form.
struct FieldSpec: Decodable, Hashable {
    let key: String
    let label: String
    /// column, columns, number, numbers, choice, choices, choice-or, toggle, text, words,
    /// word-values, pairs, number-table, number-grid, per-column, column-matrix, order,
    /// level-weights, levels, terms or rows.
    let type: String
    let required: Bool
    let group: String
    let when: WhenSpec?
    let levels: [String]?
    let min: JSONValue?
    let max: JSONValue?
    let whole: Bool?
    let choices: [ChoiceSpec]?
    let `default`: JSONValue?
    /// The field another one draws from (levels, terms, grids, per-column lists).
    let of: String?
    let many: Bool?
    /// rows: the fields of each row.
    let fields: [FieldSpec]?
    /// choice-or: the typed entry's label, and what it holds (one element).
    let other: String?
    let value: [FieldSpec]?
    /// pairs and number-table: the numbers' names.
    let labels: [String]?
    /// number-grid: the number field giving the row count.
    let rows: String?

    enum CodingKeys: String, CodingKey {
        case key, label, type, required, group, when, levels, min, max, whole, choices, `default`, of, many, fields,
             other, value, labels, rows
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        key = try c.decodeIfPresent(String.self, forKey: .key) ?? ""
        label = try c.decodeIfPresent(String.self, forKey: .label) ?? ""
        type = try c.decode(String.self, forKey: .type)
        required = try c.decodeIfPresent(Bool.self, forKey: .required) ?? false
        group = try c.decodeIfPresent(String.self, forKey: .group) ?? ""
        when = try c.decodeIfPresent(WhenSpec.self, forKey: .when)
        levels = try c.decodeIfPresent([String].self, forKey: .levels)
        min = try c.decodeIfPresent(JSONValue.self, forKey: .min)
        max = try c.decodeIfPresent(JSONValue.self, forKey: .max)
        whole = try c.decodeIfPresent(Bool.self, forKey: .whole)
        choices = try c.decodeIfPresent([ChoiceSpec].self, forKey: .choices)
        `default` = try c.decodeIfPresent(JSONValue.self, forKey: .default)
        of = try c.decodeIfPresent(String.self, forKey: .of)
        many = try c.decodeIfPresent(Bool.self, forKey: .many)
        fields = try c.decodeIfPresent([FieldSpec].self, forKey: .fields)
        other = try c.decodeIfPresent(String.self, forKey: .other)
        value = try c.decodeIfPresent(FieldSpec.self, forKey: .value).map { [$0] }
        labels = try c.decodeIfPresent([String].self, forKey: .labels)
        rows = try c.decodeIfPresent(String.self, forKey: .rows)
    }

    func accepts(_ level: String) -> Bool {
        guard let levels, !levels.isEmpty else { return true }
        return levels.contains(level)
    }

    /// The value a field starts with.
    var start: JSONValue? {
        switch type {
        case "number":
            if case .number(let x) = `default` { return .string(Self.format(x)) }
            return nil
        case "choice", "choice-or": return `default` ?? choices?.first?.value
        case "toggle", "section", "switch", "text", "choices": return `default`
        default: return nil
        }
    }

    /// The value as the engine takes it.
    func sent(_ value: JSONValue) -> JSONValue {
        ["number", "choice-or", "value-per-column", "level-weights"].contains(type) ? TypedNumber.sent(value) : value
    }

    static func format(_ x: Double) -> String {
        x == x.rounded() && abs(x) < 1e12 ? String(Int(x)) : String(x)
    }
}

/// Numbers as people type them: with the region's decimal separator (or a
/// point, which the keyboard also offers), with or without thousands
/// separators, and with either minus sign. Engine text always has a point.
enum TypedNumber {
    static var separator: String { Locale.current.decimalSeparator ?? "." }

    static func parse(_ text: String) -> Double? { parse(text, decimal: separator) }

    static func parse(_ text: String, decimal: String) -> Double? {
        var t = text.trimmingCharacters(in: .whitespacesAndNewlines).replacingOccurrences(of: "−", with: "-")
        t = t.filter { !($0.isWhitespace || $0 == "'" || $0 == "’" || $0 == "٬") }
        // Digits of other scripts (Arabic, Devanagari…) as 0 to 9.
        t = String(t.map { $0.isASCII ? $0 : $0.wholeNumberValue.flatMap { "\($0)".first } ?? $0 })
        if decimal != "," { t = t.replacingOccurrences(of: decimal, with: ".") }
        let grouped = decimal == "," ? #"^[-+]?[1-9]\d{0,2}(\.\d{3})+(,\d*)?$"# : #"^[-+]?[1-9]\d{0,2}(,\d{3})+(\.\d*)?$"#
        if t.range(of: grouped, options: .regularExpression) != nil, decimal != "," || t.filter({ $0 == "." }).count > 1 || t.contains(",") {
            t = t.replacingOccurrences(of: decimal == "," ? "." : ",", with: "")
        }
        guard let x = Double(t.replacingOccurrences(of: ",", with: ".")), x.isFinite else { return nil }
        return x
    }

    /// `x` as an entry shows it: every digit it needs, no thousands separators.
    static func text(_ x: Double) -> String {
        guard x.isFinite else { return "" }
        return String(format: "%.15g", x).replacingOccurrences(of: ".", with: separator)
    }

    /// What an entry sends the engine: a number typed with a decimal comma
    /// as the engine reads it, anything else as typed.
    static func sent(_ value: JSONValue) -> JSONValue {
        switch value {
        case .string(let s) where s.contains(",") || !s.allSatisfy(\.isASCII): return parse(s).map(JSONValue.number) ?? value
        case .array(let a): return .array(a.map(sent))
        case .object(let o): return .object(o.mapValues(sent))
        default: return value
        }
    }
}

/// One analysis's form.
struct AnalysisForm: Decodable, Hashable, Identifiable {
    let analysis: String
    let title: String
    let menu: String
    let section: String
    let summary: String
    let fields: [FieldSpec]
    var id: String { analysis }
}

struct FormList: Decodable { let analyses: [AnalysisForm] }

struct FormRun: Decodable {
    let report: Int
    let title: String
}

struct LevelList: Decodable { let levels: [String] }

// MARK: - Values

/// Whether `field` shows, given the other fields' values: its condition holds, and the
/// field it depends on shows too.
func shows(_ field: FieldSpec, in values: [String: JSONValue], among fields: [FieldSpec], depth: Int = 0) -> Bool {
    guard let when = field.when else { return true }
    guard depth < 8 else { return false }
    let sameKey = fields.filter { $0.key == when.key }
    let other = sameKey.first { shows($0, in: values, among: fields, depth: depth + 1) }
    if other == nil && !sameKey.isEmpty { return false }
    let choiceTypes = ["choice", "choice-or"]
    let offersNull = (other?.choices ?? []).contains { $0.value == .null } && choiceTypes.contains(other?.type ?? "")
    let current: JSONValue?
    if other?.type == "switch" {
        let on = (values[when.key] ?? other?.start) == .bool(true)
        return on ? (when.is.contains(.string("set")) || when.is.contains(.bool(true)))
            : (when.is.contains(.string("unset")) || when.is.contains(.bool(false)))
    }
    if other?.type == "section" {
        if case .bool(let on)? = values[when.key] { current = .bool(on) } else { current = other?.start ?? .bool(false) }
    } else if offersNull, values[when.key] == .null {
        current = .null
    } else {
        current = values[when.key].flatMap { $0.isEmpty ? nil : $0 } ?? other?.start
    }
    guard let current else { return when.is.contains(.string("unset")) }
    let typed = other?.type == "choice-or" && current != .null && !(other?.choices ?? []).contains { $0.value == current }
    return (when.is.contains(.string("set")) && current != .null)
        || (when.is.contains(.string("other")) && typed)
        || when.is.contains(current)
}

/// The values as nested JSON (a key `a.b` goes in member `b` of `a`), shown fields only.
func nested(_ fields: [FieldSpec], _ values: [String: JSONValue]) -> [String: Any] {
    var out: [String: Any] = [:]
    for f in fields where shows(f, in: values, among: fields) {
        guard let v = values[f.key] else { continue }
        // A null choice ("Estimate") is sent as chosen; other empty values are left out.
        let chosenNull = v == .null && (f.type == "choice" || f.type == "choice-or")
            && (f.choices ?? []).contains { $0.value == .null }
        if v.isEmpty && !chosenNull { continue }
        let value: Any
        if f.type == "rows", case .array(let rows) = v {
            value = rows.map { row -> [String: Any] in
                if case .object(let o) = row, let sub = f.fields { return nested(sub, o) }
                return [:]
            }
        } else {
            value = f.sent(v).any
        }
        if f.type == "section" || f.type == "switch" { continue }
        let parts = f.key.split(separator: ".").map(String.init)
        put(&out, parts, value)
    }
    // A section switch that is on sends its nested object, even with none of its fields set.
    for f in fields where f.type == "section" && values[f.key] == .bool(true) && out[f.key] == nil {
        put(&out, f.key.split(separator: ".").map(String.init), [String: Any]())
    }
    // A layer switch sends its object when on (its fields fill it) and null when off.
    for f in fields where f.type == "switch" {
        let path = f.key.split(separator: ".").map(String.init)
        if (values[f.key] ?? f.start) == .bool(true) {
            if out[f.key] == nil { put(&out, path, [String: Any]()) }
        } else {
            put(&out, path, NSNull())
        }
    }
    return out
}

private func put(_ dict: inout [String: Any], _ path: [String], _ value: Any) {
    guard let head = path.first else { return }
    if path.count == 1 { dict[head] = value; return }
    var inner = dict[head] as? [String: Any] ?? [:]
    put(&inner, Array(path.dropFirst()), value)
    dict[head] = inner
}

/// The fields in their groups, in order.
func grouped(_ fields: [FieldSpec]) -> [(String, [FieldSpec])] {
    var out: [(String, [FieldSpec])] = []
    for f in fields {
        if let i = out.firstIndex(where: { $0.0 == f.group }) { out[i].1.append(f) } else { out.append((f.group, [f])) }
    }
    return out
}

// MARK: - The form

/// One analysis's settings as a native form.
struct AnalysisFormView: View {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    let form: AnalysisForm
    let done: (Int) -> Void
    @State private var values: [String: JSONValue] = [:]
    @State private var running = false
    @State private var failure: String?
    /// "Show in report" choices made before running (switch key → on).
    @State private var options: [String: Bool] = [:]

    var body: some View {
        Form {
            if form.analysis == "nonlinear-regression" {
                CurveTemplateLink(doc: doc, table: table, done: done)
            }
            FieldSections(fields: form.fields, table: doc.table(table.id) ?? table, values: $values)
            if let failure {
                Section { Text(failure).foregroundStyle(.red) }
            }
            Section {
                Button {
                    Task { await run() }
                } label: {
                    HStack {
                        Spacer()
                        if running { ProgressView() } else { Text("Run analysis").fontWeight(.semibold) }
                        Spacer()
                    }
                }
                .tint(Color.primary)
                .disabled(running || !ready)
                .keyboardShortcut(.return, modifiers: .command)
            }
        }
        .navigationTitle(form.title)
        .navigationBarTitleDisplayMode(.inline)
        .modifier(SharedKeys(fields: form.fields, values: $values))
        .modifier(StartFromSelection(table: table.id, form: form.analysis, values: $values))
        .modifier(FormExtras(doc: doc, table: table, form: form, values: values, options: $options, ready: ready))
        .onAppear {
            for f in form.fields where values[f.key] == nil && shows(f, in: values, among: form.fields) {
                values[f.key] = f.start
            }
        }
    }

    /// Every shown required field has a value.
    private var ready: Bool {
        form.fields.allSatisfy { f in
            !f.required || !shows(f, in: values, among: form.fields) || !(values[f.key] ?? .null).isEmpty
        }
    }

    private func run() async {
        running = true
        failure = nil
        defer { running = false }
        do {
            let result: FormRun = try await Engine.call(
                "run_form",
                ["table": table.id, "analysis": form.analysis, "values": nested(form.fields, values), "options": options])
            await doc.refresh(table.id)
            done(result.report)
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// The fields of a form (or of one row of a list), in sections by group.
struct FieldSections: View {
    let fields: [FieldSpec]
    let table: TableInfo
    @Binding var values: [String: JSONValue]
    var body: some View {
        ForEach(grouped(fields), id: \.0) { group, members in
            let shown = members.filter { shows($0, in: values, among: fields) }
            if !shown.isEmpty {
                Section {
                    ForEach(shown, id: \.key) { f in FieldRow(field: f, table: table, values: $values) }
                } header: {
                    if !group.isEmpty { Text(group) }
                }
            }
        }
    }
}

/// `value` of a field that goes by the columns' positions in the list it
/// draws from, after that list changed from `old` to `new`: each entry stays
/// with its column, and entries for removed columns go.
func followed(_ value: JSONValue, type: String, from old: [String], to new: [String]) -> JSONValue {
    guard case .array(let list) = value, old != new else { return value }
    let place = old.map { new.firstIndex(of: $0) }
    func index(_ v: JSONValue) -> Int? { if case .number(let x) = v { return Int(x) } else { return nil } }
    switch type {
    case "per-column", "value-per-column":
        guard list.count == old.count else { return .null }
        let unset: JSONValue = type == "per-column" ? .null : .string("")
        let out = new.map { c in old.firstIndex(of: c).map { list[$0] } ?? unset }
        return out.allSatisfy(\.isEmpty) ? .null : .array(out)
    case "column-matrix":
        guard list.count == old.count else { return .null }
        return .array(new.enumerated().map { i, c in
            guard let k = old.firstIndex(of: c), case .array(let row) = list[k], row.count == old.count else {
                return .array(new.indices.map { .bool($0 != i) })
            }
            return .array(new.enumerated().map { j, other in old.firstIndex(of: other).map { row[$0] } ?? .bool(j != i) })
        })
    case "order":
        let kept = list.compactMap { index($0).flatMap { $0 < place.count ? place[$0] : nil } }
        return .array((kept + new.indices.filter { !kept.contains($0) }).map { .number(Double($0)) })
    case "terms":
        // A main effect of each added column joins, as when none were edited.
        var out: [JSONValue] = list.compactMap { term in
            guard case .array(let parts) = term else { return nil }
            var moved: [(Int, JSONValue)] = []
            for part in parts {
                guard case .array(let pair) = part, pair.count == 2, let i = index(pair[0]), i < place.count, let at = place[i] else { return nil }
                moved.append((at, pair[1]))
            }
            return .array(moved.sorted { $0.0 < $1.0 }.map { .array([.number(Double($0.0)), $0.1]) })
        }
        for (i, c) in new.enumerated() where !old.contains(c) { out.append(.array([.array([.number(Double(i)), .number(1)])])) }
        return out.isEmpty ? .null : .array(out)
    default:
        return value
    }
}

/// When several fields share a key under different conditions, a newly
/// shown one starts at its own start value rather than the hidden one's.
/// Effects, orders and per-column values follow the columns they are for.
struct SharedKeys: ViewModifier {
    let fields: [FieldSpec]
    @Binding var values: [String: JSONValue]
    @State private var lastShown: [String: Int] = [:]
    @State private var last: [String: JSONValue] = [:]

    private func shownIndex() -> [String: Int] {
        var out: [String: Int] = [:]
        for (i, f) in fields.enumerated() where f.when != nil && shows(f, in: values, among: fields) { out[f.key] = i }
        return out
    }

    func body(content: Content) -> some View {
        content
            .onAppear {
                lastShown = shownIndex()
                last = values
            }
            .onChange(of: values) { now in
                for f in fields {
                    // A value that came together with the columns (a filled form) is right.
                    guard let of = f.of, let value = now[f.key], value == last[f.key] else { continue }
                    let moved = followed(value, type: f.type, from: last[of]?.strings ?? [], to: now[of]?.strings ?? [])
                    if moved != value { values[f.key] = moved }
                }
                last = values
                let index = shownIndex()
                for (key, i) in index where lastShown[key] != nil && lastShown[key] != i {
                    values[key] = fields[i].start
                }
                lastShown = index
            }
    }
}

/// One field.
struct FieldRow: View {
    let field: FieldSpec
    let table: TableInfo
    @Binding var values: [String: JSONValue]

    private var value: Binding<JSONValue> {
        Binding(get: { values[field.key] ?? .null }, set: { values[field.key] = $0 })
    }

    private var label: String { field.required ? field.label : "\(field.label) (optional)" }

    var body: some View {
        let f = field
        switch f.type {
        case "column":
            Picker(label, selection: Binding(get: { value.wrappedValue.string ?? "" },
                                             set: { value.wrappedValue = $0.isEmpty ? .null : .string($0) })) {
                Text(f.required ? "Choose" : "None").tag("")
                ForEach(table.columns.filter { f.accepts($0.level) }, id: \.name) { c in Text(c.name).tag(c.name) }
            }
            .pickerStyle(.navigationLink)
        case "columns":
            NavigationLink {
                ColumnChooser(title: f.label, columns: table.columns.filter { f.accepts($0.level) },
                              chosen: Binding(get: { value.wrappedValue.strings },
                                              set: { value.wrappedValue = .array($0.map(JSONValue.string)) }))
            } label: {
                LabeledValue(label: label, value: summary(value.wrappedValue.strings, noun: "columns"))
            }
        case "number", "text", "numbers":
            HStack {
                Text(label)
                Spacer()
                TextField(f.type == "numbers" ? "Values" : "Value",
                          text: Binding(get: { value.wrappedValue.string ?? "" }, set: { value.wrappedValue = .string($0) }))
                    .keyboardType(f.type == "text" ? .default : .numbersAndPunctuation)
                    .multilineTextAlignment(.trailing)
                    .frame(maxWidth: 160)
            }
        case "choice":
            Picker(label, selection: value) {
                ForEach(f.choices ?? [], id: \.value) { c in Text(c.label).tag(c.value) }
            }
        case "choices":
            NavigationLink {
                ChoicesChooser(title: f.label, choices: f.choices ?? [], chosen: value)
            } label: {
                LabeledValue(label: label, value: choicesSummary(value.wrappedValue))
            }
        case "choice-or":
            ChoiceOrRow(label: label, field: f, table: table, value: value)
        case "words", "word-values", "pairs", "number-table", "number-grid", "text-grid":
            VStack(alignment: .leading, spacing: 6) {
                Text(label)
                TextField(placeholder(f), text: Binding(get: { value.wrappedValue.string ?? "" },
                                                        set: { value.wrappedValue = .string($0) }), axis: .vertical)
                    .lineLimit(2...6)
                    .keyboardType(f.type.hasPrefix("word") || f.type == "text-grid" ? .default : .numbersAndPunctuation)
                    .foregroundStyle(Color.primary)
            }
        case "per-column":
            NavigationLink {
                PerColumnEditor(title: f.label, columns: values[f.of ?? ""]?.strings ?? [], choices: f.choices ?? [],
                                value: value)
            } label: {
                LabeledValue(label: label, value: value.wrappedValue.isEmpty ? "Defaults" : "Set")
            }
            .disabled((values[f.of ?? ""]?.strings ?? []).isEmpty)
        case "column-matrix":
            NavigationLink {
                ColumnMatrixEditor(title: f.label, columns: values[f.of ?? ""]?.strings ?? [], value: value)
            } label: {
                LabeledValue(label: label, value: value.wrappedValue.isEmpty ? "All" : "Set")
            }
            .disabled((values[f.of ?? ""]?.strings ?? []).count < 2)
        case "value-per-column":
            NavigationLink {
                ValuePerColumnEditor(title: f.label, columns: values[f.of ?? ""]?.strings ?? [], value: value)
            } label: {
                LabeledValue(label: label, value: value.wrappedValue.isEmpty ? "None" : "Set")
            }
            .disabled((values[f.of ?? ""]?.strings ?? []).isEmpty)
        case "order":
            NavigationLink {
                OrderEditor(title: f.label, columns: values[f.of ?? ""]?.strings ?? [], value: value)
            } label: {
                LabeledValue(label: label, value: value.wrappedValue.isEmpty ? "As chosen" : "Set")
            }
            .disabled((values[f.of ?? ""]?.strings ?? []).count < 2)
        case "level-weights":
            NavigationLink {
                LevelWeightsEditor(title: f.label, table: table.id, column: values[f.of ?? ""]?.string, value: value)
            } label: {
                LabeledValue(label: label, value: value.wrappedValue.isEmpty ? "None" : "Set")
            }
            .disabled(values[f.of ?? ""]?.string == nil)
        case "toggle", "section", "switch":
            Toggle(label, isOn: Binding(get: { if case .bool(let b) = value.wrappedValue { return b } else { return false } },
                                        set: { value.wrappedValue = .bool($0) }))
        case "levels":
            NavigationLink {
                LevelChooser(title: f.label, table: table.id, column: values[f.of ?? ""]?.string, many: f.many ?? false,
                             chosen: value)
            } label: {
                LabeledValue(label: label, value: summary(value.wrappedValue.strings, noun: "levels"))
            }
            .disabled(values[f.of ?? ""]?.string == nil)
        case "terms":
            NavigationLink {
                TermsEditor(columns: values[f.of ?? ""]?.strings ?? [], terms: value)
            } label: {
                LabeledValue(label: label, value: termsSummary(value.wrappedValue))
            }
            .disabled((values[f.of ?? ""]?.strings ?? []).isEmpty)
        case "rows":
            NavigationLink {
                RowsEditor(field: f, table: table, rows: value)
            } label: {
                LabeledValue(label: label, value: rowsSummary(value.wrappedValue))
            }
        default:
            EmptyView()
        }
    }

    private func summary(_ names: [String], noun: String) -> String {
        switch names.count {
        case 0: return "Choose"
        case 1, 2: return names.joined(separator: ", ")
        default: return "\(names.count) \(noun)"
        }
    }

    /// The example shown in an empty text box: the numbers' names or the entry form.
    private func placeholder(_ f: FieldSpec) -> String {
        switch f.type {
        case "words": return "word, word, …"
        case "word-values": return "word = 1.5, word = -2, …"
        case "number-grid":
            let cols = values[f.of ?? ""]?.strings ?? []
            return cols.isEmpty ? "1 2; 3 4" : cols.joined(separator: " ") + "; …"
        case "text-grid":
            let cols = values[f.of ?? ""]?.strings ?? []
            return cols.isEmpty ? "a, b (one row per line)" : cols.joined(separator: ", ")
        default:
            return (f.labels ?? []).joined(separator: " ") + "; …"
        }
    }

    private func choicesSummary(_ v: JSONValue) -> String {
        guard case .array(let a) = v, !a.isEmpty else { return "None" }
        let labels = a.compactMap { item in field.choices?.first { $0.value == item }?.label }
        return labels.count <= 2 ? labels.joined(separator: ", ") : "\(labels.count) chosen"
    }

    private func termsSummary(_ v: JSONValue) -> String {
        if case .array(let a) = v, !a.isEmpty { return "\(a.count) effects" }
        return "Main effects"
    }

    private func rowsSummary(_ v: JSONValue) -> String {
        if case .array(let a) = v, !a.isEmpty { return "\(a.count)" }
        return "None"
    }
}

/// One of fixed choices, or a typed value.
struct ChoiceOrRow: View {
    let label: String
    let field: FieldSpec
    let table: TableInfo
    @Binding var value: JSONValue
    private static let otherTag = JSONValue.string("\u{1}other")

    private var isChoice: Bool { (field.choices ?? []).contains { $0.value == value } }

    var body: some View {
        Picker(label, selection: Binding(get: { isChoice ? value : Self.otherTag },
                                         set: { value = $0 == Self.otherTag ? .string("") : $0 })) {
            ForEach(field.choices ?? [], id: \.value) { c in Text(c.label).tag(c.value) }
            Text(field.other ?? "Value").tag(Self.otherTag)
        }
        if !isChoice, let inner = field.value?.first, inner.type == "column" {
            Picker(field.other ?? "Column", selection: Binding(get: { value.string ?? "" }, set: { value = .string($0) })) {
                Text("Choose").tag("")
                ForEach(table.columns.filter { inner.accepts($0.level) }, id: \.name) { c in Text(c.name).tag(c.name) }
            }
            .pickerStyle(.navigationLink)
        } else if !isChoice {
            HStack {
                Text(field.other ?? "Value")
                Spacer()
                TextField("Value", text: Binding(get: { value.string ?? "" }, set: { value = .string($0) }))
                    .keyboardType(field.value?.first?.type == "text" ? .default : .numbersAndPunctuation)
                    .multilineTextAlignment(.trailing)
                    .frame(maxWidth: 160)
            }
        }
    }
}

/// A choice per column (or the default).
struct PerColumnEditor: View {
    let title: String
    let columns: [String]
    let choices: [ChoiceSpec]
    @Binding var value: JSONValue

    private var list: [JSONValue] {
        if case .array(let a) = value, a.count == columns.count { return a }
        return Array(repeating: .null, count: columns.count)
    }

    var body: some View {
        Form {
            ForEach(Array(columns.enumerated()), id: \.offset) { i, c in
                Picker(c, selection: Binding(get: { list[i] }, set: { var a = list; a[i] = $0; value = .array(a) })) {
                    Text("Default").tag(JSONValue.null)
                    ForEach(choices, id: \.value) { ch in Text(ch.label).tag(ch.value) }
                }
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// An on/off grid: for each column, which other columns it uses.
struct ColumnMatrixEditor: View {
    let title: String
    let columns: [String]
    @Binding var value: JSONValue

    private var grid: [[Bool]] {
        if case .array(let rows) = value, rows.count == columns.count {
            return rows.map { r in
                if case .array(let cells) = r, cells.count == columns.count {
                    return cells.map { if case .bool(let b) = $0 { return b } else { return false } }
                }
                return columns.map { _ in true }
            }
        }
        return columns.indices.map { i in columns.indices.map { $0 != i } }
    }

    var body: some View {
        Form {
            ForEach(Array(columns.enumerated()), id: \.offset) { i, c in
                Section(c) {
                    ForEach(Array(columns.enumerated()).filter { $0.offset != i }, id: \.offset) { j, other in
                        Toggle(other, isOn: Binding(get: { grid[i][j] }, set: { on in
                            var g = grid
                            g[i][j] = on
                            value = .array(g.map { .array($0.map(JSONValue.bool)) })
                        }))
                    }
                }
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// A value (a number, or a level) for each chosen column; empty leaves it unset.
struct ValuePerColumnEditor: View {
    let title: String
    let columns: [String]
    @Binding var value: JSONValue

    private var list: [JSONValue] {
        if case .array(let a) = value, a.count == columns.count { return a }
        return Array(repeating: .string(""), count: columns.count)
    }

    var body: some View {
        Form {
            ForEach(Array(columns.enumerated()), id: \.offset) { i, c in
                HStack {
                    Text(c)
                    Spacer()
                    TextField("Unset", text: Binding(
                        get: {
                            switch list[i] {
                            case .string(let s): return s
                            case .number(let x): return FieldSpec.format(x)
                            default: return ""
                            }
                        },
                        set: { var a = list; a[i] = .string($0); value = .array(a) }))
                        .multilineTextAlignment(.trailing)
                        .frame(maxWidth: 140)
                }
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// The chosen columns, dragged into a new order.
struct OrderEditor: View {
    let title: String
    let columns: [String]
    @Binding var value: JSONValue

    private var order: [Int] {
        if case .array(let a) = value {
            let p = a.compactMap { v -> Int? in if case .number(let x) = v { return Int(x) } else { return nil } }
            if p.count == columns.count, Set(p) == Set(columns.indices) { return p }
        }
        return Array(columns.indices)
    }

    var body: some View {
        List {
            ForEach(order, id: \.self) { i in Text(columns[i]) }
                .onMove { from, to in
                    var p = order
                    p.move(fromOffsets: from, toOffset: to)
                    value = .array(p.map { .number(Double($0)) })
                }
        }
        .environment(\.editMode, .constant(.active))
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// A number for each level of a column.
struct LevelWeightsEditor: View {
    let title: String
    let table: String
    let column: String?
    @Binding var value: JSONValue
    @State private var levels: [String] = []

    private var weights: [String: JSONValue] { if case .object(let o) = value { return o } else { return [:] } }

    var body: some View {
        Form {
            ForEach(levels, id: \.self) { level in
                HStack {
                    Text(level)
                    Spacer()
                    TextField("0", text: Binding(
                        get: {
                            switch weights[level] {
                            case .string(let s)?: return s
                            case .number(let x)?: return FieldSpec.format(x)
                            default: return ""
                            }
                        },
                        set: { var w = weights; w[level] = $0.isEmpty ? nil : .string($0); value = .object(w) }))
                        .keyboardType(.numbersAndPunctuation)
                        .multilineTextAlignment(.trailing)
                        .frame(maxWidth: 120)
                }
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
        .task {
            guard let column else { return }
            if let list: LevelList = try? await Engine.call("levels", ["table": table, "column": column]) {
                levels = list.levels
            }
        }
    }
}

/// A label with its value on the right.
struct LabeledValue: View {
    let label: String
    let value: String
    var body: some View {
        HStack {
            Text(label)
            Spacer()
            Text(value).foregroundStyle(Color.secondary).lineLimit(1)
        }
    }
}

/// Pick any of several fixed choices.
struct ChoicesChooser: View {
    let title: String
    let choices: [ChoiceSpec]
    @Binding var chosen: JSONValue

    private var list: [JSONValue] { if case .array(let a) = chosen { return a } else { return [] } }

    var body: some View {
        List(choices, id: \.value) { c in
            Button {
                var all = list
                if let i = all.firstIndex(of: c.value) { all.remove(at: i) } else { all.append(c.value) }
                chosen = .array(choices.map(\.value).filter(all.contains))
            } label: {
                HStack {
                    Text(c.label).foregroundStyle(Color.primary)
                    Spacer()
                    if list.contains(c.value) {
                        Image("lucide-check").renderingMode(.template).foregroundStyle(Palette.accent)
                            .accessibilityLabel("Chosen")
                    }
                }
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// Pick one or several levels of a column.
struct LevelChooser: View {
    let title: String
    let table: String
    let column: String?
    let many: Bool
    @Binding var chosen: JSONValue
    @State private var levels: [String] = []

    var body: some View {
        List(levels, id: \.self) { level in
            Button {
                if many {
                    var list = chosen.strings
                    if let i = list.firstIndex(of: level) { list.remove(at: i) } else { list.append(level) }
                    chosen = .array(list.map(JSONValue.string))
                } else {
                    chosen = .string(level)
                }
            } label: {
                HStack {
                    Text(level).foregroundStyle(Color.primary)
                    Spacer()
                    if chosen.strings.contains(level) {
                        Image("lucide-check").renderingMode(.template).foregroundStyle(Palette.accent)
                            .accessibilityLabel("Chosen")
                    }
                }
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
        .task {
            guard let column else { return }
            if let list: LevelList = try? await Engine.call("levels", ["table": table, "column": column]) {
                levels = list.levels
            }
        }
    }
}

/// Model effects from a list of columns: main effects, interactions and powers,
/// each a list of [position, power] pairs.
struct TermsEditor: View {
    let columns: [String]
    @Binding var terms: JSONValue
    @State private var picked: [Int] = []

    private var list: [[[Int]]] {
        guard case .array(let effects) = terms else { return [] }
        return effects.map { e in
            guard case .array(let pairs) = e else { return [] }
            return pairs.compactMap { p in
                guard case .array(let ab) = p, ab.count == 2, case .number(let i) = ab[0], case .number(let k) = ab[1] else { return nil }
                return [Int(i), Int(k)]
            }
        }
    }

    private func set(_ effects: [[[Int]]]) {
        terms = effects.isEmpty ? .null
            : .array(effects.map { .array($0.map { .array([.number(Double($0[0])), .number(Double($0[1]))]) }) })
    }

    private func name(_ effect: [[Int]]) -> String {
        effect.map { p in
            let n = p[0] < columns.count ? columns[p[0]] : "?"
            return p[1] > 1 ? "\(n)^\(p[1])" : n
        }.joined(separator: " × ")
    }

    private var current: [[[Int]]] { list.isEmpty ? columns.indices.map { [[$0, 1]] } : list }

    var body: some View {
        List {
            Section("Effects") {
                ForEach(Array(current.enumerated()), id: \.offset) { _, e in Text(name(e)) }
                    .onDelete { offsets in
                        var all = current
                        all.remove(atOffsets: offsets)
                        set(all)
                    }
            }
            Section {
                Button("Add every two-way interaction") {
                    var all = current
                    for i in columns.indices { for j in columns.indices where j > i {
                        let e = [[i, 1], [j, 1]]
                        if !all.contains(e) { all.append(e) }
                    } }
                    set(all)
                }
                .tint(Color.primary)
                Button("Add squares") {
                    var all = current
                    for i in columns.indices where !all.contains([[i, 2]]) { all.append([[i, 2]]) }
                    set(all)
                }
                .tint(Color.primary)
                Button("Main effects only") { set([]) }.tint(Color.primary)
            }
            Section("Cross columns") {
                ForEach(Array(columns.enumerated()), id: \.offset) { i, c in
                    Button {
                        if let k = picked.firstIndex(of: i) { picked.remove(at: k) } else { picked.append(i) }
                    } label: {
                        HStack {
                            Text(c).foregroundStyle(Color.primary)
                            Spacer()
                            if picked.contains(i) {
                                Image("lucide-check").renderingMode(.template).foregroundStyle(Palette.accent)
                                    .accessibilityLabel("Chosen")
                            }
                        }
                    }
                }
                Button("Add \(picked.map { columns[$0] }.joined(separator: " × "))") {
                    var all = current
                    let e = picked.sorted().map { [$0, 1] }
                    if !all.contains(e) { all.append(e) }
                    set(all)
                    picked = []
                }
                .tint(Color.primary)
                .disabled(picked.count < 2)
            }
        }
        .navigationTitle("Effects")
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// A list of rows, each a small form (factors of a design, limits, …).
struct RowsEditor: View {
    let field: FieldSpec
    let table: TableInfo
    @Binding var rows: JSONValue

    private var list: [[String: JSONValue]] {
        guard case .array(let a) = rows else { return [] }
        return a.map { if case .object(let o) = $0 { return o } else { return [:] } }
    }

    private func set(_ all: [[String: JSONValue]]) { rows = .array(all.map(JSONValue.object)) }

    private func title(_ row: [String: JSONValue], _ i: Int) -> String {
        let first = (field.fields ?? []).first.flatMap { row[$0.key] }
        if case .string(let s)? = first, !s.isEmpty { return s }
        return "\(i + 1)"
    }

    var body: some View {
        List {
            ForEach(Array(list.enumerated()), id: \.offset) { i, row in
                NavigationLink(title(row, i)) {
                    RowForm(fields: field.fields ?? [], table: table,
                            values: Binding(get: { i < list.count ? list[i] : [:] },
                                            set: { var all = list; if i < all.count { all[i] = $0; set(all) } }))
                }
            }
            .onDelete { offsets in
                var all = list
                all.remove(atOffsets: offsets)
                set(all)
            }
            Button {
                var row: [String: JSONValue] = [:]
                let sub = field.fields ?? []
                for f in sub where row[f.key] == nil && shows(f, in: row, among: sub) { row[f.key] = f.start }
                set(list + [row])
            } label: {
                RowLabel("Add", icon: "plus")
            }
        }
        .navigationTitle(field.label)
        .navigationBarTitleDisplayMode(.inline)
    }
}

struct RowForm: View {
    let fields: [FieldSpec]
    let table: TableInfo
    @Binding var values: [String: JSONValue]
    var body: some View {
        Form { FieldSections(fields: fields, table: table, values: $values) }
            .navigationBarTitleDisplayMode(.inline)
            .modifier(SharedKeys(fields: fields, values: $values))
    }
}
