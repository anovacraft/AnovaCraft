// The iPhone app's bridge to the AnovaCraft engine (crates/app-agent/src/phone.rs):
// one C function, a command name and JSON arguments in, JSON out. Every
// statistic, table cell and plot comes from the engine; Swift only draws.

import Foundation

/// A command the engine refused or could not finish; the message is its own.
struct EngineError: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

enum Engine {
    /// Run `command` off the main thread and decode its answer as `T`.
    static func call<T: Decodable>(_ command: String, _ args: [String: Any] = [:], as type: T.Type = T.self) async throws -> T {
        let json = try JSONSerialization.data(withJSONObject: args)
        let argsText = String(data: json, encoding: .utf8) ?? "{}"
        let data = try await Task.detached(priority: .userInitiated) {
            try callNow(command, argsText)
        }.value
        return try JSONDecoder().decode(T.self, from: data)
    }

    /// Run `command` and ignore its answer beyond success.
    static func run(_ command: String, _ args: [String: Any] = [:]) async throws {
        let _: Empty = try await call(command, args)
    }

    /// The raw answer of one call, checked for `"ok": true`.
    static func callNow(_ command: String, _ args: String) throws -> Data {
        let pointer = command.withCString { c in args.withCString { a in anovacraft_phone_call(c, a) } }
        guard let pointer else { throw EngineError(message: "AnovaCraft gave no answer.") }
        defer { anovacraft_agent_free(pointer) }
        let data = Data(bytes: pointer, count: strlen(pointer))
        // Quotes inside texts are escaped, so this is found only as a member;
        // large answers are then parsed once, by the caller.
        if data.range(of: Data(#""ok":false"#.utf8)) != nil {
            let status = try JSONDecoder().decode(Status.self, from: data)
            if !status.ok { throw EngineError(message: status.error ?? "The step failed.") }
        }
        Autosaver.changed(by: command)
        return data
    }

    private struct Status: Decodable {
        let ok: Bool
        let error: String?
    }

    struct Empty: Decodable {}
}

// MARK: - What the engine answers

struct ColumnInfo: Decodable, Hashable {
    let name: String
    /// "continuous", "nominal" or "ordinal".
    let level: String
    let numeric: Bool
}

struct ReportInfo: Decodable, Hashable, Identifiable {
    /// The engine's number for the report, the same while others are run
    /// and removed (crates/app-agent/src/phone/report_ids.rs). Small numbers
    /// are positions, for the report just run (0).
    let index: Int
    let title: String
    let analysis: String
    var id: Int { index }
}

struct TableInfo: Decodable, Hashable, Identifiable {
    let id: String
    let name: String
    let rows: Int
    let columns: [ColumnInfo]
    let reports: [ReportInfo]
    /// Reports run on the phone and not yet saved.
    let added: Int
    /// The data or row states changed since the table was opened or saved.
    let changed: Bool?
    /// Changes whenever the table's data does.
    let data: Int?
    /// Where a table imported from a database or the web was read from.
    let source: String?
    /// Refreshing it asks for the database's password.
    let source_password: Bool?
}

struct Opened: Decodable {
    let tables: [TableInfo]
    let notes: [String]?
    let project: Bool?
}

struct SampleInfo: Decodable, Hashable, Identifiable {
    let name: String
    let topic: String
    let description: String
    var id: String { name }
}

struct SampleList: Decodable { let samples: [SampleInfo] }

struct RowsPage: Decodable {
    let columns: [String]
    let start: Int
    let rows: [[String]]
    let excluded: [Bool]
    let total: Int
}

struct Effect: Decodable, Hashable {
    let name: String
    let p: Double?
    /// −log₁₀ p (null when not finite).
    let logworth: Double?
}

struct ReportSection: Decodable {
    let title: String
    /// "table", "note", "formula", "pareto", "chart" (drawn natively from
    /// `chart`) or "plot" (a picture to fetch).
    let kind: String
    let closed: Bool
    let columns: [String]?
    let rows: [[String]]?
    let numeric: [Bool]?
    let text: String?
    let test: String?
    let effects: [Effect]?
    let chart: ChartData?
    /// The plot is a contour map (its look is set with `set_contour_style`).
    let contours: Bool?
}

struct ReportContent: Decodable {
    /// The report's number (`ReportInfo.index`).
    let report: Int?
    let title: String
    let analysis: String
    let sections: [ReportSection]
    /// The report shows a Response Explorer (fetched with `explorer`).
    let explorer: Bool?
    /// The report shows the 3-D surface profiler (fetched with `surface`).
    let surface: Bool?
    /// The 3-D surface's card title when it is not a model's profiler.
    let surface_title: String?
    /// The report shows a rotatable 3-D scatter plot (fetched with `scatter3d`).
    let scatter3d: Bool?
    /// The 3-D view's own switches (drop lines, wireframe, floor map…).
    let view_switches: [ReportSwitch]?
}

struct PlotPicture: Decodable { let png: String }

