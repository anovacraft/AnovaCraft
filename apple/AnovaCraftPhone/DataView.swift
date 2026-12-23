// A table's rows as an editable grid: it scrolls both ways with the column
// names kept on top and loads from the engine a page at a time. Tapping a
// cell opens it in the edit bar above the keyboard; Return stores the value
// and moves down. Column headings and row numbers open menus for inserting,
// deleting and editing (press and hold); the toolbar holds Undo, Redo and
// Add. Tapping a row number or a column heading selects it; in Select mode
// taps add to the selection or take from it, and a cell's tap picks its
// row. Selected rows are highlighted, as every plot of the table rings them,
// and selected columns fill the main roles of the forms opened next. The
// bar below holds Select, the selection, the Edit menu (clipboard, clear,
// fill down, delete several rows or columns), Find and replace, New
// analysis and the Data menu, which opens as a sheet over the lower part of
// the grid. Pressing and holding a cell offers the clipboard and picks a
// block of cells. Small charts above the column names select the rows of
// the bar tapped.

import SwiftUI
import UIKit

/// A cell of the grid (row and column indices).
struct CellRef: Hashable {
    let row: Int
    let column: Int
}

/// The sheet the data screen shows.
enum DataSheet: Identifiable {
    case column(Int)
    /// A new formula column, inserted at this index.
    case newFormula(Int)
    /// Several rows or columns, inserted at this index.
    case add(AddedCells, Int)
    /// A cell's whole text.
    case text(CellRef)
    var id: String {
        switch self {
        case .column(let j): "column-\(j)"
        case .newFormula(let at): "formula-\(at)"
        case .add(let what, let at): "add-\(what.rawValue)-\(at)"
        case .text(let c): "text-\(c.row)-\(c.column)"
        }
    }
}

struct DataScreen: View {
    @EnvironmentObject private var library: Library
    let table: String

    var body: some View {
        if let doc = library.owner(of: table) {
            DataGrid(doc: doc, table: table, states: RowStore.shared.rows(table))
        } else {
            Gone()
        }
    }
}

private struct DataGrid: View {
    @EnvironmentObject private var library: Library
    @Environment(\.tabPages) private var pages
    @ObservedObject var doc: OpenDocument
    let table: String
    @ObservedObject var states: TableRows
    @State private var columns: [String] = []
    @State private var rows: [[String]] = []
    @State private var excluded: [Bool] = []
    @State private var total = 0
    @State private var loading = false
    @State private var cursor: CellRef?
    @State private var draft = ""
    @FocusState private var typing: Bool
    @State private var edits = EditState.none
    @State private var sheet: DataSheet?
    @State private var lostValues: Int?
    /// Cells being stored now, and whether the table changed meanwhile.
    @State private var storing = 0
    @State private var missed = false
    @ObservedObject private var picked = ColumnStore.shared
    @State private var selecting = false
    @State private var dataMenu = false
    @State private var newAnalysis = false
    @State private var block: CellBlock?
    @State private var finding = false
    @State private var findText = ""
    @State private var replacement = ""
    @State private var matchCase = false
    @State private var found: CellRef?
    @State private var matchRows: [Int] = []
    @State private var findStatus = ""
    @State private var charts: [HeadingChartData] = []
    @AppStorage("gridColumnCharts") private var showCharts = true

    private let cellWidth: CGFloat = 112
    private let numberWidth: CGFloat = 52
    private let page = 200

    private var info: TableInfo? { doc.table(table) }

    var body: some View {
        ScrollViewReader { scroller in
            ScrollView([.horizontal, .vertical]) {
                LazyVStack(alignment: .leading, spacing: 0, pinnedViews: [.sectionHeaders]) {
                    Section {
                        ForEach(rows.indices, id: \.self) { i in
                            row(i).id(i).onAppear { if i == rows.count - 20 { Task { await more() } } }
                        }
                        if rows.count < total {
                            ProgressView().frame(height: 44).onAppear { Task { await more() } }
                        }
                    } header: {
                        header
                    }
                }
            }
            .onChange(of: cursor) { c in
                if let c { withAnimation { scroller.scrollTo(c.row) } }
            }
            .onChange(of: found) { c in
                if let c { withAnimation { scroller.scrollTo(c.row) } }
            }
        }
        .scrollDismissesKeyboard(.never)
        .safeAreaInset(edge: .bottom) {
            if finding { findBar } else if cursor != nil { editBar } else { selectionBar }
        }
        .navigationTitle(info?.name ?? "Data")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar { toolbar }
        .sheet(item: $sheet) { which in
            switch which {
            case .column(let j):
                ColumnEditor(table: table, index: j) { await changed(reload: true) }
            case .newFormula(let at):
                FormulaColumnEditor(table: table, columns: columns, at: at) { await changed(reload: true) }
            case .add(let what, let at):
                AddCellsSheet(what: what) { count, name, kind in
                    if what == .rows {
                        return await step("insert_rows", ["at": at, "count": count])
                    }
                    return await step("insert_column", ["at": at, "count": count, "name": name, "kind": kind.rawValue])
                }
            case .text(let c):
                CellTextSheet(title: textTitle(c), readOnly: edits.formulas.contains(c.column), text: cellText(c)) { text in
                    await commit(at: c, text: text)
                }
            }
        }
        .alert(lostMessage, isPresented: Binding(get: { lostValues != nil }, set: { if !$0 { lostValues = nil } })) {
            Button("Undo") { Task { await undo() } }
            Button("Keep", role: .cancel) {}
        }
        .sheet(isPresented: $dataMenu) {
            if let doc = library.owner(of: table), let info {
                DataMenuSheet(doc: doc, table: info)
                    .presentationDetents([.medium, .large])
                    .modifier(GridStaysUsable())
            }
        }
        .sheet(isPresented: $newAnalysis) {
            if let doc = library.owner(of: table), let info {
                QuickPicker(doc: doc, table: info) { index in
                    library.push(Route.report(doc.id, table, index), on: pages)
                }
            }
        }
        .task {
            if rows.isEmpty { await more() }
            await readState()
            await loadCharts()
        }
        .onChange(of: states.revision) { _ in Task { await reloadRows(); await loadCharts() } }
        .onChange(of: info?.data) { now in
            // Changed by something else than this grid: the Data menu, a script.
            guard let now, now != edits.data else { return }
            // A cell still being stored reloads the grid itself.
            guard storing == 0 else { missed = true; return }
            Task {
                let shown = edits.data
                await readState()
                // The table's details can arrive late, from an earlier edit made here.
                guard edits.data != shown else { return }
                cursor = nil
                block = nil
                resetFind()
                await reloadRows()
                await loadCharts()
            }
        }
        .onChange(of: showCharts) { _ in Task { await loadCharts() } }
        .onChange(of: findText) { _ in resetFind() }
        .onChange(of: matchCase) { _ in resetFind() }
    }

    private var lostMessage: String {
        let n = lostValues ?? 0
        return "\(n) value\(n == 1 ? "" : "s") could not be converted and \(n == 1 ? "is" : "are") now missing."
    }

    // MARK: - Grid

    private let chartHeight: CGFloat = 30

    private var header: some View {
        VStack(spacing: 0) {
            if showCharts { chartRow }
            nameRow
        }
        .background(.bar)
    }

    private var chartRow: some View {
        HStack(spacing: 0) {
            Color.clear.frame(width: numberWidth + 8, height: chartHeight)
            ForEach(columns.indices, id: \.self) { j in
                Group {
                    if j < charts.count {
                        HeadingChartView(chart: charts[j]) { bar in Task { await pickBar(column: j, bar: bar) } }
                    } else {
                        Color.clear
                    }
                }
                .frame(width: cellWidth, height: chartHeight - 6)
                .padding(.horizontal, 6)
                .padding(.top, 6)
                .accessibilityElement(children: .contain)
                .accessibilityLabel("Chart of \(columns[j])")
            }
        }
    }

    private var nameRow: some View {
        HStack(spacing: 0) {
            Text("Row").frame(width: numberWidth, alignment: .trailing).padding(.trailing, 8)
            ForEach(columns.indices, id: \.self) { j in
                let isPicked = picked.contains(table, columns[j])
                Menu {
                    Button(isPicked ? "Remove column from selection" : "Add column to selection") {
                        ColumnStore.shared.toggle(table, columns[j], only: false)
                    }
                    Button("Edit column") { sheet = .column(j) }
                    Button("Insert column before") { Task { await insertColumn(at: j) } }
                    Button("Insert column after") { Task { await insertColumn(at: j + 1) } }
                    Button("Insert columns…") { sheet = .add(.columns, j) }
                    Button("Insert formula column before") { sheet = .newFormula(j) }
                    Button("Insert formula column after") { sheet = .newFormula(j + 1) }
                    Button("Delete column", role: .destructive) { Task { await deleteColumn(j) } }
                    if pickedIndices.count > 1 && isPicked {
                        Button("Delete selected columns", role: .destructive) { Task { await deleteSelectedColumns() } }
                    }
                } label: {
                    let column = info?.columns.first(where: { $0.name == columns[j] })
                    HStack(spacing: 4) {
                        if let level = column?.level {
                            LevelIcon(level: level)
                        }
                        Text(columns[j]).lineLimit(1)
                    }
                    // Over numbers the heading lines up with their right edge.
                    .frame(width: cellWidth, alignment: column?.numeric == true ? .trailing : .leading)
                    .padding(.horizontal, 6)
                    .frame(height: 36)
                    .background(isPicked ? Palette.accent.opacity(0.22) : Color.clear)
                    .contentShape(Rectangle())
                } primaryAction: {
                    ColumnStore.shared.toggle(table, columns[j], only: !selecting)
                }
                .foregroundStyle(Color.primary)
                .accessibilityLabel("Column \(columns[j])")
                .accessibilityAddTraits(isPicked ? .isSelected : [])
            }
        }
        .font(.footnote.weight(.semibold))
        .frame(height: 36)
    }

    private func row(_ i: Int) -> some View {
        let out = i < excluded.count && excluded[i]
        let numeric = info?.columns.map(\.numeric) ?? []
        let chosen = states.selected.contains(i)
        return HStack(spacing: 0) {
            Menu {
                Section {
                    Button(chosen ? "Remove from selection" : "Add to selection") {
                        Task { await states.select([i], mode: chosen ? .subtract : .extend) }
                    }
                }
                Section { RowMenuItems(rows: states) }
                Button("Insert row above") { Task { await insertRows(at: i) } }
                Button("Insert row below") { Task { await insertRows(at: i + 1) } }
                Button("Insert rows…") { sheet = .add(.rows, i) }
                Button("Delete row", role: .destructive) { Task { await deleteRow(i) } }
                if chosen && states.selected.count > 1 {
                    Button("Delete selected rows", role: .destructive) { Task { await deleteSelectedRows() } }
                }
            } label: {
                HStack(spacing: 2) {
                    if out {
                        Text("⊘").accessibilityLabel("Excluded")
                    }
                    Text("\(i + 1)")
                }
                .font(.footnote.monospacedDigit())
                .foregroundStyle(Color.secondary)
                .frame(width: numberWidth, height: 34, alignment: .trailing)
                .contentShape(Rectangle())
            } primaryAction: {
                Task { await pickRow(i) }
            }
            .padding(.trailing, 8)
            .accessibilityLabel("Row \(i + 1)")
            .accessibilityAddTraits(chosen ? .isSelected : [])
            ForEach(rows[i].indices, id: \.self) { j in
                let isNumber = j < numeric.count && numeric[j]
                let ref = CellRef(row: i, column: j)
                let here = cursor == ref || (finding && found == ref)
                let inBlock = block?.contains(ref) == true
                Text(isNumber ? GridNumber.shown(rows[i][j]) : rows[i][j])
                    .font(isNumber ? .subheadline.monospacedDigit() : .subheadline)
                    .lineLimit(1)
                    .frame(width: cellWidth, height: 34, alignment: isNumber ? .trailing : .leading)
                    .padding(.horizontal, 6)
                    .background(inBlock ? Palette.accent.opacity(0.22)
                                : columnPicked(j) ? Palette.accent.opacity(0.12) : Color.clear)
                    .overlay {
                        if here {
                            RoundedRectangle(cornerRadius: 3).stroke(Palette.accent, lineWidth: 2)
                        }
                    }
                    .contentShape(Rectangle())
                    .onTapGesture {
                        if selecting {
                            Task { await pickRow(i) }
                        } else {
                            block = nil
                            select(ref)
                        }
                    }
                    .contextMenu { cellMenu(ref) }
                    .accessibilityAddTraits(.isButton)
                    .accessibilityLabel("\(columns.indices.contains(j) ? columns[j] : ""), row \(i + 1): \(rows[i][j])")
                    .accessibilityAddTraits(inBlock ? .isSelected : [])
            }
        }
        .foregroundStyle(out ? .secondary : .primary)
        .frame(height: 34)
        .background(chosen ? Palette.accent.opacity(0.22) : i.isMultiple(of: 2) ? Color.clear : Color(.secondarySystemBackground))
    }

    private func columnPicked(_ j: Int) -> Bool { columns.indices.contains(j) && picked.contains(table, columns[j]) }

    /// A tap on row `i`'s number (or, in Select mode, on its cells).
    private func pickRow(_ i: Int) async {
        let chosen = states.selected.contains(i)
        if selecting {
            await states.select([i], mode: chosen ? .subtract : .extend)
        } else if chosen && states.selected.count == 1 {
            await states.clear()
        } else {
            await states.select([i])
        }
    }

    // MARK: - Selection bar

    private var selectionSummary: String {
        let r = states.selected.count
        let c = picked.columns(table).count
        var parts: [String] = []
        if let b = block { parts.append("\(b.count) cell\(b.count == 1 ? "" : "s")") }
        if r > 0 { parts.append("\(r) row\(r == 1 ? "" : "s")") }
        if c > 0 { parts.append("\(c) column\(c == 1 ? "" : "s")") }
        return parts.isEmpty ? "None selected" : parts.joined(separator: " · ")
    }

    private var selectionBar: some View {
        HStack(spacing: 16) {
            Button(selecting ? "Done" : "Select") { selecting.toggle() }
                .fontWeight(selecting ? .semibold : .regular)
            Menu {
                Button("Select all rows") {
                    Task { try? await rowCommand("row_action", ["table": table, "action": "select_all"], rows: states) }
                }
                Button("Select all columns") { ColumnStore.shared.set(table, columns) }
                Button("Clear row selection") { Task { await states.clear() } }
                    .disabled(states.selected.isEmpty)
                Button("Clear column selection") { ColumnStore.shared.clear(table) }
                    .disabled(picked.columns(table).isEmpty)
            } label: {
                Text(selectionSummary).font(.subheadline.monospacedDigit()).lineLimit(1)
            }
            .foregroundStyle(Color.secondary)
            .accessibilityLabel("Selection: \(selectionSummary)")
            Spacer()
            editMenu
            Button { startFind() } label: { Icon(name: "search", size: 22) }
                .accessibilityLabel("Find and replace")
            Button { newAnalysis = true } label: { Icon(name: "plus", size: 22) }
                .accessibilityLabel("New analysis")
            Button { close(); dataMenu = true } label: { Icon(name: "sliders-horizontal", size: 22) }
                .accessibilityLabel("Data menu")
        }
        .padding(.horizontal)
        .frame(height: 48)
        .background(.bar)
    }

    // MARK: - Edit bar

    private var cursorIsNumeric: Bool {
        guard let c = cursor, let cols = info?.columns, c.column < cols.count else { return false }
        return cols[c.column].numeric
    }

    private var cursorIsFormula: Bool { cursor.map { edits.formulas.contains($0.column) } ?? false }

    private var editBar: some View {
        VStack(spacing: 6) {
            if let c = cursor, columns.indices.contains(c.column) {
                HStack {
                    Text("\(columns[c.column]) · row \(c.row + 1)\(cursorIsFormula ? " · formula" : "")")
                        .font(.footnote).foregroundStyle(Color.secondary).lineLimit(1)
                    Spacer()
                    Button { sheet = .text(c) } label: { Text("Whole text").font(.footnote) }
                    Button { close() } label: { Text("Done").font(.footnote.weight(.semibold)) }
                }
            }
            HStack(spacing: 8) {
                TextField("Value", text: $draft)
                    .textFieldStyle(.roundedBorder)
                    .keyboardType(cursorIsNumeric ? .numbersAndPunctuation : .default)
                    .autocorrectionDisabled()
                    .textInputAutocapitalization(.never)
                    .submitLabel(.next)
                    .focused($typing)
                    .disabled(cursorIsFormula)
                    .onSubmit { Task { await commit(thenMove: true) } }
                Button { Task { await commit(thenMove: false) } } label: {
                    Icon(name: "check", size: 20).frame(width: 44, height: 44)
                }
                .accessibilityLabel("Store value")
            }
        }
        .padding(.horizontal)
        .padding(.vertical, 8)
        .background(.bar)
    }

    private func select(_ c: CellRef) {
        guard rows.indices.contains(c.row), rows[c.row].indices.contains(c.column) else { return }
        if let old = cursor, old != c, rows.indices.contains(old.row), draft != rows[old.row][old.column] {
            Task { await commit(at: old, text: draft) }
        }
        cursor = c
        draft = rows[c.row][c.column]
        typing = !edits.formulas.contains(c.column)
    }

    private func close() {
        if let c = cursor, rows.indices.contains(c.row), draft != rows[c.row][c.column] {
            Task { await commit(at: c, text: draft) }
        }
        cursor = nil
        typing = false
    }

    private func commit(thenMove: Bool) async {
        guard let c = cursor else { return }
        if rows.indices.contains(c.row), draft != rows[c.row][c.column] {
            guard await commit(at: c, text: draft) else { return }
        }
        if thenMove {
            if c.row + 1 < total {
                await ensureLoaded(c.row + 1)
                // Another cell may have been tapped while the rows loaded.
                if cursor == c { select(CellRef(row: c.row + 1, column: c.column)) }
            } else {
                typing = false
            }
        }
    }

    /// Store `text` in cell `c`; false when the engine refused it.
    @discardableResult
    private func commit(at c: CellRef, text: String) async -> Bool {
        storing += 1
        defer { storing -= 1 }
        do {
            let r = try await DataEditing.run("edit_cell", table: table, ["row": c.row, "column": c.column, "text": text])
            if rows.indices.contains(c.row), rows[c.row].indices.contains(c.column) {
                rows[c.row][c.column] = r.text ?? text
            }
            edits = r.state
            if cursor == c { draft = r.text ?? text }
            // Formula columns may have changed with it.
            await changed(reload: hasFormulas || missed)
            missed = false
            return true
        } catch {
            library.failure = error.localizedDescription
            if cursor == c, rows.indices.contains(c.row) { draft = rows[c.row][c.column] }
            return false
        }
    }

    // MARK: - Toolbar

    @ToolbarContentBuilder
    private var toolbar: some ToolbarContent {
        ToolbarItemGroup(placement: .primaryAction) {
            Button { Task { await undo() } } label: { Icon(name: "undo-2", size: 20) }
                .disabled(edits.undo == nil)
                .accessibilityLabel(edits.undo.map { "Undo \($0)" } ?? "Undo")
                .keyboardShortcut("z", modifiers: .command)
            Button { Task { await redo() } } label: { Icon(name: "redo-2", size: 20) }
                .disabled(edits.redo == nil)
                .accessibilityLabel(edits.redo.map { "Redo \($0)" } ?? "Redo")
                .keyboardShortcut("z", modifiers: [.command, .shift])
            Menu {
                Button("Add row") { Task { await insertRows(at: total) } }
                Button("Add rows…") { sheet = .add(.rows, total) }
                Button("Add column") { Task { await insertColumn(at: columns.count) } }
                Button("Add columns…") { sheet = .add(.columns, columns.count) }
                Button("Add formula column") { sheet = .newFormula(columns.count) }
            } label: {
                Icon(name: "plus", size: 22)
            }
            .accessibilityLabel("Add")
            Menu { RowMenuItems(rows: states) } label: { Icon(name: "ellipsis", size: 22) }
                .accessibilityLabel("Row commands")
        }
    }

    // MARK: - Steps

    private var hasFormulas: Bool { !edits.formulas.isEmpty }

    private func insertRows(at index: Int) async {
        await step("insert_rows", ["at": index, "count": 1])
    }

    private func deleteRow(_ index: Int) async {
        if cursor?.row == index { cursor = nil }
        await step("delete_rows", ["rows": [index]])
    }

    private func insertColumn(at index: Int) async {
        await step("insert_column", ["at": index, "kind": "numeric"])
    }

    private func deleteColumn(_ index: Int) async {
        if cursor?.column == index { cursor = nil }
        await step("delete_column", ["column": index])
    }

    @discardableResult
    private func step(_ command: String, _ args: [String: Any]) async -> Bool {
        do {
            let r = try await DataEditing.run(command, table: table, args)
            edits = r.state
            await changed(reload: true)
            return true
        } catch {
            library.failure = error.localizedDescription
            return false
        }
    }

    private func undo() async {
        do {
            let r = try await DataEditing.run("undo", table: table)
            edits = r.state
            await afterUndo(r)
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func redo() async {
        do {
            let r = try await DataEditing.run("redo", table: table)
            edits = r.state
            await afterUndo(r)
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func afterUndo(_ r: EditResult) async {
        cursor = nil
        block = nil
        await library.follow(tables: r.tables ?? [], closed: r.closed ?? [])
        // Undo of this very table leaves nothing to show.
        guard library.owner(of: table) != nil else {
            if let pages { pages.wrappedValue = NavigationPath() } else { library.path = NavigationPath() }
            return
        }
        await changed(reload: true)
    }

    /// Bring the table's details, the Undo state and (with `reload`) the
    /// loaded rows up to date after a change.
    private func changed(reload: Bool) async {
        await library.owner(of: table)?.refresh(table)
        await states.load()
        await readState()
        if reload { await reloadRows() }
        await loadCharts()
    }

    private func readState() async {
        if let r = try? await DataEditing.run("edit_state", table: table) { edits = r.state }
    }

    // MARK: - Cells, clipboard and blocks

    private var pickedIndices: [Int] {
        picked.columns(table).compactMap { columns.firstIndex(of: $0) }.sorted()
    }

    private func cellText(_ c: CellRef) -> String {
        rows.indices.contains(c.row) && rows[c.row].indices.contains(c.column) ? rows[c.row][c.column] : ""
    }

    private func textTitle(_ c: CellRef) -> String {
        "\(columns.indices.contains(c.column) ? columns[c.column] : "") · row \(c.row + 1)"
    }

    /// The cells the Edit menu acts on: the block of cells, else the
    /// selected rows in the selected columns (all columns when none are),
    /// else every row of the selected columns, else the cell being edited.
    private func currentCells() -> (rows: [Int], columns: [Int])? {
        if let b = block { return (Array(b.rows), Array(b.columns)) }
        let cols = pickedIndices
        if !states.selected.isEmpty {
            return (states.selected.sorted(), cols.isEmpty ? Array(columns.indices) : cols)
        }
        if !cols.isEmpty && total > 0 { return (Array(0..<total), cols) }
        if let c = cursor { return ([c.row], [c.column]) }
        return nil
    }

    /// The cells a held cell's menu acts on: the block or selected rows it
    /// lies in, else the cell alone.
    private func cells(at c: CellRef) -> (rows: [Int], columns: [Int]) {
        if let b = block, b.contains(c) { return (Array(b.rows), Array(b.columns)) }
        if block == nil, states.selected.contains(c.row), let all = currentCells() { return all }
        return ([c.row], [c.column])
    }

    /// Where Paste puts the top-left value.
    private var pasteTarget: CellRef? {
        if let b = block { return b.topLeft }
        if let c = cursor { return c }
        if let r = states.selected.min() { return CellRef(row: r, column: pickedIndices.first ?? 0) }
        if let j = pickedIndices.first, total > 0 { return CellRef(row: 0, column: j) }
        return nil
    }

    private var editMenu: some View {
        let target = currentCells()
        return Menu {
            Section {
                Button("Cut") { if let target { Task { await cut(target) } } }.disabled(target == nil)
                Button("Copy") { if let target { Task { await copy(target, names: false) } } }.disabled(target == nil)
                Button("Copy with column names") { if let target { Task { await copy(target, names: true) } } }
                    .disabled(target == nil)
                Button("Paste") { if let c = pasteTarget { Task { await paste(at: c) } } }.disabled(pasteTarget == nil)
                Button("Clear") { if let target { Task { await blockStep("clear_cells", target) } } }
                    .disabled(target == nil)
                Button("Fill down") { if let target { Task { await blockStep("fill_down", target) } } }
                    .disabled((target?.rows.count ?? 0) < 2)
            }
            Section {
                Button("Select all cells") {
                    block = CellBlock(anchor: CellRef(row: 0, column: 0),
                                      end: CellRef(row: total - 1, column: columns.count - 1))
                }
                .disabled(total == 0 || columns.isEmpty)
                Button("Clear cell selection") { block = nil }.disabled(block == nil)
            }
            Section {
                Button("Delete selected rows", role: .destructive) { Task { await deleteSelectedRows() } }
                    .disabled(states.selected.isEmpty)
                Button("Delete selected columns", role: .destructive) { Task { await deleteSelectedColumns() } }
                    .disabled(pickedIndices.isEmpty)
            }
            Toggle("Column charts", isOn: $showCharts)
        } label: {
            Icon(name: "clipboard", size: 22)
        }
        .accessibilityLabel("Edit")
    }

    @ViewBuilder
    private func cellMenu(_ c: CellRef) -> some View {
        let target = cells(at: c)
        let formula = target.columns.allSatisfy { edits.formulas.contains($0) }
        Button("Cut") { Task { await cut(target) } }.disabled(formula)
        Button("Copy") { Task { await copy(target, names: false) } }
        Button("Paste") {
            Task { await paste(at: block?.contains(c) == true ? block?.topLeft ?? c : c) }
        }
        Button("Clear") { Task { await blockStep("clear_cells", target) } }.disabled(formula)
        Button("Fill down") { Task { await blockStep("fill_down", target) } }
            .disabled(target.rows.count < 2 || formula)
        Divider()
        Button("Select cells to here") { extendBlock(to: c) }
        Button("Whole text") { sheet = .text(c) }
    }

    /// Pick the block from the cell being edited (or the block's anchor) to `c`.
    private func extendBlock(to c: CellRef) {
        let anchor = cursor ?? block?.anchor ?? c
        if let old = cursor, rows.indices.contains(old.row), draft != rows[old.row][old.column] {
            Task { await commit(at: old, text: draft) }
        }
        cursor = nil
        typing = false
        block = CellBlock(anchor: anchor, end: c)
    }

    private func copy(_ target: (rows: [Int], columns: [Int]), names: Bool) async {
        do {
            let r: GridReply = try await DataEditing.grid(
                "copy_cells", table: table, ["rows": target.rows, "columns": target.columns, "names": names])
            UIPasteboard.general.string = r.text ?? ""
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func cut(_ target: (rows: [Int], columns: [Int])) async {
        do {
            let r: GridReply = try await DataEditing.grid(
                "cut_cells", table: table, ["rows": target.rows, "columns": target.columns])
            UIPasteboard.general.string = r.text ?? ""
            if let s = r.state { edits = s }
            await changed(reload: true)
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func paste(at c: CellRef) async {
        guard let text = UIPasteboard.general.string, !text.isEmpty else {
            library.failure = "The clipboard holds no text."
            return
        }
        do {
            let r: GridReply = try await DataEditing.grid(
                "paste_cells", table: table, ["row": c.row, "column": c.column, "text": text])
            if let s = r.state { edits = s }
            cursor = nil
            typing = false
            await changed(reload: true)
            if let size = r.size, size.count == 2, size[0] > 0, size[1] > 0 {
                block = CellBlock(anchor: c, end: CellRef(row: c.row + size[0] - 1, column: c.column + size[1] - 1))
            }
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func blockStep(_ command: String, _ target: (rows: [Int], columns: [Int])) async {
        do {
            let r: GridReply = try await DataEditing.grid(
                command, table: table, ["rows": target.rows, "columns": target.columns])
            if let s = r.state { edits = s }
            await changed(reload: true)
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func deleteSelectedRows() async {
        let list = states.selected.sorted()
        guard !list.isEmpty else { return }
        cursor = nil
        block = nil
        await step("delete_rows", ["rows": list])
    }

    private func deleteSelectedColumns() async {
        let list = pickedIndices
        guard !list.isEmpty else { return }
        cursor = nil
        block = nil
        if await step("delete_columns", ["columns": list]) {
            ColumnStore.shared.clear(table)
        }
    }

    // MARK: - Find and replace

    private var findBar: some View {
        GridFindBar(text: $findText, replacement: $replacement, matchCase: $matchCase,
                status: findStatus, canSelect: !matchRows.isEmpty,
                next: { Task { await findNext() } },
                selectRows: { Task { await states.select(matchRows) } },
                replaceOne: { Task { await replaceOne() } },
                replaceAll: { Task { await replaceAll() } },
                close: { finding = false; found = nil })
    }

    private func startFind() {
        if let c = cursor, rows.indices.contains(c.row), draft != rows[c.row][c.column] {
            Task { await commit(at: c, text: draft) }
        }
        cursor = nil
        typing = false
        finding = true
    }

    private func resetFind() {
        found = nil
        matchRows = []
        findStatus = ""
    }

    /// Find in the selected columns, or in all when none are selected.
    private var findArgs: [String: Any] {
        var args: [String: Any] = ["text": findText, "match_case": matchCase]
        if !pickedIndices.isEmpty { args["columns"] = pickedIndices }
        return args
    }

    private func findNext() async {
        guard !findText.isEmpty else { return }
        var args = findArgs
        if let f = found { args["from"] = [f.row, f.column] }
        do {
            let r: FindReply = try await DataEditing.grid("find_cell", table: table, args)
            matchRows = r.rows
            let n = r.rows.count
            findStatus = n == 0 ? "Not found" : "\(n) row\(n == 1 ? "" : "s")"
            if let cell = r.cell, cell.count == 2 {
                await ensureLoaded(cell[0])
                found = CellRef(row: cell[0], column: cell[1])
            } else {
                found = nil
            }
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func replaceOne() async {
        guard let f = found else {
            await findNext()
            return
        }
        var args = findArgs
        args["with"] = replacement
        args["cell"] = [f.row, f.column]
        await replace(args)
        await findNext()
    }

    private func replaceAll() async {
        var args = findArgs
        args["with"] = replacement
        await replace(args)
        found = nil
        let r: FindReply? = try? await DataEditing.grid("find_cell", table: table, findArgs)
        matchRows = r?.rows ?? []
    }

    private func replace(_ args: [String: Any]) async {
        do {
            let r: GridReply = try await DataEditing.grid("replace_cells", table: table, args)
            if let s = r.state { edits = s }
            let done = r.changed ?? 0, left = r.skipped ?? 0
            var status = "Replaced \(done) cell\(done == 1 ? "" : "s")"
            if left > 0 { status += "; \(left) could not take the new text" }
            findStatus = status
            if done > 0 { await changed(reload: true) }
        } catch {
            library.failure = error.localizedDescription
        }
    }

    /// Load rows until row `row` is in the grid.
    private func ensureLoaded(_ row: Int) async {
        var tries = 0
        while rows.count <= row && rows.count < total && tries < 1000 {
            let before = rows.count
            guard await more() else { return }
            tries += 1
            if rows.count == before { try? await Task.sleep(nanoseconds: 20_000_000) }
        }
    }

    // MARK: - Column charts

    private func loadCharts() async {
        guard showCharts else { return }
        if let r: HeadingChartsReply = try? await DataEditing.grid("heading_charts", table: table) {
            charts = r.charts
        }
    }

    /// A tap on bar `bar` of column `column`'s chart selects its rows.
    private func pickBar(column: Int, bar: Int) async {
        do {
            let r: RowListReply = try await DataEditing.grid("heading_rows", table: table, ["column": column, "bar": bar])
            await states.select(r.rows)
        } catch {
            library.failure = error.localizedDescription
        }
    }

    // MARK: - Loading

    /// The next page of rows; false when it could not be read.
    @discardableResult
    private func more() async -> Bool {
        guard !loading, rows.isEmpty || rows.count < total else { return true }
        loading = true
        defer { loading = false }
        do {
            let p: RowsPage = try await Engine.call("rows", ["table": table, "start": rows.count, "count": page])
            columns = p.columns
            total = p.total
            rows += p.rows
            excluded += p.excluded
            return true
        } catch {
            library.failure = error.localizedDescription
            return false
        }
    }

    /// Read the rows already shown again (after an edit that may change any of them).
    private func reloadRows() async {
        let wanted = max(rows.count, page)
        var fresh: [[String]] = []
        var out: [Bool] = []
        var names = columns
        var count = total
        do {
            while fresh.count < wanted {
                let p: RowsPage = try await Engine.call("rows", ["table": table, "start": fresh.count, "count": 500])
                names = p.columns
                count = p.total
                fresh += p.rows
                out += p.excluded
                if p.rows.isEmpty || fresh.count >= p.total { break }
            }
        } catch {
            library.failure = error.localizedDescription
            return
        }
        columns = names
        picked.keep(table, in: names)
        total = count
        rows = Array(fresh.prefix(wanted))
        excluded = Array(out.prefix(wanted))
        if let b = block, b.rows.upperBound >= count || b.columns.upperBound >= names.count {
            block = nil
        }
        if let c = cursor, !(rows.indices.contains(c.row) && columns.indices.contains(c.column)) {
            cursor = nil
        } else if let c = cursor, !typing {
            draft = rows[c.row][c.column]
        }
    }
}

/// The grid above the Data menu's sheet keeps taking taps while the sheet
/// is at half height (iOS 16.4 and later).
private struct GridStaysUsable: ViewModifier {
    func body(content: Content) -> some View {
        if #available(iOS 16.4, *) {
            content.presentationBackgroundInteraction(.enabled(upThrough: .medium))
        } else {
            content
        }
    }
}

/// How the grid shows a long number (a computed prediction and the like): to
/// 8 significant digits, as on the desktop, when its full form has more than
/// 10. Whole numbers are shown in full; editing starts from the full value.
enum GridNumber {
    static func shown(_ text: String) -> String {
        guard let x = Double(text), x.isFinite, x.rounded() != x else { return text }
        let mantissa = text.split(whereSeparator: { $0 == "e" || $0 == "E" }).first.map(String.init) ?? text
        let digits = mantissa.filter(\.isNumber).drop(while: { $0 == "0" })
        guard digits.count > 10 else { return text }
        return String(format: "%.8g", x)
    }
}
