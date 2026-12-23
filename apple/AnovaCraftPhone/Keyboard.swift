// Shortcuts for a hardware keyboard. ⌘1–⌘4 switch tabs here; the screens
// put theirs on their own buttons: ⌘O Open and ⌘, Settings (Projects),
// ⌘S Save project (File menu), ⌘Z and ⇧⌘Z Undo and Redo (data grid and
// dashboards), ⌘↩ Run (analysis forms).

import SwiftUI

private struct TabShortcuts: ViewModifier {
    @Binding var tab: Int

    func body(content: Content) -> some View {
        content.background {
            // Tags as in RootView: Projects 0, Analyze 1, Scripts 3, Manual 2.
            ForEach(Array([(0, "Projects"), (1, "Analyze"), (3, "Scripts"), (2, "Manual")].enumerated()), id: \.offset) { n, entry in
                Button(entry.1) { tab = entry.0 }
                    .keyboardShortcut(KeyEquivalent(Character(String(n + 1))), modifiers: .command)
            }
            .opacity(0)
            .accessibilityHidden(true)
        }
    }
}

extension View {
    /// ⌘1–⌘4 pick the tabs in the order the tab bar shows them.
    func tabShortcuts(_ tab: Binding<Int>) -> some View { modifier(TabShortcuts(tab: tab)) }
}
