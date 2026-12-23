// The data grid's helper views: a block of picked cells, the find and
// replace bar, the sheet that adds several rows or columns, the sheet that
// shows a cell's whole text, and the small chart above each column's name
// (a tap on a bar selects its rows).

import SwiftUI

/// A rectangle of cells picked in the grid, from its anchor to the other corner.
struct CellBlock: Equatable {
    var anchor: CellRef
    var end: CellRef

    var rows: ClosedRange<Int> { min(anchor.row, end.row)...max(anchor.row, end.row) }
    var columns: ClosedRange<Int> { min(anchor.column, end.column)...max(anchor.column, end.column) }
    var topLeft: CellRef { CellRef(row: rows.lowerBound, column: columns.lowerBound) }
    var count: Int { rows.count * columns.count }

    func contains(_ c: CellRef) -> Bool { rows.contains(c.row) && columns.contains(c.column) }
}

/// The find and replace bar under the grid.
struct GridFindBar: View {
    @Binding var text: String
    @Binding var replacement: String
    @Binding var matchCase: Bool
    /// What the last step found or changed.
    let status: String
    let canSelect: Bool
    let next: () -> Void
    let selectRows: () -> Void
    let replaceOne: () -> Void
    let replaceAll: () -> Void
    let close: () -> Void
    @FocusState private var focused: Bool

    var body: some View {
        VStack(spacing: 6) {
            HStack(spacing: 8) {
                TextField("Find", text: $text)
                    .textFieldStyle(.roundedBorder)
                    .autocorrectionDisabled()
                    .textInputAutocapitalization(.never)
                    .submitLabel(.search)
                    .focused($focused)
                    .onSubmit(next)
                Button { matchCase.toggle() } label: {
                    Text("Aa")
                        .font(.subheadline.weight(matchCase ? .bold : .regular))
                        .foregroundStyle(Color.primary)
                        .frame(width: 36, height: 36)
                        .background(matchCase ? Palette.accent.opacity(0.22) : Color.clear,
                                    in: RoundedRectangle(cornerRadius: 6))
                }
                .accessibilityLabel("Match case")
                .accessibilityAddTraits(matchCase ? .isSelected : [])
                Button(action: next) { Icon(name: "chevron-down", size: 20).frame(width: 36, height: 36) }
                    .disabled(text.isEmpty)
                    .accessibilityLabel("Find next")
                Button("Done", action: close).fontWeight(.semibold)
            }
            HStack(spacing: 8) {
                TextField("Replace with", text: $replacement)
                    .textFieldStyle(.roundedBorder)
                    .autocorrectionDisabled()
                    .textInputAutocapitalization(.never)
                Button("Replace", action: replaceOne).disabled(text.isEmpty)
                Button("All", action: replaceAll)
                    .disabled(text.isEmpty)
                    .accessibilityLabel("Replace all")
            }
            HStack {
                Text(status).font(.footnote).foregroundStyle(Color.secondary).lineLimit(1)
                Spacer()
                Button("Select rows", action: selectRows).font(.footnote).disabled(!canSelect)
            }
        }
        .padding(.horizontal)
        .padding(.vertical, 8)
        .background(.bar)
        .onAppear { focused = true }
    }
}

/// What the add sheet adds.
enum AddedCells: String {
    case rows, columns
}

/// Add several rows or columns at once: how many, and for columns their
/// name (several are numbered from it) and data type.
struct AddCellsSheet: View {
    @Environment(\.dismiss) private var dismiss
    let what: AddedCells
    /// Adds them; false when the engine refused.
    let run: (_ count: Int, _ name: String, _ kind: ColumnKind) async -> Bool
    @State private var count = 1
    @State private var name = ""
    @State private var kind = ColumnKind.numeric
    @State private var busy = false

    private var limit: Int { what == .rows ? 100_000 : 1000 }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Stepper(value: $count, in: 1...limit) {
                        HStack {
                            Text("How many")
                            Spacer()
                            TextField("How many", value: $count, format: .number)
                                .keyboardType(.numberPad)
                                .multilineTextAlignment(.trailing)
                                .frame(width: 80)
                        }
                    }
                }
                if what == .columns {
                    Section {
                        TextField("Name", text: $name).autocorrectionDisabled()
                        Picker("Data type", selection: $kind) {
                            ForEach(ColumnKind.allCases) { Text($0.label).tag($0) }
                        }
                    }
                }
            }
            .navigationTitle(what == .rows ? "Add rows" : "Add columns")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Add") {
                        Task {
                            busy = true
                            defer { busy = false }
                            if await run(Swift.max(1, Swift.min(count, limit)), name, kind) { dismiss() }
                        }
                    }
                    .disabled(busy)
                }
            }
        }
        .presentationDetents([.medium])
    }
}

/// A cell's whole text, for long values such as comments and notes.
struct CellTextSheet: View {
    @Environment(\.dismiss) private var dismiss
    let title: String
    let readOnly: Bool
    let original: String
    /// Stores the edited text; false when the engine refused it.
    let store: (String) async -> Bool
    @State private var text: String

    init(title: String, readOnly: Bool, text: String, store: @escaping (String) async -> Bool) {
        self.title = title
        self.readOnly = readOnly
        self.original = text
        self.store = store
        _text = State(initialValue: text)
    }

    var body: some View {
        NavigationStack {
            TextEditor(text: $text)
                .padding(.horizontal)
                .disabled(readOnly)
                .navigationTitle(title)
                .navigationBarTitleDisplayMode(.inline)
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                    ToolbarItem(placement: .confirmationAction) {
                        Button("Done") {
                            Task {
                                if readOnly || text == original {
                                    dismiss()
                                } else if await store(text) {
                                    dismiss()
                                }
                            }
                        }
                    }
                }
        }
    }
}

/// The small chart above a column's name: a histogram, level counts, or
/// the values in row order. A tap on a bar (or on the line) picks it.
struct HeadingChartView: View {
    let chart: HeadingChartData
    let pick: (Int) -> Void

    var body: some View {
        GeometryReader { g in
            switch chart.kind {
            case "histogram", "levels":
                bars(height: g.size.height)
            case "line":
                line(in: g.size)
                    .contentShape(Rectangle())
                    .onTapGesture { pick(0) }
                    .accessibilityElement()
                    .accessibilityLabel("Values in row order")
                    .accessibilityAddTraits(.isButton)
            default:
                Color.clear
            }
        }
    }

    private func bars(height: CGFloat) -> some View {
        let counts = chart.bars ?? []
        let top = CGFloat(Swift.max(counts.max() ?? 1, 1))
        return HStack(alignment: .bottom, spacing: 1) {
            ForEach(counts.indices, id: \.self) { i in
                Rectangle()
                    .fill(Palette.accent.opacity(0.55))
                    .frame(height: Swift.max(1, height * CGFloat(counts[i]) / top))
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
                    .contentShape(Rectangle())
                    .onTapGesture { pick(i) }
                    .accessibilityElement()
                    .accessibilityLabel(label(i, count: counts[i]))
                    .accessibilityAddTraits(.isButton)
            }
        }
    }

    private func label(_ i: Int, count: Int) -> String {
        let rows = "\(count) row\(count == 1 ? "" : "s")"
        if let labels = chart.labels, i < labels.count { return "\(labels[i]): \(rows)" }
        if let lo = chart.min, let hi = chart.max, let n = chart.bars?.count, n > 0 {
            let step = (hi - lo) / Double(n)
            let from = lo + step * Double(i)
            return "\(from.formatted(.number.precision(.significantDigits(1...4)))) to "
                + "\((from + step).formatted(.number.precision(.significantDigits(1...4)))): \(rows)"
        }
        return rows
    }

    private func line(in size: CGSize) -> some View {
        let values = chart.points ?? []
        let lo = chart.min ?? 0, hi = chart.max ?? 1
        let span = hi > lo ? hi - lo : 1
        return Path { p in
            guard values.count > 1 else { return }
            for (k, v) in values.enumerated() {
                let x = size.width * CGFloat(k) / CGFloat(values.count - 1)
                let y = size.height * (1 - CGFloat((v - lo) / span))
                if k == 0 { p.move(to: CGPoint(x: x, y: y)) } else { p.addLine(to: CGPoint(x: x, y: y)) }
            }
        }
        .stroke(Palette.accent, lineWidth: 1)
    }
}
