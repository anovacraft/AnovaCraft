// A report's own row filter, column switcher and (for a capability study)
// specification limits, as the desktop's filter strip, switcher bar and
// limits editor: the report uses only the rows the filter keeps (the table
// and the other reports keep every row), and steps through the switcher's
// columns without opening its form again. The engine
// (crates/app-agent/src/phone/extras/scope.rs) keeps them with the report.

import SwiftUI

struct ScopeCondition: Decodable, Hashable, Identifiable {
    let column: String
    let kind: String
    let levels: [String]?
    let min: Double?
    let max: Double?
    let text: String
    var id: String { column }

    /// The condition as the engine takes it back.
    var any: [String: Any] {
        if kind == "levels" { return ["column": column, "levels": levels ?? []] }
        return ["column": column, "min": min ?? 0, "max": max ?? 0]
    }
}

struct ScopeLimits: Decodable, Hashable {
    let lower: Double?
    let upper: Double?
    let target: Double?
}

struct ReportScopeInfo: Decodable {
    let filter: [ScopeCondition]
    let switcher: [String]?
    /// What the switcher changes ("Response", "Column", "Y"), when the report has one.
    let role: String?
    let current: String?
    let candidates: [String]
    let columns: [DashboardColumn]
    let limits: ScopeLimits?
    let rows: Int
    let of: Int
}

/// What the scope's sheets show.
enum ScopeSheet: Identifiable {
    case filter(String?)
    case switcher
    case limits
    var id: String {
        switch self {
        case .filter(let c): "filter-\(c ?? "")"
        case .switcher: "switcher"
        case .limits: "limits"
        }
    }
}

/// A report's scope, read from the engine and changed through it.
@MainActor
final class ReportScopeModel: ObservableObject {
    @Published var info: ReportScopeInfo?
    @Published var sheet: ScopeSheet?
    @Published var failure: String?

    func load(table: String, report: Int) async {
        info = try? await Engine.call("report_scope", ["table": table, "report": report])
    }

    /// Change the scope; `true` when the report must compute again.
    func set(_ args: [String: Any], table: String, report: Int) async -> Bool {
        var all = args
        all["table"] = table
        all["report"] = report
        do {
            info = try await Engine.call("set_report_scope", all)
            return true
        } catch {
            failure = error.localizedDescription
            return false
        }
    }

    func switchTo(_ column: String, table: String, report: Int) async -> Bool {
        do {
            info = try await Engine.call("switch_report_column", ["table": table, "report": report, "column": column])
            return true
        } catch {
            failure = error.localizedDescription
            return false
        }
    }
}

/// The report menu's items for its filter, switcher and limits.
struct ReportScopeMenu: View {
    @ObservedObject var model: ReportScopeModel

    var body: some View {
        if let info = model.info {
            Section {
                Button(info.filter.isEmpty ? "Filter rows…" : "Add a filter condition…") { model.sheet = .filter(nil) }
                if info.role != nil {
                    Button(info.switcher == nil ? "Column switcher…" : "Change column switcher…") { model.sheet = .switcher }
                }
                if info.limits != nil {
                    Button("Specification limits…") { model.sheet = .limits }
                }
            }
        }
    }
}

/// The filter's conditions and the switcher's columns above the report.
struct ReportScopeBar: View {
    @ObservedObject var model: ReportScopeModel
    let table: String
    let report: Int
    /// Bumped when the report changes (so the scope is read again).
    let version: Int
    let changed: () -> Void

    var body: some View {
        // A VStack, not a Group: an empty Group has no view to run `.task`
        // on, so the scope would never load.
        VStack(alignment: .leading, spacing: 0) {
            if let info = model.info, !info.filter.isEmpty || info.switcher != nil {
                VStack(alignment: .leading, spacing: 6) {
                    ScrollView(.horizontal, showsIndicators: false) {
                        HStack(spacing: 8) {
                            if let switcher = info.switcher, let current = info.current {
                                Menu {
                                    Picker(info.role ?? "Column", selection: Binding(get: { current }, set: { c in
                                        Task { if await model.switchTo(c, table: table, report: report) { changed() } }
                                    })) {
                                        ForEach(switcher, id: \.self) { Text($0).tag($0) }
                                    }
                                    Button("Change columns…") { model.sheet = .switcher }
                                    Button("Remove switcher", role: .destructive) { update(["switcher": NSNull()]) }
                                } label: {
                                    Chip(icon: "arrow-left-right", text: "\(info.role ?? "Column"): \(current)")
                                }
                                if switcher.count > 1 {
                                    Button { step(switcher, current, by: -1) } label: { Icon(name: "chevron-left", size: 18) }
                                        .accessibilityLabel("Previous column")
                                    Button { step(switcher, current, by: 1) } label: { Icon(name: "chevron-right", size: 18) }
                                        .accessibilityLabel("Next column")
                                }
                            }
                            ForEach(info.filter) { c in
                                Menu {
                                    Button("Change…") { model.sheet = .filter(c.column) }
                                    Button("Remove condition", role: .destructive) {
                                        update(["filter": info.filter.filter { $0.column != c.column }.map(\.any)])
                                    }
                                } label: {
                                    Chip(icon: "funnel", text: c.text)
                                }
                            }
                        }
                    }
                    if !info.filter.isEmpty {
                        Text("\(info.rows) of \(info.of) rows")
                            .font(.caption).foregroundStyle(Color.secondary)
                            .padding(.horizontal, 4)
                    }
                }
            }
        }
        .task(id: "\(table)-\(report)-\(version)") { await model.load(table: table, report: report) }
        .sheet(item: $model.sheet) { s in
            if let info = model.info {
                switch s {
                case .filter(let column):
                    ScopeFilterSheet(table: table, info: info, column: column) { condition in
                        let rest = info.filter.filter { $0.column != condition["column"] as? String }.map(\.any)
                        update(["filter": rest + [condition]])
                    }
                case .switcher:
                    ScopeSwitcherSheet(info: info) { columns in update(["switcher": columns]) }
                case .limits:
                    ScopeLimitsSheet(limits: info.limits) { update(["limits": $0]) }
                }
            }
        }
        .alert(model.failure ?? "", isPresented: Binding(get: { model.failure != nil }, set: { if !$0 { model.failure = nil } })) {
            Button("OK", role: .cancel) {}
        }
    }

    private func update(_ args: [String: Any]) {
        Task { if await model.set(args, table: table, report: report) { changed() } }
    }

    private func step(_ list: [String], _ current: String, by delta: Int) {
        guard let i = list.firstIndex(of: current) else { return }
        let next = list[(i + delta + list.count) % list.count]
        Task { if await model.switchTo(next, table: table, report: report) { changed() } }
    }
}

/// Add or change one condition: values to keep, or a range.
private struct ScopeFilterSheet: View {
    let table: String
    let info: ReportScopeInfo
    let column: String?
    let done: ([String: Any]) -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var chosen = ""
    @State private var keep: Set<String> = []
    @State private var levels: [String] = []
    @State private var min = ""
    @State private var max = ""

    private var continuous: Bool { info.columns.first { $0.name == chosen }?.continuous ?? false }

    var body: some View {
        NavigationStack {
            Form {
                if column == nil {
                    Picker("Column", selection: $chosen) {
                        Text("Choose").tag("")
                        ForEach(info.columns, id: \.name) { Text($0.name).tag($0.name) }
                    }
                }
                if !chosen.isEmpty {
                    if continuous {
                        Section("Keep rows from") {
                            TextField("Lowest", text: $min).keyboardType(.numbersAndPunctuation)
                            TextField("Highest", text: $max).keyboardType(.numbersAndPunctuation)
                        }
                    } else {
                        Section("Keep") {
                            ForEach(levels, id: \.self) { level in
                                Button {
                                    if keep.contains(level) { keep.remove(level) } else { keep.insert(level) }
                                } label: {
                                    HStack {
                                        Text(level).foregroundStyle(Color.primary)
                                        Spacer()
                                        if keep.contains(level) { Icon(name: "check", size: 16).foregroundStyle(Palette.accent) }
                                    }
                                }
                                .accessibilityAddTraits(keep.contains(level) ? .isSelected : [])
                            }
                        }
                    }
                }
            }
            .navigationTitle(column.map { "Filter \($0)" } ?? "Filter rows")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") {
                        if continuous {
                            done(["column": chosen, "min": TypedNumber.parse(min) ?? 0, "max": TypedNumber.parse(max) ?? 0])
                        } else {
                            done(["column": chosen, "levels": levels.filter(keep.contains) + keep.subtracting(levels).sorted()])
                        }
                        dismiss()
                    }
                    .disabled(chosen.isEmpty || (continuous ? TypedNumber.parse(min) == nil || TypedNumber.parse(max) == nil : keep.isEmpty))
                }
            }
            .onAppear {
                guard let column else { return }
                chosen = column
                if let c = info.filter.first(where: { $0.column == column }) {
                    keep = Set(c.levels ?? [])
                    if let lo = c.min { min = FieldSpec.format(lo) }
                    if let hi = c.max { max = FieldSpec.format(hi) }
                }
            }
            .onChange(of: chosen) { c in
                // Another column has other values to keep.
                if column == nil {
                    keep = Set(info.filter.first { $0.column == c }?.levels ?? [])
                    levels = []
                }
            }
            .task(id: chosen) {
                guard !chosen.isEmpty, !continuous else { return }
                if let list: LevelList = try? await Engine.call("levels", ["table": table, "column": chosen]) {
                    if !Task.isCancelled { levels = list.levels }
                }
            }
        }
    }
}

/// The columns the switcher steps through.
private struct ScopeSwitcherSheet: View {
    let info: ReportScopeInfo
    let done: ([String]) -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var chosen: [String] = []

    var body: some View {
        NavigationStack {
            Form {
                Section(info.role.map { "\($0) can switch to" } ?? "Can switch to") {
                    ForEach(info.candidates.filter { $0 != info.current }, id: \.self) { c in
                        Button {
                            if let i = chosen.firstIndex(of: c) { chosen.remove(at: i) } else { chosen.append(c) }
                        } label: {
                            HStack {
                                Text(c).foregroundStyle(Color.primary)
                                Spacer()
                                if chosen.contains(c) { Icon(name: "check", size: 16).foregroundStyle(Palette.accent) }
                            }
                        }
                        .accessibilityAddTraits(chosen.contains(c) ? .isSelected : [])
                    }
                }
            }
            .navigationTitle("Column switcher")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") {
                        done([info.current ?? ""].filter { !$0.isEmpty } + info.candidates.filter(chosen.contains))
                        dismiss()
                    }
                    .disabled(chosen.isEmpty)
                }
            }
            .onAppear { chosen = (info.switcher ?? []).filter { $0 != info.current } }
        }
    }
}

/// A capability study's lower and upper limits and target.
private struct ScopeLimitsSheet: View {
    let limits: ScopeLimits?
    let done: ([String: Any]) -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var lower = ""
    @State private var upper = ""
    @State private var target = ""

    private func number(_ s: String) -> Any { TypedNumber.parse(s) ?? NSNull() }
    private func valid(_ s: String) -> Bool { s.trimmingCharacters(in: .whitespaces).isEmpty || TypedNumber.parse(s) != nil }

    var body: some View {
        NavigationStack {
            Form {
                TextField("Lower limit", text: $lower).keyboardType(.numbersAndPunctuation)
                TextField("Upper limit", text: $upper).keyboardType(.numbersAndPunctuation)
                TextField("Target", text: $target).keyboardType(.numbersAndPunctuation)
            }
            .navigationTitle("Specification limits")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") {
                        done(["lower": number(lower), "upper": number(upper), "target": number(target)])
                        dismiss()
                    }
                    .disabled(![lower, upper, target].allSatisfy(valid) || (TypedNumber.parse(lower) == nil && TypedNumber.parse(upper) == nil))
                }
            }
            .onAppear {
                lower = limits?.lower.map(FieldSpec.format) ?? ""
                upper = limits?.upper.map(FieldSpec.format) ?? ""
                target = limits?.target.map(FieldSpec.format) ?? ""
            }
        }
    }
}
