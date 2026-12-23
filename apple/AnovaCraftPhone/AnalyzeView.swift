// New analyses: the Analyze tab (pick an open table) and the list of
// analyses, whose forms the engine describes (FormView.swift). Each runs
// the same analysis as the desktop dialog, with its defaults for anything the
// form leaves out, and adds the report to the table.

import SwiftUI

/// The screens both tabs can push.
struct RouteDestinations: ViewModifier {
    @EnvironmentObject private var library: Library

    func body(content: Content) -> some View {
        content.navigationDestination(for: Route.self) { route in
            switch route {
            case .document(let id):
                if let doc = library.document(id) { DocumentScreen(doc: doc) } else { Gone() }
            case .table(let id, let table):
                if let doc = library.document(id), let info = doc.table(table) {
                    TableScreen(doc: doc, table: info)
                } else { Gone() }
            case .report(let id, let table, let index):
                if let doc = library.document(id) { ReportScreen(doc: doc, table: table, index: index) } else { Gone() }
            case .data(let table):
                DataScreen(table: table)
            case .samples:
                SamplesScreen()
            case .sampleTopic(let topic):
                SampleTopicScreen(topic: topic)
            case .quickForm(let id, let table, let analysis):
                QuickFormLoader(docID: id, table: table, analysis: analysis)
            case .graph(let id, let table, let report):
                if let doc = library.document(id) { GraphBuilderScreen(doc: doc, table: table, report: report) } else { Gone() }
            case .dashboard(let id, let dashboard):
                if let doc = library.document(id) { DashboardScreen(doc: doc, id: dashboard) } else { Gone() }
            case .newDashboard(let id):
                if let doc = library.document(id) { DashboardSetupScreen(doc: doc) } else { Gone() }
            case .notes(let id):
                if let doc = library.document(id) { NotesScreen(doc: doc) } else { Gone() }
            case .folders(let id):
                if let doc = library.document(id) { ProjectFoldersScreen(doc: doc) } else { Gone() }
            case .figurePage:
                FigurePageScreen()
            }
        }
    }
}

extension View {
    func routeDestinations() -> some View { modifier(RouteDestinations()).scriptDestinations() }
}

struct AnalyzeTab: View {
    @EnvironmentObject private var library: Library
    let showProjects: () -> Void
    @State private var path = NavigationPath()
    @State private var picking: (OpenDocument, TableInfo)?

    var body: some View {
        NavigationStack(path: $path) {
            List {
                if library.documents.isEmpty {
                    Section {
                        Button("Open a project or sample", action: showProjects).tint(Color.primary)
                    }
                } else {
                    Section {
                        ForEach(library.allTables, id: \.1.id) { doc, table in
                            Button {
                                picking = (doc, table)
                            } label: {
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(table.name).font(.body.weight(.semibold))
                                    Text(table.name == doc.name ? "\(table.rows) rows" : "\(doc.name) · \(table.rows) rows")
                                        .font(.subheadline).foregroundStyle(Color.secondary)
                                }
                            }
                            .foregroundStyle(Color.primary)
                        }
                    }
                }
            }
            .navigationTitle("Analyze")
            .routeDestinations()
            .sheet(isPresented: Binding(get: { picking != nil }, set: { if !$0 { picking = nil } })) {
                if let pick = picking {
                    QuickPicker(doc: pick.0, table: pick.1) { index in
                        path.append(Route.report(pick.0.id, pick.1.id, index))
                    }
                }
            }
        }
        .environment(\.tabPages, $path)
    }
}

/// The list of quick analyses, then the chosen one's form.
struct QuickPicker: View {
    @ObservedObject var doc: OpenDocument
    let table: TableInfo
    /// Called with the new report's index once it has run.
    var done: (Int) -> Void = { _ in }
    @Environment(\.dismiss) private var dismiss
    @State private var analyses: [AnalysisForm] = []
    @State private var search = ""

    private var menus: [String] { analyses.reduce(into: [String]()) { if !$0.contains($1.menu) { $0.append($1.menu) } } }

    private var found: [AnalysisForm] {
        let q = search.trimmingCharacters(in: .whitespaces)
        return analyses.filter { $0.title.localizedCaseInsensitiveContains(q) || $0.summary.localizedCaseInsensitiveContains(q) }
    }

    /// The Graph canvas opens the graph builder page inside the picker, so
    /// Back returns to its menu; every other analysis opens its form.
    @ViewBuilder
    private func link(_ a: AnalysisForm, showMenu: Bool) -> some View {
        if a.analysis == "graph" {
            NavigationLink(value: GraphCanvasRoute()) { AnalysisLabel(form: a, showMenu: showMenu) }
        } else {
            AnalysisLink(form: a, showMenu: showMenu)
        }
    }

    var body: some View {
        NavigationStack {
            List {
                if search.trimmingCharacters(in: .whitespaces).isEmpty {
                    ForEach(menus, id: \.self) { menu in
                        NavigationLink(value: MenuRoute(name: menu)) {
                            LabeledValue(label: menu, value: "\(analyses.filter { $0.menu == menu }.count)")
                        }
                    }
                } else if found.isEmpty {
                    Text("No matches for “\(search)”").foregroundStyle(Color.secondary)
                } else {
                    ForEach(found) { a in link(a, showMenu: true) }
                }
            }
            .searchable(text: $search, prompt: "Search analyses")
            .navigationTitle("New analysis")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            }
            .navigationDestination(for: MenuRoute.self) { menu in
                MenuList(name: menu.name, analyses: analyses.filter { $0.menu == menu.name }) { link($0, showMenu: false) }
            }
            .navigationDestination(for: GraphCanvasRoute.self) { _ in
                GraphBuilderScreen(doc: doc, table: table.id, report: nil)
            }
            .navigationDestination(for: AnalysisForm.self) { a in
                AnalysisFormView(doc: doc, table: table, form: a) { index in
                    dismiss()
                    done(index)
                }
            }
            .task {
                if analyses.isEmpty, let list: FormList = try? await Engine.call("forms") {
                    analyses = list.analyses
                }
            }
        }
    }
}

struct MenuRoute: Hashable { let name: String }

/// The graph builder page, pushed inside the analysis picker.
struct GraphCanvasRoute: Hashable {}

/// One menu's analyses, under its sections.
struct MenuList<Row: View>: View {
    let name: String
    let analyses: [AnalysisForm]
    /// One analysis's row (the picker's, so the Graph canvas entry opens the
    /// graph page).
    @ViewBuilder let row: (AnalysisForm) -> Row

    var body: some View {
        let sections = analyses.reduce(into: [String]()) { if !$0.contains($1.section) { $0.append($1.section) } }
        List {
            ForEach(sections, id: \.self) { section in
                Section {
                    ForEach(analyses.filter { $0.section == section }) { a in row(a) }
                } header: {
                    if !section.isEmpty { Text(section) }
                }
            }
        }
        .navigationTitle(name)
        .navigationBarTitleDisplayMode(.inline)
    }
}

struct AnalysisLink: View {
    let form: AnalysisForm
    let showMenu: Bool
    var body: some View {
        NavigationLink(value: form) { AnalysisLabel(form: form, showMenu: showMenu) }
    }
}

/// An analysis's title over its summary.
struct AnalysisLabel: View {
    let form: AnalysisForm
    let showMenu: Bool
    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(form.title).foregroundStyle(Color.primary)
            Text(showMenu ? "\(form.menu) · \(form.summary)" : form.summary)
                .font(.subheadline).foregroundStyle(Color.secondary).lineLimit(2)
        }
    }
}

/// Pick several columns, in the order tapped.
struct ColumnChooser: View {
    let title: String
    let columns: [ColumnInfo]
    @Binding var chosen: [String]

    var body: some View {
        List(columns, id: \.name) { c in
            Button {
                if let i = chosen.firstIndex(of: c.name) { chosen.remove(at: i) } else { chosen.append(c.name) }
            } label: {
                HStack {
                    LevelIcon(level: c.level)
                    Text(c.name).foregroundStyle(Color.primary)
                    Spacer()
                    if let i = chosen.firstIndex(of: c.name) {
                        Text("\(i + 1)")
                            .font(.footnote.weight(.bold).monospacedDigit())
                            .foregroundStyle(.white)
                            .frame(width: 24, height: 24)
                            .background(Palette.accent, in: Circle())
                            .accessibilityLabel("Chosen, number \(i + 1)")
                    }
                }
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// A quick analysis form found by name (for a pushed route).
struct QuickFormLoader: View {
    @EnvironmentObject private var library: Library
    @Environment(\.tabPages) private var pages
    let docID: UUID
    let table: String
    let analysis: String
    @State private var found: AnalysisForm?
    @State private var failure: String?

    var body: some View {
        Group {
            if let doc = library.document(docID), let info = doc.table(table), let found {
                AnalysisFormView(doc: doc, table: info, form: found) { index in
                    library.push(Route.report(docID, table, index), on: pages)
                }
            } else if let failure {
                Text(failure).foregroundStyle(Color.secondary)
            } else {
                ProgressView()
            }
        }
        .task {
            do {
                let list: FormList = try await Engine.call("forms")
                found = list.analyses.first { $0.analysis == analysis }
                if found == nil { failure = "There is no analysis called \(analysis)." }
            } catch { failure = error.localizedDescription }
        }
    }
}
