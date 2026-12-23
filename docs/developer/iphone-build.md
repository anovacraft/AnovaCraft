# Building the iPhone app

The phone app's Swift code is in `apple/AnovaCraftPhone`. It never computes
a statistic. It sends JSON commands to the engine through one C function,
`anovacraft_phone_call` (`crates/app-agent/src/phone.rs`, declared in
`apple/AnovaCraftIntents/AnovaCraftAgent.h`), and draws what comes back.
The commands open files and samples, list a table's columns and reports,
page through rows, edit data (`crates/app-agent/src/phone/editing.rs`:
every change is a desktop `Edit` applied through the table's
`EditHistory`, so formulas recompute and reports follow their columns;
steps through the agent tools join the same undo list by snapshot), return
a report's sections as data (tables as cells, the Effect Pareto as ranked
effects, plots as chart panels with their marks in data units and the
places each row is drawn, from `app_model::report_figure::section_panels`),
read and change row states, list and set a report's switches (re-running it
through `update_report`), answer the Response Explorer and the 3-D surface
at given settings (`app_model::explorer_model` fits the model again from
the saved request), set model explanations, run the several-responses
panel and save the interactive views as figures
(`crates/app-agent/src/phone/model_views.rs` and `model_views/several.rs`;
the surface's figure is the phone's own drawing sent as shapes to
`scene_figure`, drawn by `stat_viz::export`), bootstrap a report table, run the Data menu
(`phone/data.rs`: its operations are forms like the analyses', run through
the agent tools `make_table` and `edit_data`, so a table or edit is the
desktop's; derived tables keep their lineage with source fingerprints in
the session), run an
analysis from its form's values through `run_analysis`, export a report,
save reports back, and preview and create designs
(`crates/app-agent/src/phone/design.rs`, drawn by `DesignView.swift` with
the analysis forms' field views). Scripts, notebook cells, recording and
formula columns are `crates/app-agent/src/phone/scripts.rs`,
`recording.rs` and `formulas.rs`: runs go to one background thread that
also keeps each notebook's variables, the phone polls them for printed
lines, and finished runs merge as the desktop merges a Script window run;
recording follows each command with the desktop's recorder
(`app_model::recording`). The File menu, whole-project saving, the
graph builder, dashboards and figure pages are modules of their own under
`crates/app-agent/src/phone/` (`files.rs`, `project.rs`, `graph.rs`,
`dashboards.rs`, `figure.rs`), each listing its commands; the graph
canvas's further tools are `graph/extras.rs` (it finds each panel's plot
area from the clip rectangles of the drawn figure, so a touch on the
picture maps to data units), and the 3-D scatter, the data surface in 3-D
and the contour look are `three_d.rs`; the rest of
the desktop's extras (pictures, report filters and switchers, curve
templates, runs over a folder, project folders, crash reports, form
scripts and switches, dashboard undo, publishing and graph tiles) are in
`phone/extras.rs` and its modules; the phone keeps a
project for each open document (`project_attach`) holding the parts of the
file that are not tables. The books and licence notices come from
`anovacraft_bundled_document` (`crates/app-intents`), which hands out the
PDFs the desktop already carries, so the app holds one copy. The forms are described in Rust
(`crates/app-agent/src/forms`, one file per menu): each field's setting,
label, kind, allowed measurement levels, default, group and the condition
under which it shows. The phone draws any form from that description
(`FormView.swift`). The tests check that every analysis has a form and
that every sample dataset's report, put through its form, gives the same
report.

`apple/AnovaCraftIntents/main.swift` starts the SwiftUI app when the device
is an iPhone and the desktop application otherwise. `ios/AnovaCraft/Info.plist`
gives the iPad its Rust scene delegate under `UIApplicationSceneManifest~ipad`
and leaves the iPhone's scene to SwiftUI; the target's device family is
iPhone and iPad. Icons are Lucide SVGs (ISC licence) in
`ios/AnovaCraft/Assets.xcassets`, named `lucide-*`.

`scripts/check-apple-apps.sh` type-checks the Swift code of the iPhone, iPad
and Mac App Store apps in about a minute, with no Rust build and no signing.
It needs a Mac with Xcode; CI runs it on every pull request.

To run it, open `ios/AnovaCraft.xcodeproj` in Xcode, pick an iPhone
simulator or your own iPhone, and press Run; or from Terminal:

```sh
xcodebuild -project ios/AnovaCraft.xcodeproj -scheme AnovaCraft \
  -destination 'platform=iOS Simulator,name=iPhone 17 Pro' \
  -derivedDataPath build/iphone CODE_SIGNING_ALLOWED=NO build
```

`scripts/archive-ios-app.sh` archives and uploads the app for TestFlight
as before; with the device family now iPhone and iPad, TestFlight offers
the build on iPhones too. Once a version supporting iPhone is released on
the App Store, iPhone support cannot be removed from later versions.

**Screenshots without tapping.** Launched with
`-demoSample "<start of a sample's name>" -demoScreen <screen>`, the app
opens that sample and goes straight to one screen: `projects`, `samples`,
`table`, `report` (or `report:N`), `data`, `form:<analysis>` (such as
`form:compare-groups`), `design:<design>` (such as `design:central-composite`),
`graph` (a new graph) or `graph:N`, `analyze`, `scripts` or `manual`.
`scripts/capture-iphone-shots.sh` takes the iPhone books' pictures this way.
For example:

```sh
xcrun simctl launch booted com.anovacraft.ipad -demoSample "Longley economy" -demoScreen report
xcrun simctl io booted screenshot report.png
```
