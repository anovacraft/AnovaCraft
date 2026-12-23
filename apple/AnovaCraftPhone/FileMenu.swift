// The File menu on the iPhone: new tables (empty, from copied cells, from
// the web or a database, from a template) on the Projects tab, and a
// document's Save, Save as, template, Add to this project, Export data,
// Export reports and Close in its ⋯ menu.

import SwiftUI
import UniformTypeIdentifiers

/// Tables the engine opened, with any notes about reading them.
struct OpenedTables: Decodable {
    let tables: [TableInfo]
    let notes: [String]?
    let project: String?
}

extension Library {
    /// Show tables the engine just opened as a new document named `name`
    /// (or add them to `into`, a project already open).
    func present(_ opened: OpenedTables, name: String, into: OpenDocument? = nil) async {
        if let into {
            do {
                try await into.adopt(opened.tables)
                var p = NavigationPath()
                p.append(Route.document(into.id))
                path = p
            } catch {
                failure = error.localizedDescription
            }
            return
        }
        let doc = OpenDocument(name: name, url: nil, isProject: false, tables: opened.tables, scoped: false)
        if let key = opened.project {
            doc.projectKey = key
            await doc.reloadProject()
        }
        documents.append(doc)
        await doc.attach()
        var p = NavigationPath()
        p.append(Route.document(doc.id))
        path = p
    }

    /// Run an engine command that opens tables, then show them.
    func openTables(_ command: String, _ args: [String: Any], name: String, into: OpenDocument? = nil) async {
        busy = true
        defer { busy = false }
        do {
            let opened: OpenedTables = try await Engine.call(command, args)
            await present(opened, name: name, into: into)
        } catch {
            failure = error.localizedDescription
        }
    }

    /// A new empty table (File ▸ New data table).
    func newTable(into: OpenDocument? = nil) async {
        await openTables("new_table", [:], name: "Untitled", into: into)
    }

    /// A table from the text on the clipboard (cells copied in a spreadsheet).
    func tableFromClipboard(into: OpenDocument? = nil) async {
        guard let text = UIPasteboard.general.string, !text.isEmpty else {
            failure = "The clipboard holds no text. Copy cells in a spreadsheet first."
            return
        }
        await openTables("table_from_text", ["text": text], name: "Pasted", into: into)
    }
}

/// What a sheet on the Projects tab or a document is showing.
enum FileSheet: Identifiable {
    case web(OpenDocument?)
    case database(OpenDocument?)
    case template
    case exportData(OpenDocument)
    case exportImage(OpenDocument)
    case exportReports(OpenDocument)
    case rename(OpenDocument)

    var id: String {
        switch self {
        case .web: "web"
        case .database: "database"
        case .template: "template"
        case .exportData: "exportData"
        case .exportImage: "exportImage"
        case .exportReports: "exportReports"
        case .rename: "rename"
        }
    }
}

extension FileSheet {
    @ViewBuilder var view: some View {
        switch self {
        case .web(let into): WebImportSheet(into: into)
        case .database(let into): DatabaseImportSheet(into: into)
        case .template: TemplateSheet()
        case .exportData(let doc): ExportDataSheet(doc: doc)
        case .exportImage(let doc): ExportImageSheet(doc: doc)
        case .exportReports(let doc): ExportReportsSheet(doc: doc)
        case .rename(let doc): RenameProjectSheet(doc: doc)
        }
    }
}

/// The Projects tab's New project menu (`row`: drawn as a list row).
struct NewMenu: View {
    @EnvironmentObject private var library: Library
    @Binding var sheet: FileSheet?
    var row = false

    var body: some View {
        Menu {
            Button("New data table") { Task { await library.newTable() } }
            Button("New table from clipboard") { Task { await library.tableFromClipboard() } }
            Button("New project from template…") { sheet = .template }
            Divider()
            Button("Import from the web…") { sheet = .web(nil) }
            Button("Import from database…") { sheet = .database(nil) }
        } label: {
            if row {
                RowLabel("New project", icon: "plus")
            } else {
                Icon(name: "plus", size: 22)
            }
        }
        .accessibilityLabel(row ? "New project" : "New")
    }
}

/// A document's ⋯ menu: the File menu items that act on it.
struct DocumentMenu: View {
    @EnvironmentObject private var library: Library
    @ObservedObject var doc: OpenDocument
    @Binding var sheet: FileSheet?
    @Binding var pending: PendingExport?
    @State private var addingFile = false
    @State private var confirmClose = false
    @State private var message: String?
    /// A Save as copy held back until the note on what it left out is read.
    @State private var heldCopy: PendingExport?

    var body: some View {
        Menu {
            Button(doc.isProject ? "Save project" : "Save project…") { Task { await save() } }
                .keyboardShortcut("s", modifiers: .command)
            Button("Save project as…") { Task { await saveAs() } }
            Button("Save project as template…") { Task { await saveTemplate() } }
            Button("Rename project…") { sheet = .rename(doc) }
            Divider()
            Menu("Add to this project") {
                Button("Empty table") { Task { await library.newTable(into: doc) } }
                Button("Table from clipboard") { Task { await library.tableFromClipboard(into: doc) } }
                Button("Data file…") { addingFile = true }
                Button("From the web…") { sheet = .web(doc) }
                Button("From a database…") { sheet = .database(doc) }
            }
            Divider()
            Button("Export data…") { sheet = .exportData(doc) }
            Button("Export image…") { sheet = .exportImage(doc) }
            Button("Export reports to one file…") { sheet = .exportReports(doc) }
            Divider()
            Button("Close project", role: .destructive) {
                Task {
                    // What the engine knows now, not when this screen last read it.
                    await doc.reloadProject()
                    if doc.hasUnsaved { confirmClose = true } else { await library.close(doc) }
                }
            }
        } label: {
            Icon(name: "ellipsis", size: 22)
        }
        .accessibilityLabel("File")
        .fileImporter(isPresented: $addingFile, allowedContentTypes: UTType.openable.filter { $0 != .anovaProject }) { result in
            if case let .success(url) = result { Task { await addFile(url) } }
        }
        .confirmationDialog("Close \(doc.name) without saving?", isPresented: $confirmClose, titleVisibility: .visible) {
            Button("Save and close") {
                Task {
                    // Stays open when the save left something out, so its note can be read.
                    if await save(), !doc.hasUnsaved { await library.close(doc) }
                }
            }
            Button("Close without saving", role: .destructive) { Task { await library.close(doc) } }
            Button("Cancel", role: .cancel) {}
        }
        .alert(message ?? "", isPresented: Binding(get: { message != nil }, set: { if !$0 { message = nil } })) {
            Button("OK", role: .cancel) {
                if let held = heldCopy {
                    heldCopy = nil
                    pending = held
                }
            }
        }
    }

    /// What a save left out, for the person to read before going on.
    private func leftOutNote(_ leftOut: [String]) -> String {
        "Not everything could be saved:\n\n" + leftOut.joined(separator: "\n\n")
    }

    /// Save; `true` when everything was written.
    @discardableResult
    private func save() async -> Bool {
        guard doc.isProject else {
            await saveAs()
            return false
        }
        do {
            let leftOut = try await doc.saveProject()
            message = leftOut.isEmpty ? "Saved." : leftOutNote(leftOut)
            return leftOut.isEmpty
        } catch {
            library.failure = error.localizedDescription
            return false
        }
    }

    private func saveAs() async {
        do {
            let base = (doc.name as NSString).deletingPathExtension
            let copy = try await doc.projectFileCopy(named: base)
            if copy.leftOut.isEmpty {
                pending = PendingExport(url: copy.url)
            } else {
                // The file picker opens once the note is read.
                heldCopy = PendingExport(url: copy.url)
                message = leftOutNote(copy.leftOut)
            }
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func saveTemplate() async {
        do {
            pending = PendingExport(url: try await doc.templateCopy())
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func addFile(_ url: URL) async {
        if PictureRequest.isPicture(url) {
            library.picture = PictureRequest(url: url, scoped: url.startAccessingSecurityScopedResource(), into: doc)
            return
        }
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        await library.openTables("open_with", ["path": url.path, "options": [String: Any]()], name: url.lastPathComponent, into: doc)
    }
}

// MARK: - Sheets

/// A table of the document to act on (hidden when it has one).
struct TableChoice: View {
    @ObservedObject var doc: OpenDocument
    @Binding var table: String

    var body: some View {
        if doc.tables.count > 1 {
            Picker("Table", selection: $table) {
                ForEach(doc.tables) { Text($0.name).tag($0.id) }
            }
        }
    }
}

struct WebImportSheet: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    let into: OpenDocument?
    @State private var url = ""
    @State private var format = "auto"
    @State private var jsonPath = ""
    @State private var htmlTable = ""
    @State private var name = ""

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("https://", text: $url)
                        .keyboardType(.URL)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                } header: { Text("Address") }
                Section {
                    Picker("Read as", selection: $format) {
                        Text("Detect").tag("auto")
                        Text("JSON").tag("json")
                        Text("CSV or other delimited text").tag("delimited")
                        Text("Table on a web page").tag("html")
                    }
                    if format == "json" || format == "auto" {
                        TextField("Path to the rows (JSON)", text: $jsonPath)
                            .textInputAutocapitalization(.never)
                    }
                    if format == "html" || format == "auto" {
                        TextField("Which table on the page (number or caption)", text: $htmlTable)
                    }
                    TextField("Table name", text: $name)
                }
            }
            .navigationTitle("Import from the web")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Import") {
                        let args: [String: Any] = ["url": url, "format": format, "json_path": jsonPath,
                                                   "html_table": htmlTable, "name": name]
                        dismiss()
                        Task { await library.openTables("import_web", args, name: name.isEmpty ? "Web data" : name, into: into) }
                    }
                    .disabled(!(url.hasPrefix("http://") || url.hasPrefix("https://")))
                }
            }
        }
    }
}

struct DatabaseKindInfo: Decodable, Hashable {
    let key: String
    let label: String
    let server: Bool
    let port: Int
}

struct DatabaseKinds: Decodable { let kinds: [DatabaseKindInfo] }
struct DatabaseTables: Decodable { let tables: [String] }

struct DatabaseImportSheet: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    let into: OpenDocument?
    @StateObject private var access = FileAccess()
    @State private var kinds: [DatabaseKindInfo] = []
    @State private var kind = "sqlite"
    @State private var file: URL?
    @State private var picking = false
    @State private var host = "localhost"
    @State private var port = ""
    @State private var database = ""
    @State private var user = ""
    @State private var password = ""
    @State private var tls = "prefer"
    @State private var tables: [String] = []
    @State private var table = ""
    @State private var query = ""
    @State private var error: String?

    private var info: DatabaseKindInfo? { kinds.first { $0.key == kind } }

    private var connection: [String: Any] {
        ["kind": kind, "path": file?.path ?? "", "host": host, "port": Int(port) ?? (info?.port ?? 0),
         "database": database, "user": user, "tls": tls]
    }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Picker("Database", selection: $kind) {
                        ForEach(kinds, id: \.key) { Text($0.label).tag($0.key) }
                    }
                    if info?.server == true {
                        TextField("Server", text: $host).textInputAutocapitalization(.never).autocorrectionDisabled()
                        TextField("Port", text: $port, prompt: Text(String(info?.port ?? 0))).keyboardType(.numberPad)
                        TextField("Database name", text: $database).textInputAutocapitalization(.never)
                        TextField("User", text: $user).textInputAutocapitalization(.never).autocorrectionDisabled()
                        SecureField("Password", text: $password)
                        Picker("Encryption", selection: $tls) {
                            Text("When offered").tag("prefer")
                            Text("Required").tag("require")
                            Text("Off").tag("disable")
                        }
                    } else {
                        Button(file?.lastPathComponent ?? "Choose a database file…") { picking = true }.tint(Color.primary)
                    }
                    Button("List tables") { Task { await listTables() } }.tint(Color.primary)
                }
                if !tables.isEmpty {
                    Section("Table") {
                        Picker("Table", selection: $table) {
                            Text("Use the query below").tag("")
                            ForEach(tables, id: \.self) { Text($0).tag($0) }
                        }
                    }
                }
                if table.isEmpty {
                    Section("Query") {
                        TextEditor(text: $query)
                            .font(.body.monospaced())
                            .frame(minHeight: 100)
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                    }
                }
                if let error {
                    Section { Text(error).foregroundStyle(.red) }
                }
            }
            .navigationTitle("Import from database")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Import") { Task { await importNow() } }
                        .disabled(table.isEmpty && query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                }
            }
            .fileImporter(isPresented: $picking, allowedContentTypes: [.data, .database]) { result in
                if case let .success(url) = result {
                    access.open(url)
                    file = url
                }
            }
            .task {
                if let list: DatabaseKinds = try? await Engine.call("database_kinds") {
                    kinds = list.kinds
                    if let first = list.kinds.first, !list.kinds.contains(where: { $0.key == kind }) { kind = first.key }
                }
            }
            .onChange(of: kind) { _ in tables = []; table = "" }
        }
    }

    private func listTables() async {
        do {
            let list: DatabaseTables = try await Engine.call("database_tables", ["connection": connection, "password": password])
            tables = list.tables
            error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func importNow() async {
        var args: [String: Any] = ["connection": connection, "password": password]
        if table.isEmpty { args["query"] = query } else { args["table"] = table }
        let name = table.isEmpty ? "Query" : table
        let held = access
        dismiss()
        await library.openTables("import_database", args, name: name, into: into)
        withExtendedLifetime(held) {}
    }
}

/// The right to read a picked file, held while its sheet (or the import it
/// started) needs it.
@MainActor
final class FileAccess: ObservableObject {
    private var url: URL?

    func open(_ new: URL) {
        let old = url
        url = new.startAccessingSecurityScopedResource() ? new : nil
        old?.stopAccessingSecurityScopedResource()
    }

    deinit { url?.stopAccessingSecurityScopedResource() }
}

/// New project from template: a template file, then one open table per
/// template table, then (when names differ) which column stands in for
/// each one the template needs.
struct TemplateNeed: Decodable, Hashable {
    let name: String
    let kind: String
    let level: String
    let chosen: String?
}

struct TemplateTableInfo: Decodable, Hashable {
    let name: String
    let needs: [TemplateNeed]
    let columns: [String]
}

struct TemplateInfo: Decodable { let tables: [TemplateTableInfo] }

struct TemplateSheet: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    @StateObject private var access = FileAccess()
    @State private var picking = true
    @State private var file: URL?
    @State private var info: TemplateInfo?
    @State private var targets: [String] = []
    @State private var chosen: [[String]] = []
    /// Tables whose data was chosen since the columns were last read.
    @State private var fresh: Set<Int> = []
    @State private var error: String?

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Button(file?.lastPathComponent ?? "Choose a template…") { picking = true }.tint(Color.primary)
                }
                if let info {
                    ForEach(Array(info.tables.enumerated()), id: \.offset) { i, t in
                        Section {
                            Picker("Data", selection: binding(i)) {
                                Text("Choose a table").tag("")
                                ForEach(library.allTables, id: \.1.id) { doc, table in
                                    Text(table.name == doc.name ? table.name : "\(doc.name) · \(table.name)").tag(table.id)
                                }
                            }
                            if i < chosen.count {
                                ForEach(Array(t.needs.enumerated()), id: \.offset) { k, need in
                                    Picker(need.name, selection: columnBinding(i, k)) {
                                        Text("Choose").tag("")
                                        ForEach(t.columns, id: \.self) { Text($0).tag($0) }
                                    }
                                }
                            }
                        } header: {
                            Text(t.name)
                        }
                    }
                }
                if library.allTables.isEmpty {
                    Section { Text("Open the data to build on first.").foregroundStyle(Color.secondary) }
                }
                if let error {
                    Section { Text(error).foregroundStyle(.red) }
                }
            }
            .navigationTitle("New project from template")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Build") { Task { await build() } }
                        .disabled(info == nil || targets.contains("") || chosen.contains { $0.contains("") })
                }
            }
            .fileImporter(isPresented: $picking, allowedContentTypes: [.anovaTemplate, .json, .data]) { result in
                if case let .success(url) = result {
                    access.open(url)
                    file = url
                    targets = []
                    Task { await load() }
                }
            }
        }
    }

    private func binding(_ i: Int) -> Binding<String> {
        Binding(get: { i < targets.count ? targets[i] : "" }, set: { v in
            guard i < targets.count, targets[i] != v else { return }
            targets[i] = v
            fresh.insert(i)
            Task { await load(changed: true) }
        })
    }

    private func columnBinding(_ i: Int, _ k: Int) -> Binding<String> {
        Binding(get: { chosen[i][k] }, set: { chosen[i][k] = $0 })
    }

    /// Read what the template needs; after choosing the data of some tables
    /// (`changed`, those in `fresh`), the others keep their columns.
    private func load(changed: Bool = false) async {
        guard let file else { return }
        let asked = targets
        do {
            let found: TemplateInfo = try await Engine.call("template_info", ["path": file.path, "tables": asked])
            guard asked == targets, file == self.file else { return }
            if targets.count != found.tables.count { targets = Array(repeating: "", count: found.tables.count) }
            info = found
            let suggested = found.tables.map { t in t.needs.map { $0.chosen ?? "" } }
            if changed, chosen.count == suggested.count {
                for i in fresh where i < suggested.count { chosen[i] = suggested[i] }
            } else {
                chosen = suggested
            }
            fresh = []
            error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func build() async {
        guard let file else { return }
        let name = (file.lastPathComponent as NSString).deletingPathExtension
        let held = access
        dismiss()
        await library.openTables("new_from_template", ["path": file.path, "tables": targets, "mappings": chosen], name: name)
        withExtendedLifetime(held) {}
    }
}

struct ExportDataSheet: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var doc: OpenDocument
    @State private var table = ""
    @State private var format = "csv"
    @State private var labels = false
    @State private var pending: PendingExport?

    var body: some View {
        NavigationStack {
            Form {
                TableChoice(doc: doc, table: $table)
                Picker("Format", selection: $format) {
                    Text("Comma-separated (.csv)").tag("csv")
                    Text("Tab-separated (.tsv)").tag("tsv")
                    Text("JSON rows (.json)").tag("json")
                    Text("Excel workbook (.xlsx)").tag("xlsx")
                }
                .pickerStyle(.inline)
                Toggle("Write value labels", isOn: $labels)
            }
            .navigationTitle("Export data")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) { Button("Export") { Task { await export() } } }
            }
            .exporting($pending) { _ in dismiss() }
            .onAppear { if table.isEmpty { table = doc.tables.first?.id ?? "" } }
        }
    }

    private func export() async {
        let name = doc.table(table)?.name ?? "data"
        let out = temporaryFile("\(name).\(format)")
        do {
            let _: WrittenPath = try await Engine.call("export_data", ["table": table, "format": format, "path": out.path, "value_labels": labels])
            pending = PendingExport(url: out)
        } catch {
            library.failure = error.localizedDescription
        }
    }
}

struct WrittenFiles: Decodable { let files: [String] }

struct ImageColumns: Decodable {
    let columns: [String]
    let x: String?
    let y: String?
    let value: String?
}

struct ImageRange: Decodable {
    let black: Double
    let white: Double
    let width: Int
    let height: Int
}

struct ExportImageSheet: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var doc: OpenDocument
    @State private var table = ""
    @State private var columns: [String] = []
    @State private var x = ""
    @State private var y = ""
    @State private var value = ""
    @State private var black = 0.0
    @State private var white = 1.0
    @State private var size: (Int, Int)?
    @State private var format = "png"
    @State private var error: String?
    @State private var pending: PendingExport?

    var body: some View {
        NavigationStack {
            Form {
                TableChoice(doc: doc, table: $table)
                Section {
                    columnPicker("x", $x)
                    columnPicker("y", $y)
                    columnPicker("Value", $value)
                }
                Section {
                    LabeledContent("Black at") { TextField("Black", value: $black, format: .number).multilineTextAlignment(.trailing).keyboardType(.numbersAndPunctuation) }
                    LabeledContent("White at") { TextField("White", value: $white, format: .number).multilineTextAlignment(.trailing).keyboardType(.numbersAndPunctuation) }
                    Button("Data range") { Task { await range(reset: true) } }.tint(Color.primary)
                }
                Picker("Format", selection: $format) {
                    Text("PNG, 8-bit grey").tag("png")
                    Text("TIFF, 16-bit grey").tag("tiff")
                }
                if let size {
                    Text("\(size.0) × \(size.1) pixels").foregroundStyle(Color.secondary)
                }
                if let error {
                    Text(error).foregroundStyle(.red)
                }
            }
            .navigationTitle("Export image")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Export") { Task { await export() } }.disabled(white <= black || Set([x, y, value]).count < 3)
                }
            }
            .exporting($pending) { _ in dismiss() }
            .task(id: table) { await load() }
            .onAppear { if table.isEmpty { table = doc.tables.first?.id ?? "" } }
        }
    }

    private func columnPicker(_ label: String, _ binding: Binding<String>) -> some View {
        Picker(label, selection: binding) {
            ForEach(columns, id: \.self) { Text($0).tag($0) }
        }
        .onChange(of: binding.wrappedValue) { _ in Task { await range(reset: true) } }
    }

    private func load() async {
        guard !table.isEmpty, let c: ImageColumns = try? await Engine.call("image_columns", ["table": table]) else { return }
        columns = c.columns
        x = c.x ?? ""
        y = c.y ?? ""
        value = c.value ?? ""
        await range(reset: true)
    }

    private func range(reset: Bool) async {
        guard Set([x, y, value]).count == 3 else { return }
        do {
            let r: ImageRange = try await Engine.call("image_range", ["table": table, "x": x, "y": y, "value": value])
            if reset { black = r.black; white = r.white }
            size = (r.width, r.height)
            error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func export() async {
        let out = temporaryFile("\(value).\(format == "tiff" ? "tiff" : "png")")
        do {
            let _: WrittenPath = try await Engine.call("export_image", ["table": table, "x": x, "y": y, "value": value,
                                                                     "black": black, "white": white, "format": format, "path": out.path])
            pending = PendingExport(url: out)
        } catch {
            self.error = error.localizedDescription
        }
    }
}

struct ExportReportsSheet: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var doc: OpenDocument
    @AppStorage(PhoneSettings.paperKey) private var paper = "letter"
    @AppStorage(PhoneSettings.reportFormatKey) private var format = "pdf"
    /// The table whose reports to start from (the first when empty).
    @State var table = ""
    @State private var chosen: Set<Int> = []
    @State private var pending: PendingExport?

    private var reports: [ReportInfo] { doc.table(table)?.reports ?? [] }

    var body: some View {
        NavigationStack {
            Form {
                TableChoice(doc: doc, table: $table)
                Picker("Format", selection: $format) {
                    Text("PDF").tag("pdf")
                    Text("Word").tag("docx")
                    Text("PowerPoint").tag("pptx")
                    Text("Web page").tag("html")
                    Text("Markdown").tag("md")
                    Text("Excel workbook").tag("xlsx")
                }
                if format == "pdf" || format == "docx" {
                    Picker("Paper", selection: $paper) {
                        Text("US Letter").tag("letter")
                        Text("A4").tag("a4")
                    }
                }
                Section {
                    ForEach(reports) { r in
                        Button {
                            if chosen.contains(r.index) { chosen.remove(r.index) } else { chosen.insert(r.index) }
                        } label: {
                            HStack {
                                Text(r.title).foregroundStyle(Color.primary)
                                Spacer()
                                if chosen.contains(r.index) { Icon(name: "check", size: 18).foregroundStyle(Palette.accent) }
                            }
                        }
                    }
                } header: {
                    Text("Reports")
                }
            }
            .navigationTitle("Export reports to one file")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Export") { Task { await export() } }.disabled(chosen.isEmpty)
                }
            }
            .exporting($pending) { _ in dismiss() }
            .onAppear {
                if table.isEmpty { table = doc.tables.first?.id ?? "" }
                chosen = Set(reports.map(\.index))
            }
            .onChange(of: table) { _ in chosen = Set(reports.map(\.index)) }
        }
    }

    private func export() async {
        let name = doc.table(table)?.name ?? "reports"
        // Markdown writes its pictures beside it: a folder holds both.
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent("export-\(UUID().uuidString)")
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let out = folder.appendingPathComponent("\(name) reports.\(format)")
        do {
            let _: WrittenFiles = try await Engine.call("export_reports", ["table": table, "path": out.path,
                                                                              "reports": reports.map(\.index).filter(chosen.contains), "paper": paper])
            pending = PendingExport(url: format == "md" ? folder : out)
        } catch {
            library.failure = error.localizedDescription
        }
    }
}

struct RenameProjectSheet: View {
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var doc: OpenDocument
    @State private var name = ""

    var body: some View {
        NavigationStack {
            Form {
                TextField("Project name", text: $name)
            }
            .navigationTitle("Rename project")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Rename") {
                        Task {
                            await doc.attach()
                            if let key = doc.projectKey,
                               let info: ProjectInfo = try? await Engine.call("rename_project", ["project": key, "name": name]) {
                                doc.project = info
                            }
                            dismiss()
                        }
                    }
                }
            }
            .onAppear { name = doc.project?.name ?? doc.name }
        }
    }
}
