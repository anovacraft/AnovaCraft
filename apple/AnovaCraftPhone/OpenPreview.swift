// Opening a data file whose table does not start in the top-left cell (or
// any data file, when Settings ▸ Opening data says so): the first rows of
// each sheet, where the column names and the data start, which sheets to
// open and whether to stack them, as the desktop's Open dialog asks.

import SwiftUI

struct PreviewSheetInfo: Decodable, Hashable {
    let name: String
    let cells: [[String]]
    let plain: Bool
    let header_row: Int
    let data_start: Int
    let first_column: Int
}

struct FilePreview: Decodable {
    /// "direct" (opens without choices), "text" or "workbook".
    let kind: String
    let sheets: [PreviewSheetInfo]

    /// Whether the person should see the choices before opening.
    var needsChoices: Bool {
        kind != "direct" && !sheets.isEmpty && !(PhoneSettings.openPlainDirectly && sheets.allSatisfy(\.plain))
    }
}

struct PreviewRequest: Identifiable {
    let id = UUID()
    let url: URL
    let preview: FilePreview
    let scoped: Bool
}

extension Library {
    /// The choices for `url`, or nil when it opens directly.
    func previewIfNeeded(_ url: URL, scoped: Bool) async -> PreviewRequest? {
        guard !["acraft", "json"].contains(url.pathExtension.lowercased()),
              let preview: FilePreview = try? await Engine.call("open_preview", ["path": url.path]),
              preview.needsChoices else { return nil }
        return PreviewRequest(url: url, preview: preview, scoped: scoped)
    }

    /// Open a previewed file with the person's choices.
    func open(_ request: PreviewRequest, options: [String: Any]) async {
        busy = true
        defer { busy = false }
        do {
            let opened: OpenedTables = try await Engine.call("open_with", ["path": request.url.path, "options": options])
            let doc = OpenDocument(name: request.url.lastPathComponent, url: request.url, isProject: false,
                                   tables: opened.tables, scoped: request.scoped)
            doc.openChoices = try? JSONSerialization.data(withJSONObject: options)
            documents.append(doc)
            await doc.attach()
            remember(request.url)
            var p = NavigationPath()
            p.append(Route.document(doc.id))
            path = p
        } catch {
            if request.scoped { request.url.stopAccessingSecurityScopedResource() }
            failure = error.localizedDescription
        }
    }
}

/// Where a sheet's table sits.
private struct SheetStart {
    var headerRow: Int
    var dataStart: Int
    var firstColumn: Int

    init(_ sheet: PreviewSheetInfo) {
        headerRow = sheet.header_row
        dataStart = max(1, sheet.data_start)
        firstColumn = max(1, sheet.first_column)
    }

    var options: [String: Any] { ["header_row": headerRow, "data_start": dataStart, "first_column": firstColumn] }
}

struct OpenPreviewSheet: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    let request: PreviewRequest
    @State private var sheet = 0
    @State private var chosen: Set<String>
    @State private var stack = false
    /// Each sheet's own start, as detected or as set here.
    @State private var starts: [SheetStart]
    @State private var decimalComma = false
    @State private var opening = false

    init(request: PreviewRequest) {
        self.request = request
        _chosen = State(initialValue: Set(request.preview.sheets.map(\.name)))
        _starts = State(initialValue: request.preview.sheets.map(SheetStart.init))
    }

    private var current: PreviewSheetInfo? {
        request.preview.sheets.indices.contains(sheet) ? request.preview.sheets[sheet] : nil
    }

    private var workbook: Bool { request.preview.kind == "workbook" }

    var body: some View {
        NavigationStack {
            Form {
                if workbook && request.preview.sheets.count > 1 {
                    Section("Sheets") {
                        ForEach(request.preview.sheets.indices, id: \.self) { i in
                            let name = request.preview.sheets[i].name
                            Button {
                                if chosen.contains(name) { chosen.remove(name) } else { chosen.insert(name) }
                                sheet = i
                            } label: {
                                HStack {
                                    Text(name).foregroundStyle(Color.primary)
                                    Spacer()
                                    if chosen.contains(name) { Icon(name: "check", size: 16).foregroundStyle(Palette.accent) }
                                }
                            }
                            .accessibilityAddTraits(chosen.contains(name) ? .isSelected : [])
                        }
                        if chosen.count > 1 {
                            Toggle("Stack them into one table", isOn: $stack)
                        }
                    }
                }
                if let current {
                    let start = starts[sheet]
                    Section {
                        CellPreview(cells: current.cells, headerRow: start.headerRow, dataStart: start.dataStart,
                                    firstColumn: start.firstColumn)
                            .listRowInsets(EdgeInsets())
                    } header: {
                        Text(workbook ? current.name : "First rows")
                    }
                }
                Section("Table") {
                    if current != nil {
                        let start = starts[sheet]
                        Stepper(start.headerRow == 0 ? "No row of column names" : "Column names in row \(start.headerRow)",
                                value: $starts[sheet].headerRow, in: 0...max(1, start.dataStart - 1))
                        Stepper("Data starts in row \(start.dataStart)", value: $starts[sheet].dataStart,
                                in: max(1, start.headerRow + 1)...10_000)
                        Stepper("First column \(start.firstColumn)", value: $starts[sheet].firstColumn, in: 1...500)
                    }
                    Toggle("Comma as decimal mark (3,14)", isOn: $decimalComma)
                }
            }
            .navigationTitle(request.url.lastPathComponent)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") {
                        if request.scoped { request.url.stopAccessingSecurityScopedResource() }
                        dismiss()
                    }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Open") {
                        opening = true
                        let options = self.options
                        dismiss()
                        Task { await library.open(request, options: options) }
                    }
                    .disabled(workbook && chosen.isEmpty)
                }
            }
        }
        .interactiveDismissDisabled(!opening)
    }

    private var options: [String: Any] {
        var o: [String: Any] = workbook ? [:] : starts.first?.options ?? [:]
        o["decimal"] = decimalComma ? "," : "."
        if workbook {
            let picked = zip(request.preview.sheets.map(\.name), starts).filter { chosen.contains($0.0) }
            let names = picked.map { $0.0 }
            o["sheets"] = names
            o["by_sheet"] = Dictionary(picked.map { ($0.0, $0.1.options) }) { first, _ in first }
            if stack && names.count > 1 { o["stack"] = true }
        }
        return o
    }
}

/// The first rows and columns of a sheet, numbered, with the column-name
/// row and the data rows marked.
struct CellPreview: View {
    let cells: [[String]]
    let headerRow: Int
    let dataStart: Int
    let firstColumn: Int

    var body: some View {
        let width = min(cells.map(\.count).max() ?? 0, 12)
        ScrollView(.horizontal) {
            Grid(alignment: .leading, horizontalSpacing: 10, verticalSpacing: 4) {
                ForEach(Array(cells.prefix(15).enumerated()), id: \.offset) { i, row in
                    GridRow {
                        Text("\(i + 1)").font(.caption.monospacedDigit()).foregroundStyle(Color.secondary)
                        ForEach(0..<width, id: \.self) { j in
                            let cell = j < row.count ? row[j] : ""
                            let inside = j + 1 >= firstColumn
                            Text(cell)
                                .font(i + 1 == headerRow ? .caption.weight(.semibold) : .caption)
                                .foregroundStyle(inside && (i + 1 == headerRow || i + 1 >= dataStart) ? HierarchicalShapeStyle.primary : HierarchicalShapeStyle.tertiary)
                                .lineLimit(1)
                                .frame(maxWidth: 110, alignment: .leading)
                        }
                    }
                }
            }
            .padding(12)
        }
        .accessibilityLabel("The file's first rows")
    }
}
