// Editing a table's data: the engine's editing commands
// (crates/app-agent/src/phone/editing.rs) and the undo state they answer
// with. Every change goes through the engine, which keeps one Undo list for
// the whole app.

import Foundation

/// What Undo and Redo would do next, and whether the table has unsaved changes.
struct EditState: Decodable, Equatable {
    var undo: String?
    var redo: String?
    var changed: Bool
    /// Changes whenever the table's data does (`TableInfo.data`).
    var data: Int?
    /// Columns computed by formulas.
    var formulas: [Int]

    static let none = EditState(undo: nil, redo: nil, changed: false, data: nil, formulas: [])
}

/// The answer of an editing command.
struct EditResult: Decodable {
    let state: EditState
    /// The edited cell as stored (`edit_cell`).
    let text: String?
    /// The column made or changed (`insert_column`, `set_formula`).
    let column: Int?
    /// Values that could not be converted and became missing (`set_type`).
    let lost: Int?
    /// What Undo or Redo did.
    let undone: String?
    let redone: String?
    /// Tables Undo or Redo changed or opened again.
    let tables: [String]?
    /// Tables Undo closed.
    let closed: [String]?
}

/// One column's settings, for its editor.
struct ColumnDetail: Decodable {
    let name: String
    /// "numeric", "text", "date", "datetime", "time" or "duration".
    let kind: String
    /// "continuous", "nominal" or "ordinal".
    let level: String
    let formula: String?
    /// Stored value → label.
    let labels: [String: String]
    /// Titles of the reports that use the column.
    let usedBy: [String]
    /// How a date or time column is shown (nil for other columns).
    let display: DateDisplay?

    enum CodingKeys: String, CodingKey {
        case name, kind, level, formula, labels, display
        case usedBy = "used_by"
    }
}

/// How a date or time column shows its values: decimal places of seconds
/// and the offset from UTC in minutes (values are stored in UTC).
struct DateDisplay: Decodable, Equatable {
    var digits: Int
    var offset: Int

    /// Offsets offered: whole hours from −12 to +14 and the common half- and
    /// three-quarter-hour ones, as on the desktop.
    static let offsets = [
        -720, -660, -600, -540, -480, -420, -360, -300, -240, -210, -180, -120, -60, 0, 60, 120, 180, 210, 240,
        270, 300, 330, 345, 360, 420, 480, 540, 570, 600, 660, 720, 765, 780, 840,
    ]

    static func offsetLabel(_ minutes: Int) -> String {
        if minutes == 0 { return "UTC" }
        let a = abs(minutes)
        return String(format: "UTC %@%02d:%02d", minutes < 0 ? "−" : "+", a / 60, a % 60)
    }
}

/// The answer of a grid tool (crates/app-agent/src/phone/grid.rs).
struct GridReply: Decodable {
    let state: EditState?
    /// Copied text (`copy_cells`, `cut_cells`).
    let text: String?
    /// What a paste did, and the rows × columns it pasted.
    let message: String?
    let size: [Int]?
    /// Cells a replacement changed, and matching cells it left alone.
    let changed: Int?
    let skipped: Int?
    /// Values lost when day and month were swapped.
    let lost: Int?
}

/// The next matching cell (`[row, column]`) and every row with a match.
struct FindReply: Decodable {
    let cell: [Int]?
    let rows: [Int]
}

struct RowListReply: Decodable {
    let rows: [Int]
}

/// The small chart above a column's name.
struct HeadingChartData: Decodable {
    /// "histogram", "levels", "line" or "empty".
    let kind: String
    /// Rows per bar (histogram bins or levels).
    let bars: [Int]?
    /// Level names, one per bar.
    let labels: [String]?
    /// Values in row order (date and time columns).
    let points: [Double]?
    let min: Double?
    let max: Double?
    let missing: Int
}

struct HeadingChartsReply: Decodable {
    let charts: [HeadingChartData]
}

/// Data types a column can hold, in menu order.
enum ColumnKind: String, CaseIterable, Identifiable {
    case numeric, text, date, datetime, time, duration
    var id: String { rawValue }

    var label: String {
        switch self {
        case .numeric: "Number"
        case .text: "Text"
        case .date: "Date"
        case .datetime: "Date and time"
        case .time: "Time of day"
        case .duration: "Duration"
        }
    }
}

/// Measurement levels, in menu order.
enum ColumnLevel: String, CaseIterable, Identifiable {
    case continuous, nominal, ordinal
    var id: String { rawValue }

    var label: String {
        switch self {
        case .continuous: "Continuous"
        case .nominal: "Nominal"
        case .ordinal: "Ordinal"
        }
    }
}

enum DataEditing {
    /// Run editing command `command` on table `table`.
    @discardableResult
    static func run(_ command: String, table: String, _ args: [String: Any] = [:]) async throws -> EditResult {
        var all = args
        all["table"] = table
        return try await Engine.call(command, all)
    }

    /// Run grid tool `command` on table `table`.
    static func grid<T: Decodable>(_ command: String, table: String, _ args: [String: Any] = [:]) async throws -> T {
        var all = args
        all["table"] = table
        return try await Engine.call(command, all)
    }

    static func column(table: String, index: Int) async throws -> ColumnDetail {
        try await Engine.call("column", ["table": table, "column": index])
    }

    /// How a formula refers to column `name`: by name when it is a plain
    /// identifier, otherwise through `col("…")`.
    static func reference(to name: String) -> String {
        let plain = name.first.map { $0.isLetter || $0 == "_" } ?? false
            && name.allSatisfy { $0.isLetter || $0.isNumber || $0 == "_" }
            && name.allSatisfy(\.isASCII)
        if plain { return name }
        let escaped = name.replacingOccurrences(of: "\\", with: "\\\\").replacingOccurrences(of: "\"", with: "\\\"")
        return "col(\"\(escaped)\")"
    }
}
