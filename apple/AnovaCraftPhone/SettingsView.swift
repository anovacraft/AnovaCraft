// Settings on the iPhone (the desktop's Settings window, for what a phone
// has): appearance, text size, how report tables write their numbers,
// opening data, and exporting reports. Kept in UserDefaults.

import SwiftUI

enum PhoneSettings {
    static let appearanceKey = "phone.appearance"
    static let textSizeKey = "phone.textSize"
    static let markSignificantKey = "phone.markSignificant"
    static let groupThousandsKey = "phone.groupThousands"
    static let alignDecimalsKey = "phone.alignDecimals"
    static let openPlainKey = "phone.openPlainDirectly"
    static let paperKey = "phone.paper"
    static let reportFormatKey = "phone.reportFormat"
    static let showTipsKey = "phone.showTips"

    static func bool(_ key: String, _ fallback: Bool) -> Bool {
        UserDefaults.standard.object(forKey: key) as? Bool ?? fallback
    }

    static var markSignificant: Bool { bool(markSignificantKey, true) }
    static var groupThousands: Bool { bool(groupThousandsKey, false) }
    static var alignDecimals: Bool { bool(alignDecimalsKey, false) }
    static var openPlainDirectly: Bool { bool(openPlainKey, true) }

    static func colorScheme(_ appearance: String) -> ColorScheme? {
        appearance == "light" ? .light : appearance == "dark" ? .dark : nil
    }

    static func typeSize(_ size: String) -> DynamicTypeSize? {
        switch size {
        case "small": return .small
        case "medium": return .medium
        case "large": return .large
        case "xLarge": return .xLarge
        case "xxLarge": return .xxLarge
        default: return nil
        }
    }
}

/// The Settings screen (a sheet from the Projects tab).
struct SettingsScreen: View {
    @Environment(\.dismiss) private var dismiss
    @AppStorage(PhoneSettings.appearanceKey) private var appearance = "system"
    @AppStorage(PhoneSettings.textSizeKey) private var textSize = "system"
    @AppStorage(PhoneSettings.markSignificantKey) private var markSignificant = true
    @AppStorage(PhoneSettings.groupThousandsKey) private var groupThousands = false
    @AppStorage(PhoneSettings.alignDecimalsKey) private var alignDecimals = false
    @AppStorage(PhoneSettings.openPlainKey) private var openPlain = true
    @AppStorage(PhoneSettings.paperKey) private var paper = "letter"
    @AppStorage(PhoneSettings.reportFormatKey) private var format = "pdf"
    @AppStorage(PhoneSettings.showTipsKey) private var showTips = true

    var body: some View {
        NavigationStack {
            Form {
                Section("Appearance") {
                    Picker("Colour scheme", selection: $appearance) {
                        Text("Match the system").tag("system")
                        Text("Light").tag("light")
                        Text("Dark").tag("dark")
                    }
                    Picker("Text size", selection: $textSize) {
                        Text("Match the system").tag("system")
                        Text("Small").tag("small")
                        Text("Medium").tag("medium")
                        Text("Large").tag("large")
                        Text("Larger").tag("xLarge")
                        Text("Largest").tag("xxLarge")
                    }
                    Toggle("Tip of the day", isOn: $showTips)
                }
                Section("Report tables") {
                    Toggle("Mark p-values below 0.05 with stars (*)", isOn: $markSignificant)
                    Toggle("Separate thousands with commas (184,150,146)", isOn: $groupThousands)
                    Toggle("Line up decimal points in each column", isOn: $alignDecimals)
                }
                Section("Opening data") {
                    Toggle("Open files directly when the table starts in the top-left cell", isOn: $openPlain)
                }
                Section("Exporting reports") {
                    Picker("Format", selection: $format) {
                        Text("PDF").tag("pdf")
                        Text("Word").tag("docx")
                        Text("PowerPoint").tag("pptx")
                        Text("Web page").tag("html")
                        Text("Markdown").tag("md")
                        Text("Excel workbook").tag("xlsx")
                    }
                    Picker("Paper", selection: $paper) {
                        Text("US Letter").tag("letter")
                        Text("A4").tag("a4")
                    }
                }
                Section {
                    NavigationLink { AIHelpScreen() } label: { RowLabel("How to use AI with AnovaCraft", icon: "bot") }
                }
            }
            .navigationTitle("Settings")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } } }
        }
    }
}

/// Applies the appearance and text size settings to the whole app.
struct AppearanceSettings: ViewModifier {
    @AppStorage(PhoneSettings.appearanceKey) private var appearance = "system"
    @AppStorage(PhoneSettings.textSizeKey) private var textSize = "system"
    @Environment(\.dynamicTypeSize) private var system

    /// One view for every setting: a branch would start the app's screens
    /// over when the setting changes, losing what is open in them.
    func body(content: Content) -> some View {
        content
            .preferredColorScheme(PhoneSettings.colorScheme(appearance))
            .dynamicTypeSize(PhoneSettings.typeSize(textSize) ?? system)
    }
}

/// How report tables write their numbers (Settings ▸ Report tables), as on
/// the desktop: stars after p-values below 0.05 (in the one adjusted
/// p-value column when a table has one), commas in numbers of five or more
/// digits, and decimal points lined up with figure spaces.
enum ReportNumbers {
    /// The rows as shown, and the key under the table when stars were added.
    static func shown(columns: [String], rows: [[String]], numeric: [Bool]) -> (rows: [[String]], key: String?) {
        let n = columns.count
        let isNumeric = { (j: Int) in j > 0 && j < numeric.count && numeric[j] }
        let marked = PhoneSettings.markSignificant ? significanceColumns(columns) : Array(repeating: false, count: n)
        let adjusted = marked.enumerated().contains { $0.element && isAdjusted(columns[$0.offset]) }
        let group = PhoneSettings.groupThousands
        var out = rows.map { row in
            row.enumerated().map { j, cell in isNumeric(j) && group ? groupThousands(cell) : cell }
        }
        if PhoneSettings.alignDecimals {
            for j in 0..<n where isNumeric(j) {
                let widest = out.compactMap { j < $0.count ? fraction($0[j]) : nil }.max() ?? 0
                for i in out.indices where j < out[i].count {
                    let pad = widest - fraction(out[i][j])
                    if pad > 0 { out[i][j] += String(repeating: "\u{2007}", count: pad) }
                }
            }
        }
        // Stars follow the p-value, padded to three places so the values
        // stay lined up; columns where no value earns one are left alone.
        var starred = false
        for j in 0..<n where marked[j] && rows.contains(where: { j < $0.count && !stars($0[j]).isEmpty }) {
            starred = true
            for i in out.indices where j < out[i].count {
                let s = stars(rows[i][j])
                out[i][j] += String(repeating: "\u{2007}", count: 3 - s.count) + s
            }
        }
        guard starred else { return (out, nil) }
        return (out, adjusted ? "Adjusted p: *** < 0.001, ** < 0.01, * < 0.05" : "*** p < 0.001, ** p < 0.01, * p < 0.05")
    }

    static func isPValue(_ heading: String) -> Bool {
        let h = heading.trimmingCharacters(in: .whitespaces).lowercased()
        return h == "p" || h.hasPrefix("p-value")
    }

    private static let adjustments = ["bonferroni", "šidák", "sidak", "holm", "hochberg", "hommel", "benjamini–hochberg",
                                      "benjamini-hochberg", "benjamini–yekutieli", "benjamini-yekutieli", "storey", "tukey"]

    static func isAdjusted(_ heading: String) -> Bool {
        let h = heading.trimmingCharacters(in: .whitespaces).lowercased()
        if h.contains(where: { "≤<>≥".contains($0) }) { return false }
        return h.hasPrefix("adjusted p") || h.hasPrefix("q-value") || adjustments.contains { m in
            h == m || (h.hasPrefix(m) && [" p", " q-values"].contains(String(h.dropFirst(m.count))))
        }
    }

    static func significanceColumns(_ headings: [String]) -> [Bool] {
        let adjusted = headings.map(isAdjusted)
        switch adjusted.filter({ $0 }).count {
        case 0: return headings.map(isPValue)
        case 1: return adjusted
        default: return Array(repeating: false, count: headings.count)
        }
    }

    private static func below(_ cell: String, _ level: Double) -> Bool {
        let t = cell.trimmingCharacters(in: .whitespaces).replacingOccurrences(of: "−", with: "-")
        if t.hasPrefix("<") {
            guard let p = Double(t.dropFirst().trimmingCharacters(in: .whitespaces)) else { return false }
            return p <= level
        }
        guard let p = Double(t) else { return false }
        return p < level
    }

    static func stars(_ cell: String) -> String {
        below(cell, 0.001) ? "***" : below(cell, 0.01) ? "**" : below(cell, 0.05) ? "*" : ""
    }

    /// Characters from the decimal point to the end (0 without one).
    private static func fraction(_ cell: String) -> Int {
        guard let k = cell.firstIndex(of: ".") else { return 0 }
        return cell[k...].count
    }

    static func groupThousands(_ cell: String) -> String {
        let t = cell.trimmingCharacters(in: .whitespaces)
        guard let start = t.firstIndex(where: \.isASCIIDigit) else { return cell }
        let end = t[start...].firstIndex(where: { !$0.isASCIIDigit }) ?? t.endIndex
        let prefix = t[..<start]
        let rest = t[end...]
        let restDigits = rest.hasPrefix(".") ? rest.dropFirst() : rest[...]
        let plain = prefix.allSatisfy { "+-− <>=±".contains($0) }
            && !rest.contains(where: { "eE,".contains($0) })
            && restDigits.allSatisfy { $0.isASCIIDigit || " %▲▼".contains($0) }
        let int = Array(t[start..<end])
        guard plain, int.count >= 5 else { return cell }
        var grouped = ""
        for (i, c) in int.enumerated() {
            if i > 0 && (int.count - i) % 3 == 0 { grouped.append(",") }
            grouped.append(c)
        }
        return String(prefix) + grouped + String(rest)
    }
}

private extension Character {
    var isASCIIDigit: Bool { isASCII && isNumber }
}

/// A report table written as the Report tables settings say, with the key
/// to its stars below it.
struct FormattedTable: View {
    let columns: [String]
    let rows: [[String]]
    let numeric: [Bool]

    var body: some View {
        let shown = ReportNumbers.shown(columns: columns, rows: rows, numeric: numeric)
        VStack(alignment: .leading, spacing: 6) {
            TableSection(columns: columns, rows: shown.rows, numeric: numeric)
            if let key = shown.key {
                Text(key).font(.caption).foregroundStyle(Color.secondary)
            }
        }
    }
}
