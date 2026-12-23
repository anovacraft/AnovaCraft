// The columns selected in a table's data grid, kept per table in the order
// they were selected, and the starting values a form takes from them and
// from the selected rows (the engine's `prefill_form`), as the desktop's
// dialogs fill their main column roles from the grid's selection.

import SwiftUI

@MainActor
final class ColumnStore: ObservableObject {
    static let shared = ColumnStore()
    @Published private var tables: [String: [String]] = [:]

    func columns(_ table: String) -> [String] { tables[table] ?? [] }

    func contains(_ table: String, _ column: String) -> Bool { columns(table).contains(column) }

    /// Add or remove `column`; with `only`, it becomes the whole selection
    /// (or none, when it was the only one selected).
    func toggle(_ table: String, _ column: String, only: Bool) {
        var now = columns(table)
        if only {
            now = now == [column] ? [] : [column]
        } else if let i = now.firstIndex(of: column) {
            now.remove(at: i)
        } else {
            now.append(column)
        }
        tables[table] = now
    }

    func set(_ table: String, _ columns: [String]) { tables[table] = columns }

    func clear(_ table: String) { tables[table] = nil }

    /// Keep only the columns the table still has, under their new names
    /// when a column was renamed in place.
    func keep(_ table: String, in names: [String]) {
        let now = columns(table).filter(names.contains)
        if now != columns(table) { tables[table] = now }
    }
}

private struct PrefillReply: Decodable { let values: [String: JSONValue] }

/// Fill a new form's values from the table's selected columns and rows,
/// once, over the defaults.
struct StartFromSelection: ViewModifier {
    let table: String
    let form: String
    @Binding var values: [String: JSONValue]
    @State private var done = false

    func body(content: Content) -> some View {
        content.task {
            guard !done else { return }
            done = true
            let columns = ColumnStore.shared.columns(table)
            let rows = RowStore.shared.rows(table).selected.count
            guard !columns.isEmpty || rows > 0 else { return }
            let args: [String: Any] = ["table": table, "form": form, "columns": columns, "rows": rows]
            guard let reply: PrefillReply = try? await Engine.call("prefill_form", args) else { return }
            for (key, value) in reply.values { values[key] = value }
        }
    }
}
