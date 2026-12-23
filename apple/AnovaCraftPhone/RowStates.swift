// Linked row states: one shared record per table of which rows are
// selected, excluded and hidden. Every plot rings the selected rows and the
// data grid highlights them, so selecting anywhere shows everywhere.
// Excluding or including rows changes what analyses use, so `revision`
// moves on and open reports compute again.

import SwiftUI

@MainActor
final class TableRows: ObservableObject {
    let table: String
    @Published private(set) var selected: Set<Int> = []
    @Published private(set) var excluded: Set<Int> = []
    @Published private(set) var hidden: Set<Int> = []
    @Published private(set) var total = 0
    /// Moves on whenever the rows analyses use change.
    @Published private(set) var revision = 0
    /// Moves on whenever other rows are hidden (3-D views leave them out).
    @Published private(set) var hiddenRevision = 0
    @Published var failure: String?

    init(table: String) {
        self.table = table
    }

    /// Selection modes, as the engine names them.
    enum Mode: String { case replace, extend, toggle, subtract }

    func load() async {
        do {
            let s: RowStatesReply = try await Engine.call("row_states", ["table": table])
            apply(s)
        } catch {
            failure = error.localizedDescription
        }
    }

    /// A script changed the table: read its rows again, and compute open
    /// reports again.
    func reload() async {
        await load()
        revision += 1
    }

    func select(_ rows: [Int], mode: Mode = .replace) async {
        if mode == .replace, Set(rows) == selected { return }
        await act("select", ["rows": rows, "mode": mode.rawValue])
    }

    func clear() async { if !selected.isEmpty { await act("clear") } }
    func invert() async { await act("invert") }
    func excludeSelected() async { await act("exclude") }
    func includeAll() async { await act("include_all") }
    func hideSelected() async { await act("hide") }
    func unhideAll() async { await act("unhide_all") }

    private func act(_ action: String, _ extra: [String: Any] = [:]) async {
        var args: [String: Any] = ["table": table, "action": action]
        args.merge(extra) { _, new in new }
        do {
            let s: RowStatesReply = try await Engine.call("set_rows", args)
            apply(s)
        } catch {
            failure = error.localizedDescription
        }
    }

    /// Take states another command returned (the Data menu's row
    /// commands); a reply whose change reached the reports computes them again.
    func adopt(_ s: RowStatesReply) { apply(s) }

    private func apply(_ s: RowStatesReply) {
        total = s.total
        let sel = Set(s.selected), exc = Set(s.excluded), hid = Set(s.hidden)
        if sel != selected { selected = sel }
        if exc != excluded { excluded = exc }
        if hid != hidden {
            hidden = hid
            hiddenRevision += 1
        }
        if s.reports_changed == true { revision += 1 }
    }
}

/// The row states of every open table, made when first asked for.
@MainActor
final class RowStore {
    static let shared = RowStore()
    private var tables: [String: TableRows] = [:]

    func rows(_ table: String) -> TableRows {
        if let t = tables[table] { return t }
        let t = TableRows(table: table)
        tables[table] = t
        Task { await t.load() }
        return t
    }

    /// A script changed `table`; nothing to do while no view shows its rows.
    func changed(_ table: String) async { await tables[table]?.reload() }

    func forget(_ table: String) { tables[table] = nil }
}

/// The row commands every plot, report and the data grid offer: the
/// desktop's row-state actions on the selection.
struct RowMenuItems: View {
    @ObservedObject var rows: TableRows

    var body: some View {
        let none = rows.selected.isEmpty
        Button("Clear selection") { Task { await rows.clear() } }.disabled(none)
        Button("Invert selection") { Task { await rows.invert() } }
        Button("Exclude selected rows") { Task { await rows.excludeSelected() } }.disabled(none)
        Button("Include all rows") { Task { await rows.includeAll() } }.disabled(rows.excluded.isEmpty)
        Button("Hide selected rows") { Task { await rows.hideSelected() } }.disabled(none)
        Button("Show all rows") { Task { await rows.unhideAll() } }.disabled(rows.hidden.isEmpty)
    }
}
