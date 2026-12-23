// AnovaCraft's actions for Shortcuts, Siri and Spotlight. Each runs
// AnovaCraft's own analysis code (through Agent) on the file the person
// picks. They are part of the app itself (not a separate extension, which
// would carry a second copy of the analysis engine): the system starts
// AnovaCraft in the background to run one when it is not already running.

import AppIntents
import Foundation
import UniformTypeIdentifiers

/// Run `body` on `file`'s table, closed again when it ends.
private func withTable<T>(_ file: IntentFile, _ body: (String) throws -> T) throws -> T {
    try Agent.withTable(of: file.data, named: file.filename) { table, _ in try body(table) }
}

/// The first lines of `text`, for the spoken or shown dialog.
private func brief(_ text: String) -> IntentDialog {
    let lines = text.split(separator: "\n", omittingEmptySubsequences: true).prefix(4).map(plain)
    return IntentDialog(stringLiteral: lines.joined(separator: "\n"))
}

/// One line of Markdown as plain text: no heading marks, bold, italics or code ticks,
/// since the Shortcuts dialog shows Markdown characters literally.
private func plain(_ line: Substring) -> String {
    var text = String(line)
    while text.hasPrefix("#") { text.removeFirst() }
    for mark in ["**", "__", "`"] { text = text.replacingOccurrences(of: mark, with: "") }
    return text.trimmingCharacters(in: .whitespaces)
}

/// Run `analysis` on the table and return its report as text.
private func report(_ table: String, _ analysis: String, _ settings: [String: Any]) throws -> String {
    let run = try Agent.call("run_analysis", ["table": table, "analysis": analysis, "settings": settings])
    let index = run.data["report"] as? Int ?? 0
    return try Agent.call("get_report", ["table": table, "report": index]).text
}

/// Split "a, b, c" into column names.
private func columns(_ text: String) -> [String] {
    text.split(separator: ",").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }
}

struct DescribeDataIntent: AppIntent {
    static let title: LocalizedStringResource = "Describe Data"
    static let description = IntentDescription(
        "Lists a data file's columns with their kind, missing values and ranges, and summary statistics of the numeric columns.")

    @Parameter(
        title: "Data File",
        // Data files the actions accept. App Intents needs a literal here.
        supportedTypeIdentifiers: [
            "public.comma-separated-values-text", "public.tab-separated-values-text", "public.plain-text",
            "public.json", "org.openxmlformats.spreadsheetml.sheet", "com.microsoft.excel.xls",
            "org.oasis-open.opendocument.spreadsheet", "com.anovacraft.project",
        ])
    var file: IntentFile

    static var parameterSummary: some ParameterSummary { Summary("Describe \(\.$file)") }

    func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        let (columns, summary) = try withTable(file) { table in
            (try Agent.call("describe_table", ["table": table]).text,
             try Agent.call("summarize_columns", ["table": table]).text)
        }
        let text = columns + "\n\n" + summary
        return .result(value: text, dialog: brief(columns))
    }
}

struct SummarizeColumnIntent: AppIntent {
    static let title: LocalizedStringResource = "Summarize Column"
    static let description = IntentDescription(
        "Distribution of one column: summary statistics, quantiles, normality tests and intervals.")

    @Parameter(
        title: "Data File",
        // Data files the actions accept. App Intents needs a literal here.
        supportedTypeIdentifiers: [
            "public.comma-separated-values-text", "public.tab-separated-values-text", "public.plain-text",
            "public.json", "org.openxmlformats.spreadsheetml.sheet", "com.microsoft.excel.xls",
            "org.oasis-open.opendocument.spreadsheet", "com.anovacraft.project",
        ])
    var file: IntentFile
    @Parameter(title: "Column")
    var column: String

    static var parameterSummary: some ParameterSummary { Summary("Summarize \(\.$column) in \(\.$file)") }

    func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        let text = try withTable(file) { try report($0, "distribution", ["column": column]) }
        return .result(value: text, dialog: brief(text))
    }
}

struct FitModelIntent: AppIntent {
    static let title: LocalizedStringResource = "Fit Linear Model"
    static let description = IntentDescription(
        "Fits a linear model (regression or ANOVA) of a response on one or more predictors and returns the report.")

    @Parameter(
        title: "Data File",
        // Data files the actions accept. App Intents needs a literal here.
        supportedTypeIdentifiers: [
            "public.comma-separated-values-text", "public.tab-separated-values-text", "public.plain-text",
            "public.json", "org.openxmlformats.spreadsheetml.sheet", "com.microsoft.excel.xls",
            "org.oasis-open.opendocument.spreadsheet", "com.anovacraft.project",
        ])
    var file: IntentFile
    @Parameter(title: "Response")
    var response: String
    @Parameter(title: "Predictors", description: "Column names separated by commas")
    var predictors: String

    static var parameterSummary: some ParameterSummary {
        Summary("Fit \(\.$response) on \(\.$predictors) in \(\.$file)")
    }

    func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        let text = try withTable(file) { try report($0, "linear-model", ["response": response, "predictors": columns(predictors)]) }
        return .result(value: text, dialog: brief(text))
    }
}

struct CompareGroupsIntent: AppIntent {
    static let title: LocalizedStringResource = "Compare Groups"
    static let description = IntentDescription(
        "Compares a measurement across the groups of a category column: means, tests and pairwise comparisons.")

    @Parameter(
        title: "Data File",
        // Data files the actions accept. App Intents needs a literal here.
        supportedTypeIdentifiers: [
            "public.comma-separated-values-text", "public.tab-separated-values-text", "public.plain-text",
            "public.json", "org.openxmlformats.spreadsheetml.sheet", "com.microsoft.excel.xls",
            "org.oasis-open.opendocument.spreadsheet", "com.anovacraft.project",
        ])
    var file: IntentFile
    @Parameter(title: "Measurement")
    var measurement: String
    @Parameter(title: "Group Column")
    var group: String

    static var parameterSummary: some ParameterSummary {
        Summary("Compare \(\.$measurement) by \(\.$group) in \(\.$file)")
    }

    func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        let text = try withTable(file) { try report($0, "bivariate", ["x": group, "y": measurement]) }
        return .result(value: text, dialog: brief(text))
    }
}

struct ControlChartIntent: AppIntent {
    static let title: LocalizedStringResource = "Check Process Stability"
    static let description = IntentDescription(
        "Control chart of a measured column with run-rule tests: individual values, or subgroup means and ranges.")

    @Parameter(
        title: "Data File",
        // Data files the actions accept. App Intents needs a literal here.
        supportedTypeIdentifiers: [
            "public.comma-separated-values-text", "public.tab-separated-values-text", "public.plain-text",
            "public.json", "org.openxmlformats.spreadsheetml.sheet", "com.microsoft.excel.xls",
            "org.oasis-open.opendocument.spreadsheet", "com.anovacraft.project",
        ])
    var file: IntentFile
    @Parameter(title: "Column")
    var column: String
    @Parameter(title: "Subgroup Size", default: 1, inclusiveRange: (1, 25))
    var subgroupSize: Int

    static var parameterSummary: some ParameterSummary {
        Summary("Chart \(\.$column) in \(\.$file)") { \.$subgroupSize }
    }

    func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        let chart = subgroupSize > 1 ? "mean-range" : "individuals-moving-range"
        let text = try withTable(file) { try report($0, "control-chart", ["column": column, "chart": chart, "subgroup_size": subgroupSize]) }
        return .result(value: text, dialog: brief(text))
    }
}

struct CorrelationsIntent: AppIntent {
    static let title: LocalizedStringResource = "Correlate Columns"
    static let description = IntentDescription("Pearson correlations of two or more columns, with tests.")

    @Parameter(
        title: "Data File",
        // Data files the actions accept. App Intents needs a literal here.
        supportedTypeIdentifiers: [
            "public.comma-separated-values-text", "public.tab-separated-values-text", "public.plain-text",
            "public.json", "org.openxmlformats.spreadsheetml.sheet", "com.microsoft.excel.xls",
            "org.oasis-open.opendocument.spreadsheet", "com.anovacraft.project",
        ])
    var file: IntentFile
    @Parameter(title: "Columns", description: "Column names separated by commas")
    var names: String

    static var parameterSummary: some ParameterSummary { Summary("Correlate \(\.$names) in \(\.$file)") }

    func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        let text = try withTable(file) { try report($0, "correlations", ["columns": columns(names)]) }
        return .result(value: text, dialog: brief(text))
    }
}

/// One of AnovaCraft's analyses, for Run Analysis.
struct AnalysisEntity: AppEntity, Identifiable {
    static let typeDisplayRepresentation: TypeDisplayRepresentation = "Analysis"
    static let defaultQuery = AnalysisQuery()

    let id: String
    let menu: String
    let summary: String

    var displayRepresentation: DisplayRepresentation {
        DisplayRepresentation(title: "\(id)", subtitle: "\(menu): \(summary)")
    }
}

struct AnalysisQuery: EntityStringQuery {
    private func all() throws -> [AnalysisEntity] {
        let list = try Agent.call("list_analyses").data["analyses"] as? [[String: Any]] ?? []
        return list.compactMap { item in
            guard let kind = item["analysis"] as? String else { return nil }
            return AnalysisEntity(
                id: kind, menu: item["menu"] as? String ?? "", summary: item["summary"] as? String ?? "")
        }
    }

    func entities(for identifiers: [String]) async throws -> [AnalysisEntity] {
        try all().filter { identifiers.contains($0.id) }
    }

    func entities(matching string: String) async throws -> [AnalysisEntity] {
        let needle = string.lowercased()
        return try all().filter { $0.id.contains(needle) || $0.summary.lowercased().contains(needle) }
    }

    func suggestedEntities() async throws -> [AnalysisEntity] { try all() }
}

struct RunAnalysisIntent: AppIntent {
    static let title: LocalizedStringResource = "Run Analysis"
    static let description = IntentDescription(
        "Runs any AnovaCraft analysis on a data file and returns an AnovaCraft project with the report, to open in the app. Settings are JSON, as in the scripting reference (for example {\"column\": \"Weight\"}).")

    @Parameter(
        title: "Data File",
        // Data files the actions accept. App Intents needs a literal here.
        supportedTypeIdentifiers: [
            "public.comma-separated-values-text", "public.tab-separated-values-text", "public.plain-text",
            "public.json", "org.openxmlformats.spreadsheetml.sheet", "com.microsoft.excel.xls",
            "org.oasis-open.opendocument.spreadsheet", "com.anovacraft.project",
        ])
    var file: IntentFile
    @Parameter(title: "Analysis")
    var analysis: AnalysisEntity
    @Parameter(title: "Settings (JSON)", default: "{}")
    var settings: String

    static var parameterSummary: some ParameterSummary {
        Summary("Run \(\.$analysis) on \(\.$file)") { \.$settings }
    }

    func perform() async throws -> some IntentResult & ReturnsValue<IntentFile> & ProvidesDialog {
        guard let data = settings.data(using: .utf8),
              let parsed = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw AgentFailure(message: "Settings must be a JSON object, such as {\"column\": \"Weight\"}.")
        }
        let base = (file.filename as NSString).deletingPathExtension
        let name = (base.isEmpty ? "Analysis" : base) + ".acraft"
        let (text, project) = try Agent.withTable(of: file.data, named: file.filename) { table, folder in
            (try report(table, analysis.id, parsed), try Agent.file(of: table, named: name, in: folder))
        }
        return .result(value: IntentFile(data: project, filename: name, type: UTType("com.anovacraft.project")), dialog: brief(text))
    }
}

/// Design types for Create Design.
enum DesignKind: String, AppEnum {
    case fullFactorial = "full-factorial"
    case fractionalFactorial = "fractional-factorial"
    case plackettBurman = "plackett-burman"
    case definitiveScreening = "definitive-screening"
    case centralComposite = "central-composite"
    case boxBehnken = "box-behnken"

    static let typeDisplayRepresentation: TypeDisplayRepresentation = "Design"
    static let caseDisplayRepresentations: [DesignKind: DisplayRepresentation] = [
        .fullFactorial: "Full factorial (2 levels)",
        .fractionalFactorial: "Half fraction",
        .plackettBurman: "Plackett–Burman screening",
        .definitiveScreening: "Definitive screening",
        .centralComposite: "Central composite (response surface)",
        .boxBehnken: "Box–Behnken (response surface)",
    ]
}

struct CreateDesignIntent: AppIntent {
    static let title: LocalizedStringResource = "Create Experiment Design"
    static let description = IntentDescription(
        "Builds a designed experiment and returns its run sheet as a CSV file, with an empty Response column for the results.")

    @Parameter(title: "Design")
    var design: DesignKind
    @Parameter(
        title: "Factors",
        description: "Each factor's name, low and high setting, separated by commas: Temperature 150 200, Time 10 30")
    var factors: String
    @Parameter(title: "Center Points", default: 0, inclusiveRange: (0, 20))
    var centerPoints: Int

    static var parameterSummary: some ParameterSummary {
        Summary("Create a \(\.$design) design for \(\.$factors)") { \.$centerPoints }
    }

    func perform() async throws -> some IntentResult & ReturnsValue<IntentFile> & ProvidesDialog {
        var list: [[String: Any]] = []
        for part in factors.split(separator: ",") {
            let words = part.split(separator: " ").map(String.init)
            guard words.count >= 3, let low = Double(words[words.count - 2]), let high = Double(words[words.count - 1])
            else {
                throw AgentFailure(message: "Write each factor as a name then its low and high setting, such as \"Time 10 30\".")
            }
            list.append(["name": words.dropLast(2).joined(separator: " "), "low": low, "high": high])
        }
        var args: [String: Any] = ["design": design.rawValue, "factors": list, "center_points": centerPoints]
        if design == .fractionalFactorial { args["fraction"] = 1 }
        let created = try Agent.call("create_design", args)
        let tables = (created.data["new_tables"] as? [[String: Any]] ?? []).compactMap { $0["id"] as? String }
        defer { Agent.close(tables) }
        guard let table = tables.first else { throw AgentFailure(message: "The design made no table.") }
        let csv = try Agent.withFolder { try Agent.file(of: table, named: "Design.csv", in: $0) }
        return .result(value: IntentFile(data: csv, filename: "Design.csv", type: .commaSeparatedText), dialog: brief(created.text))
    }
}

struct AskManualIntent: AppIntent {
    static let title: LocalizedStringResource = "Ask the AnovaCraft Manual"
    static let description = IntentDescription("Finds the passages of AnovaCraft's manuals that answer a question.")

    @Parameter(title: "Question")
    var question: String

    func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        let text = try Agent.call("search_manual", ["query": question, "limit": 3]).text
        return .result(value: text, dialog: brief(text))
    }
}

struct AnovaCraftShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: DescribeDataIntent(),
            phrases: ["Describe data with \(.applicationName)"],
            shortTitle: "Describe Data",
            systemImageName: "tablecells")
        AppShortcut(
            intent: CreateDesignIntent(),
            phrases: ["Design an experiment with \(.applicationName)"],
            shortTitle: "Create Design",
            systemImageName: "square.grid.3x3")
        AppShortcut(
            intent: AskManualIntent(),
            phrases: ["Ask the \(.applicationName) manual"],
            shortTitle: "Ask the Manual",
            systemImageName: "book")
    }
}
