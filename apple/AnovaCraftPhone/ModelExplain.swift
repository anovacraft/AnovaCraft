// Model explanations of a predictive model report (boosted trees, forests,
// neural networks, …): partial dependence with ICE curves, Shapley values,
// the row whose prediction is broken down, and saving the Shapley values
// as columns. They sit in the report's ⋯ menus, as on the desktop, and are
// saved with the report.

import SwiftUI

struct ExplainState: Decodable, Equatable {
    var partial_dependence: Bool
    var centred: Bool
    var shapley: Bool
    /// The explained row (from 0); nil: the first explained row.
    var row: Int?
}

private struct ExplainReply: Decodable { let explain: ExplainState? }

@MainActor
final class ExplainModel: ObservableObject {
    /// nil when the report is not a predictive model.
    @Published private(set) var state: ExplainState?

    func load(table: String, report: Int) async {
        let reply: ExplainReply? = try? await Engine.call("explain_options", ["table": table, "report": report])
        state = reply?.explain
    }

    func set(_ changes: [String: Any], table: String, report: Int) async throws {
        var args: [String: Any] = ["table": table, "report": report]
        args.merge(changes) { $1 }
        let reply: ExplainReply = try await Engine.call("set_explain", args)
        state = reply.explain
    }
}

/// The explanation items of a report's ⋯ menu.
struct ExplainItems: View {
    @ObservedObject var model: ExplainModel
    @ObservedObject var rows: TableRows
    let table: String
    let report: Int
    /// The Shapley value columns the report offers ("shapley_…" keys).
    let offers: [ReportColumnOffer]
    /// After a change: compute the report again.
    let changed: () -> Void
    /// After the Shapley values were added to the table.
    let saved: (String) -> Void
    let failed: (String) -> Void

    var body: some View {
        if let s = model.state {
            Menu("Model explanations") {
                Toggle("Partial dependence with ICE curves",
                       isOn: flag(s.partial_dependence, "partial_dependence"))
                if s.partial_dependence {
                    Toggle("Centre the curves at the first value", isOn: flag(s.centred, "centred"))
                }
                Toggle("Shapley values", isOn: flag(s.shapley, "shapley"))
                if s.shapley {
                    Button(rowLabel(s)) {
                        if let first = rows.selected.min() { apply(["row": first]) }
                    }
                    .disabled(rows.selected.isEmpty)
                    if !shapleyKeys.isEmpty {
                        Button("Save Shapley values") { Task { await saveShapley() } }
                    }
                }
            }
        }
    }

    private var shapleyKeys: [String] { offers.map(\.key).filter { $0.hasPrefix("shapley_") } }

    private func rowLabel(_ s: ExplainState) -> String {
        if let r = s.row { return "Explain the selected row (now row \(r + 1))" }
        return "Explain the selected row"
    }

    private func flag(_ on: Bool, _ key: String) -> Binding<Bool> {
        Binding(get: { on }, set: { apply([key: $0]) })
    }

    private func apply(_ changes: [String: Any]) {
        Task {
            do {
                try await model.set(changes, table: table, report: report)
                changed()
            } catch {
                failed(error.localizedDescription)
            }
        }
    }

    private func saveShapley() async {
        do {
            try await Engine.run("save_report_columns", ["table": table, "report": report, "keys": shapleyKeys])
            saved("Shapley values")
        } catch {
            failed(error.localizedDescription)
        }
    }
}
