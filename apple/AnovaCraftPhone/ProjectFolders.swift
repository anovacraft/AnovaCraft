// A project's folders (engine `project_folders` / `folder_edit`): folders
// that group its tables, reports, dashboards and notebooks, made, renamed,
// nested, removed and filled as in the desktop's project tree.

import SwiftUI

struct FolderItemInfo: Decodable, Hashable, Identifiable {
    let key: String
    let kind: String
    let label: String
    let table: String?
    let report: Int?
    let dashboard: String?
    var id: String { key }

    var icon: String {
        switch kind {
        case "table": "table"
        case "dashboard": "layout-dashboard"
        case "notebook": "notebook-pen"
        default: "file-text"
        }
    }
}

struct FolderNode: Decodable, Hashable, Identifiable {
    let name: String
    let path: [Int]
    let items: [FolderItemInfo]
    let folders: [FolderNode]
    var id: [Int] { path }

    /// This folder and every folder inside it, depth first.
    var all: [FolderNode] { [self] + folders.flatMap(\.all) }
}

private struct FolderTree: Decodable {
    let folders: [FolderNode]
    let loose: [FolderItemInfo]
}

/// What a folder sheet is asking for.
private enum FolderAsk: Identifiable {
    case new([Int]), rename(FolderNode)
    var id: String {
        switch self {
        case .new(let p): "new\(p)"
        case .rename(let f): "rename\(f.path)"
        }
    }
}

struct ProjectFoldersScreen: View {
    @EnvironmentObject private var library: Library
    @ObservedObject var doc: OpenDocument
    @State private var tree: FolderTree?
    @State private var ask: FolderAsk?
    @State private var removing: FolderNode?

    var body: some View {
        List {
            if let tree {
                ForEach(tree.folders) { folder in
                    FolderRow(doc: doc, folder: folder, all: allFolders, act: act)
                }
                if !tree.loose.isEmpty {
                    Section(tree.folders.isEmpty ? "" : "In no folder") {
                        ForEach(tree.loose) { item in
                            ItemRow(doc: doc, item: item, all: allFolders, act: act)
                        }
                    }
                }
            } else {
                ProgressView()
            }
        }
        .navigationTitle("Folders")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button { ask = .new([]) } label: { Icon(name: "folder-plus", size: 22) }
                    .accessibilityLabel("New folder")
            }
        }
        .sheet(item: $ask) { a in
            switch a {
            case .new(let parent):
                RenameSheet(name: "", title: "New folder", action: "Add") { name in
                    Task { await edit(["op": "new", "parent": parent, "name": name]) }
                }
            case .rename(let folder):
                RenameSheet(name: folder.name) { name in
                    Task { await edit(["op": "rename", "path": folder.path, "name": name]) }
                }
            }
        }
        .confirmationDialog("Remove \(removing?.name ?? "the folder")?",
                            isPresented: Binding(get: { removing != nil }, set: { if !$0 { removing = nil } }),
                            titleVisibility: .visible) {
            Button("Remove folder", role: .destructive) {
                if let removing { Task { await edit(["op": "remove", "path": removing.path]) } }
            }
        } message: {
            Text("What it holds moves up a level.")
        }
        .task { await load() }
    }

    private var allFolders: [FolderNode] { (tree?.folders ?? []).flatMap(\.all) }

    private func act(_ action: FolderAction) {
        switch action {
        case .newInside(let f): ask = .new(f.path)
        case .rename(let f): ask = .rename(f)
        case .remove(let f): removing = f
        case .moveFolder(let f, let to): Task { await edit(["op": "move_folder", "path": f.path, "to": to]) }
        case .moveItem(let item, let to):
            Task { await edit(["op": "move_item", "item": item.key, "to": to.map { $0 as Any } ?? NSNull()]) }
        }
    }

    private func load() async {
        await doc.attach()
        guard let key = doc.projectKey else { return }
        do {
            tree = try await Engine.call("project_folders", ["project": key])
        } catch {
            library.failure = error.localizedDescription
        }
    }

    private func edit(_ args: [String: Any]) async {
        guard let key = doc.projectKey else { return }
        var args = args
        args["project"] = key
        do {
            tree = try await Engine.call("folder_edit", args)
            await doc.reloadProject()
        } catch {
            library.failure = error.localizedDescription
        }
    }
}

enum FolderAction {
    case newInside(FolderNode), rename(FolderNode), remove(FolderNode)
    case moveFolder(FolderNode, [Int])
    case moveItem(FolderItemInfo, [Int]?)
}

/// The "Move to" choices: every folder, by its name inside its parents.
private func folderLabel(_ f: FolderNode, _ all: [FolderNode]) -> String {
    let parents = (1..<max(1, f.path.count)).compactMap { n in all.first { $0.path == Array(f.path.prefix(n)) }?.name }
    return (parents + [f.name]).joined(separator: " ▸ ")
}

private struct FolderRow: View {
    @ObservedObject var doc: OpenDocument
    let folder: FolderNode
    let all: [FolderNode]
    let act: (FolderAction) -> Void
    @State private var open = true

    var body: some View {
        DisclosureGroup(isExpanded: $open) {
            ForEach(folder.folders) { inner in
                FolderRow(doc: doc, folder: inner, all: all, act: act)
            }
            ForEach(folder.items) { item in
                ItemRow(doc: doc, item: item, all: all, act: act)
            }
        } label: {
            RowLabel(folder.name, icon: "folder")
                .contextMenu {
                    Button("New folder inside…") { act(.newInside(folder)) }
                    Button("Rename…") { act(.rename(folder)) }
                    Menu("Move to") {
                        if folder.path.count > 1 { Button("Top level") { act(.moveFolder(folder, [])) } }
                        ForEach(all.filter { !$0.path.starts(with: folder.path) && $0.path != Array(folder.path.dropLast()) }) { f in
                            Button(folderLabel(f, all)) { act(.moveFolder(folder, f.path)) }
                        }
                    }
                    Button("Remove folder", role: .destructive) { act(.remove(folder)) }
                }
        }
    }
}

private struct ItemRow: View {
    @ObservedObject var doc: OpenDocument
    let item: FolderItemInfo
    let all: [FolderNode]
    let act: (FolderAction) -> Void

    var body: some View {
        Group {
            if let link = link {
                NavigationLink(value: link) { RowLabel(item.label, icon: item.icon) }
            } else if item.kind == "notebook" {
                NavigationLink(value: ScriptRoute.notebook(doc.id, item.label)) { RowLabel(item.label, icon: item.icon) }
            } else {
                RowLabel(item.label, icon: item.icon)
            }
        }
        .contextMenu {
            Menu("Move to") {
                Button("No folder") { act(.moveItem(item, nil)) }
                ForEach(all) { f in
                    Button(folderLabel(f, all)) { act(.moveItem(item, f.path)) }
                }
            }
        }
    }

    private var link: Route? {
        switch item.kind {
        case "table": item.table.map { Route.table(doc.id, $0) }
        case "report": item.table.flatMap { t in item.report.map { Route.report(doc.id, t, $0) } }
        case "dashboard": item.dashboard.map { Route.dashboard(doc.id, $0) }
        default: nil
        }
    }
}

/// The Folders row on a project's page.
struct FoldersLink: View {
    @ObservedObject var doc: OpenDocument

    var body: some View {
        NavigationLink(value: Route.folders(doc.id)) {
            RowLabel("Folders", icon: "folder")
        }
    }
}
