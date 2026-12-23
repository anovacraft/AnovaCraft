// A screenshot tour for the iPhone Simulator: launched with
// `-demoSample "<sample name>" -demoScreen <screen>` it opens a sample and goes
// straight to one screen, so App Store and review screenshots can be taken
// with `xcrun simctl io booted screenshot` without tapping. Screens:
// projects, samples, table, report (or report:N), data, form:<analysis>,
// graph (a new graph) or graph:N (graph report N), design:<design>, analyze,
// scripts, manual. Without those arguments it does nothing.
// scripts/capture-iphone-shots.sh takes the iPhone books' pictures this way.

import SwiftUI

enum Demo {
    static var sample: String? { UserDefaults.standard.string(forKey: "demoSample") }
    static var screen: String? { UserDefaults.standard.string(forKey: "demoScreen") }

    @MainActor
    static func run(_ library: Library, tab: Binding<Int>) async {
        guard let screen else { return }
        if screen == "manual" { tab.wrappedValue = 2; return }
        if screen == "scripts" { tab.wrappedValue = 3; return }
        if screen == "samples" {
            library.path.append(Route.samples)
            return
        }
        guard let name = sample else { return }
        guard let list: SampleList = try? await Engine.call("samples"),
              let info = list.samples.first(where: { $0.name == name || $0.name.hasPrefix(name) }) else { return }
        await library.openSample(info)
        guard let doc = library.documents.last, let table = doc.tables.first else { return }
        var path = NavigationPath()
        switch screen {
        case "projects":
            library.path = NavigationPath()
            return
        case "analyze":
            tab.wrappedValue = 1
            library.path = NavigationPath()
            return
        case "table":
            path.append(Route.document(doc.id))
        case "data":
            path.append(Route.document(doc.id))
            path.append(Route.data(table.id))
        default:
            path.append(Route.document(doc.id))
            if screen == "graph" || screen.hasPrefix("graph:") {
                path.append(Route.graph(doc.id, table.id, screen.hasPrefix("graph:") ? Int(screen.dropFirst(6)) : nil))
            } else if screen.hasPrefix("form:") {
                path.append(Route.quickForm(doc.id, table.id, String(screen.dropFirst(5))))
            } else if screen.hasPrefix("report") {
                let index = Int(screen.split(separator: ":").last ?? "") ?? 0
                path.append(Route.report(doc.id, table.id, index))
            }
        }
        library.path = path
    }
}
