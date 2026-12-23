# Building the iPad app

Both ways need a Mac with Xcode (not only the command-line tools) and Rust;
the script adds the Rust targets `aarch64-apple-ios` and
`aarch64-apple-ios-sim` with rustup when they are missing. Builds use the
release profile.

**In the iPad Simulator** (Apple-silicon Macs, no Apple account needed):

```sh
./scripts/build-ios-app.sh                                   # first available iPad
./scripts/build-ios-app.sh --simulator "iPad Air 11-inch (M3)"   # a named one
```

The script builds `app-gui` for the simulator, puts it in
`dist/ios-simulator/AnovaCraft.app` with the Info.plist and the icon
(compiled from `ios/AnovaCraft/Assets.xcassets` with `actool`), signs it
for local use, and installs and opens it in the Simulator (Xcode 27 shows
simulators in its DeviceHub app instead; the script opens whichever exists).
Add simulators in Xcode ▸ Settings ▸ Components.

**On an iPad** (a free Apple ID is enough):

1. In Xcode ▸ Settings ▸ Accounts, sign in with an Apple ID.
2. Open `ios/AnovaCraft.xcodeproj`. Under the AnovaCraft target's
   Signing & Capabilities, choose your team (a free Apple ID shows as
   "Personal Team"). If Xcode says the bundle identifier is taken, change
   `com.anovacraft.ipad` to something of your own.
3. Connect the iPad, unlock it and trust the Mac. Turn on Settings ▸
   Privacy & Security ▸ Developer Mode on the iPad (it restarts).
4. Pick the iPad as the run destination and press Run (⌘R). The first
   build takes several minutes.
5. The first time, the iPad refuses to open the app until you trust its
   developer under Settings ▸ General ▸ VPN & Device Management.

An app signed with a free Apple ID stops opening after 7 days; run it from
Xcode again to renew it. Nothing is published and the developer name is
shown only on your own devices.

**For TestFlight** (a paid Apple Developer Program membership):

1. Register the bundle ID `com.anovacraft.ipad` under Certificates,
   Identifiers & Profiles, and create an app record for it in App Store
   Connect (Apps ▸ ＋ ▸ New App, platform iOS).
2. Sign in to that account in Xcode ▸ Settings ▸ Accounts.
3. Run, with your team ID (Membership details at
   developer.apple.com/account):

   ```sh
   ./scripts/archive-ios-app.sh --team TEAMID --upload
   ```

The script archives the Xcode project for `generic/platform=iOS` with
automatic signing (Xcode creates the Apple Distribution certificate and
App Store profile the first time), sets the version from `Cargo.toml` and
the build number from the clock, and uploads the build with
`xcodebuild -exportArchive`. Without `--upload` it writes
`dist/ios/AnovaCraft.ipa` instead. To authenticate with an App Store
Connect API key rather than the Xcode account, set `ASC_KEY_PATH`,
`ASC_KEY_ID` and `ASC_ISSUER_ID`. The build shows under TestFlight once
App Store Connect has processed it. Release builds carry crash symbols:
the Rust code is built with line tables and Xcode's dSYM of the app
includes it, so it goes into the archive, so TestFlight crash
reports name functions and source lines. On an individual membership the
account holder's legal name is shown as the seller and developer.

### How the Xcode project works

`ios/AnovaCraft.xcodeproj` has one target (as has `macos/AnovaCraft.xcodeproj`,
the Mac App Store version). Its first build phase, "Build AnovaCraft
library", runs `scripts/build-intents-lib.sh --xcode-phase`, which builds
`crates/app-intents` with its `app` feature (the whole application, as the
library `app-gui` is, plus the C functions of the agent tools) as a static
library for the destination (`aarch64-apple-ios`, `aarch64-apple-ios-sim`
or `aarch64-apple-darwin`) in `target/intents/<platform>/`, with
`link-flags.txt` beside it: the system frameworks the Rust code needs, which
the target's `OTHER_LDFLAGS` read. Xcode then compiles the Swift files in
`apple/AnovaCraftIntents`: `main.swift`, which calls `anovacraft_main()`
and so runs the application, and the Shortcuts actions (`Intents.swift`,
`Agent.swift`), whose App Intents metadata Xcode extracts into the app. One
executable carries the analysis engine once; a separate App Intents
extension would carry a second copy (about 40 MB on the iPad, 110 MB on a
Mac).
Xcode compiles the asset catalog `ios/AnovaCraft/Assets.xcassets`, whose
one 1024-pixel opaque image (the desktop icon cropped to its square and
flattened, since iOS rounds the corners itself and App Store icons may not
be transparent) supplies every icon size. The app uses the UIScene life cycle, which apps built with the iOS 27 SDK
must adopt (UIKit otherwise stops them at launch: "UIScene life cycle is
required for apps built with this SDK"). The Info.plist declares one window
scene whose delegate is `AnovaCraftSceneDelegate`, a class `ios_scene`
registers before UIKit starts. winit 0.30 makes its window without a scene,
so the delegate keeps the scene UIKit connects, `StatsApp::new` keeps
winit's window (found from the view in the window handle), and whichever
comes second attaches the window to the scene and shows it. winit still
follows launching, activation and the background through the
`UIApplication` notifications, which scene-based apps also get. Cargo runs with a clean
environment, since Xcode's build settings (`SDKROOT` above all) would make
the build scripts that run on the Mac compile against the iOS SDK. The
project's Info.plist (`ios/AnovaCraft/Info.plist`) is also the one the
simulator build fills in.

## How the app builds for iPadOS

| Crate | For `aarch64-apple-ios` |
|---|---|
| All engine crates, `stat-viz`, `app-model`, `stat-script` | Compile unchanged, with their default features (database drivers and web import included). |
| `eframe` | Without its OpenGL (glow) renderer, which has no iOS support; the app draws with wgpu on every native platform, Metal on Apple devices. |
| `app-gui` | Compiles; `rfd`, `arboard` and `clipboard-rs` are desktop-only dependencies. |

What `app-gui` does differently on this target:

- **Files:** opening goes through the system's document picker
  (`ios_documents`): File ▸ Open, Add to this project ▸ Data file… and the
  import items show it, with On My iPad, iCloud Drive and other storage.
  Files are opened where they are; the app asks for access to each file
  outside its own folder and keeps it until it quits, so Save writes back
  to it. The system's bookmark for each such file is kept in
  `bookmarks.tsv` beside the settings (`app::session`), so later runs open
  it again from Open recent or when restoring the open projects. The picker answers after the menu
  command has returned, so the picked files are opened on the next frame
  (into the project they were to be added to, for Add to this project ▸
  Data file…). Commands that need one file (Open script, New project from
  template and its data file, Open graph pipeline, a SQLite database, the
  batch run's script) show the picker under their title and run again
  when the file is picked (`file_io::answer_waiting`).
  Saving under a new name (`ios_shims`, standing in for `rfd`) writes to the
  app's Documents folder, which the Files app shows as On My iPad ▸
  AnovaCraft (`UIFileSharingEnabled` and `LSSupportsOpeningDocumentsInPlace`
  in the Info.plist), under the suggested name, numbered (`Data 2.csv`)
  rather than replacing a file; the picker's export form then offers to put
  a copy anywhere else (the project or export itself stays in the app's
  folder). AnovaCraft projects and templates are declared document types
  (`CFBundleDocumentTypes`, `UTExportedTypeDeclarations`), and the app
  also offers to open delimited text, JSON and spreadsheets, so the Files
  app's Open in AnovaCraft (or a tap on an `.acraft` file) hands the file
  to the scene (`scene:openURLContexts:`, or the connection options at
  launch), which opens it on the next frame. Choosing a folder (scripts folder, batch data folder) chooses
  the Documents folder. Publish as web app… is hidden, since it runs other
  programs.
- **Touch layout:** the app's own design (colours, Inter and JetBrains
  Mono, Lucide icons), sized for fingers (`theme::apply_touch_style`):
  text slightly larger than on the desktop at the same text-size setting
  (`TOUCH_TEXT_SCALE`, 1.04: 13-point body text becomes 13½ points at
  Standard and 16¼ at Large, near the iPad's own 17), so every
  size that follows the text (sidebar rows, headings, report sections)
  grows with it; buttons, check boxes, fields and menu rows at least 38
  points tall with more room between them; larger check boxes and radio
  buttons, rounder corners, wider scroll bars that are always shown, and
  wider grips on window edges. Small print, hints and group headings are
  12 points (`TOUCH_SMALL_SIZE`). Dialogs open as sheets: in the middle of
  the window, kept inside it, never folded to their title bar, at least
  600 points wide (`TOUCH_SHEET_MIN_WIDTH`, at most nine tenths of the
  window) and `TOUCH_TEXT_SCALE` (1.04) times as wide as a desktop dialog asks for. The sidebar
  starts 300 points wide (`TOUCH_SIDEBAR_WIDTH`). The data grid's bar keeps
  Undo, Redo, + Row and + Column; deleting rows or columns and the Text
  pane, Column charts and Stored values switches are under its "⋯ More"
  menu. A report's Options, Export and × move to a line under its title
  when its pane is narrower than 600 points (`NARROW_HEADER_WIDTH`, an
  iPad in portrait Side by side), and below 1100 points wide
  (`TOUCH_SIDE_BY_SIDE_WIDTH`) a table opens on Results rather than Side
  by side (choosing Side by side afterwards keeps it). The menu bar folds
  Describe, Compare, Model, Multivariate, Quality, Reliability and Series
  and Signals into one Analyze menu, each a submenu with its items
  unchanged, so the bar reads File, Edit, Data, Analyze, Design,
  Visualize, Scripts, Help and fits a window half the screen wide
  (`MenuUi::grouped`; the desktop's menu row does the same, and only the
  Mac's system menu bar keeps every menu). The start page's Learn buttons wrap to a second line where they
  do not fit. A report, data grid, results pane or dashboard opened "in a
  window of its own" does not float: it fills the workspace (right of the
  sidebar, between the menu row and the tabs; `StatsApp::show_full_view`)
  under a header with "‹ Back" and its short title (the report's own, or
  its table and view, without the app's name). Back does what Back to main
  window does on the desktop; with several views opened this way the last
  opened (or brought forward) is shown and Back uncovers the one before.
  Sheets draw their own title bar (`dialog_window::touch_title_bar`) with
  a close button 38 points square; dragging the bar moves the sheet. In a window
  narrower than 700 points a sheet keeps to the window: an analysis
  dialog's options scroll (drop-down lists narrowing to the room beside
  their labels) above its note and its Reset, Cancel and Run buttons,
  which stay in view, and other sheets scroll sideways; the toolbar's New
  window button shows just its glyph.
- **Window size:** the window follows full screen, Split View, Slide Over
  and Stage Manager sizes; the scene asks not to be made smaller than
  500 × 420 points in Stage Manager (`UISceneSizeRestrictions`). Below 700
  points wide the layout is compact (`COMPACT_WIDTH`, also on the desktop,
  whose windows never get that narrow): the sidebar hides until the
  Sidebar button at the left of the menu bar shows it over the workspace,
  and a pick in it or a tap outside hides it again. The menus scroll
  sideways when they do not fit, with the cut-off edge faded and marked
  ▸ (◂), as lists mark theirs with ▾.
- **Safe area:** the app keeps clear of the margins the iPad reports
  (`safeAreaInsets`: the home indicator and, where the status bar or the
  rounded corners need it, the edges) with empty panels around the window.
- **Coming back:** iPadOS ends apps in the background without warning.
  Recovery copies are written a couple of seconds after each change and at
  once when the app leaves the screen (the window losing focus), and the
  iPad version restores them at the next launch without asking; the files
  of the projects open are listed in `open-projects.txt` beside the
  settings and reopened too.
- **Windows:** an iPad app has one window, so egui's embedded viewports are
  turned on: a data grid, results pane, report or dashboard opened in a
  window of its own fills the workspace under a "‹ Back" header (see the
  touch layout above); the notes window still floats inside the main window.
- **Clipboard:** copying and pasting inside the app works (egui's own
  clipboard). Copy plot and reading text other apps copied are not wired to
  the iPad's pasteboard yet and say so.
- **Settings, crash reports and recovery:** the macOS paths inside the
  sandbox (`$HOME` is the app's container): `Library/Application
  Support/Statistical Engine` and `Library/Logs/AnovaCraft`.
- **Keyboard:** egui asks winit for text input when a text field has focus,
  which raises the on-screen keyboard. A hardware keyboard gives the
  shortcuts (⌘ as on the Mac).
- **Manuals:** Help ▸ Quick guide and Reference manual open the bundled PDF
  in the system's document preview (`UIDocumentInteractionController`),
  since iPadOS lets no app start another program.
- **Status bar:** hidden (`UIStatusBarHidden`), so the menu bar sits at the
  top of the screen.

## Checking it

```sh
cargo check --target aarch64-apple-ios -p app-gui
```

needs Xcode's iOS SDK, since the `ring` and SQLite crates compile C code.
Without it (on Linux, say), check the engine crates with
`cargo check --target aarch64-apple-ios -p stat-script --no-default-features`.
The file stand-ins (`ios_shims`), the saved-session and bookmark files
(`app::session`), the safe-area margins and the compact layout
(`gui_tests::compact`) are also compiled and tested in desktop test builds;
the UIKit bridges (`ios_scene`, `ios_documents`) are checked in
the iPad Simulator.

