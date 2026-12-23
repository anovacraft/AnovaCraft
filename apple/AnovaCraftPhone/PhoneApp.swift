// The iPhone app: a SwiftUI companion to AnovaCraft on the Mac and iPad.
// It opens the same projects and data files, shows their reports with native
// controls, runs the most used analyses from short forms, and saves new
// reports back into the project. main.swift starts it on iPhone; on iPad and
// Mac the whole desktop application runs instead.

import SwiftUI

struct PhoneApp: App {
    @StateObject private var library = Library()

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(library)
                .tint(Palette.accent)
                .modifier(AppearanceSettings())
                .onOpenURL { url in Task { await library.open(url) } }
        }
    }
}

/// The app's own colours (light and dark).
enum Palette {
    /// The page of pictures the engine draws for a dark screen (`DARK_PAGE`).
    static let darkPicture = Color(red: 28 / 255, green: 28 / 255, blue: 30 / 255)
    static let accent = Color(UIColor { traits in
        traits.userInterfaceStyle == .dark
            ? UIColor(red: 0.40, green: 0.78, blue: 0.88, alpha: 1)
            : UIColor(red: 0.04, green: 0.43, blue: 0.54, alpha: 1)
    })
    /// Bars of an Effect Pareto and similar marks.
    static let bar = Color(UIColor { traits in
        traits.userInterfaceStyle == .dark
            ? UIColor(red: 0.35, green: 0.70, blue: 0.80, alpha: 1)
            : UIColor(red: 0.11, green: 0.50, blue: 0.61, alpha: 1)
    })
}

/// An icon from the bundled Lucide set (Assets.xcassets, ISC licence).
struct Icon: View {
    let name: String
    var size: CGFloat = 20

    var body: some View {
        Image("lucide-\(name)")
            .renderingMode(.template)
            .resizable()
            .scaledToFit()
            .frame(width: size, height: size)
            .accessibilityHidden(true)
    }
}

/// A list row's label: the text in the ordinary text colour (a button in a
/// list would otherwise draw it in the accent colour), the icon in accent.
struct RowLabel: View {
    let title: String
    let icon: String
    var size: CGFloat = 20
    var lines: Int?

    init(_ title: String, icon: String, size: CGFloat = 20, lines: Int? = nil) {
        self.title = title
        self.icon = icon
        self.size = size
        self.lines = lines
    }

    var body: some View {
        Label {
            Text(title).foregroundStyle(Color.primary).lineLimit(lines)
        } icon: {
            Icon(name: icon, size: size)
        }
        .accessibilityLabel(title)
    }
}

/// A column's measurement level as an icon with its name for VoiceOver.
struct LevelIcon: View {
    let level: String

    var body: some View {
        Icon(name: level == "continuous" ? "ruler" : level == "ordinal" ? "list-ordered" : "tag", size: 16)
            .foregroundStyle(Color.secondary)
            .accessibilityElement()
            .accessibilityLabel(level)
    }
}

struct RootView: View {
    @EnvironmentObject private var library: Library
    @State private var tab = 0

    var body: some View {
        TabView(selection: $tab) {
            ProjectsTab()
                .tabItem { Label { Text("Projects") } icon: { Image("lucide-folder-open") } }
                .tag(0)
            AnalyzeTab(showProjects: { tab = 0 })
                .tabItem { Label { Text("Analyze") } icon: { Image("lucide-chart-column") } }
                .tag(1)
            ScriptsTabEntry()
                .tag(3)
            ManualTab()
                .tabItem { Label { Text("Manual") } icon: { Image("lucide-book-open") } }
                .tag(2)
        }
        .scriptsSupport(tab: $tab, scriptsTab: 3)
        .tabShortcuts($tab)
        .modifier(AutosaveSupport())
        .task { await Demo.run(library, tab: $tab) }
        .onChange(of: library.failure) { message in
            if let message {
                library.failure = nil
                ErrorAlert.show(message)
            }
        }
    }
}

/// The app's error message, shown over whatever is on screen: an alert of
/// the root view would wait behind an open sheet.
@MainActor
enum ErrorAlert {
    private static weak var current: UIAlertController?
    private static var waiting: String?

    static func show(_ message: String) {
        if let current, current.presentingViewController != nil, !current.isBeingDismissed {
            current.message = joined(current.message, message)
            return
        }
        let under = waiting != nil
        waiting = joined(waiting, message)
        if under { return }
        Task {
            while let message = waiting {
                // A sheet or dialog on its way in or out has to finish first.
                if let top = top(), !(top is UIAlertController), !top.isBeingPresented, !top.isBeingDismissed,
                   top.transitionCoordinator == nil {
                    let alert = UIAlertController(title: "Something went wrong", message: message, preferredStyle: .alert)
                    alert.addAction(UIAlertAction(title: "OK", style: .cancel))
                    current = alert
                    waiting = nil
                    top.present(alert, animated: true)
                    return
                }
                try? await Task.sleep(nanoseconds: 100_000_000)
            }
        }
    }

    private static func joined(_ before: String?, _ message: String) -> String {
        guard let before, !before.isEmpty, before != message else { return message }
        return before + "\n" + message
    }

    /// The view controller in front.
    private static func top() -> UIViewController? {
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        let scene = scenes.first { $0.activationState == .foregroundActive } ?? scenes.first
        var top = scene?.windows.first(where: \.isKeyWindow)?.rootViewController ?? scene?.windows.first?.rootViewController
        while let next = top?.presentedViewController { top = next }
        return top
    }
}
