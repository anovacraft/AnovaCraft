# A tour of the window

![The main window with the Longley sample open, Data tab showing, one report open in Side by side](../images/window-overview.png)

The window has five parts.

**Menu bar.** File, Edit, Data, Analyze, Design, Visualize, Scripts and
Help, in a row under the title bar. **Analyze** gathers the analysis
menus, each a submenu with its items: Describe, Compare, Model,
Multivariate, Quality, Reliability and Series and Signals. This manual
names a command by its analysis menu (Model ▸ Linear models ▸ Linear
model…), which in the window is under Analyze (Analyze ▸ Model ▸ …); the
Mac's system menu bar, when it holds the menus, keeps each analysis menu
as a menu of its own. Every menu is
there even before any data is open; menus that need data say "Open a dataset
first" until a table is open, and Design works without one, because it
creates a new table. The analysis menus with groups of items (Model,
Multivariate, Design, Quality, Reliability, Series and Signals) show each
group as a submenu: Model lists *Linear models*, *Generalized, nonlinear
and mixed*, *Method comparison and stability*, *Predictive models* and
*Compare and optimize*, and resting the pointer on one opens its items. A
group of a single item (Multivariate ▸ Functional data…, Quality ▸
Acceptance sampling plan…, Reliability ▸ Test plans…, Design ▸ Robust
design (orthogonal arrays)… and Gauge study worksheet…) sits in the menu
itself, below the submenus, and Design's *This table* items stay in the
menu too, under their heading. **Scripts** holds the Script window, Open script…, Run
script over a folder… and action recording (see [Scripting and recording](../reference/scripting.md)).
**Help** answers questions from both manuals (Ask the manual), opens the Quick Guide or this Reference Manual as a PDF, lists every keyboard shortcut,
and shows the version under About AnovaCraft.

Where the menus sit depends on the system:

- **macOS:** in a row under the window's title bar, which shows the
  window's title to the right of the close, minimise and zoom buttons.
  Drag the title bar to move the window, and double-click it to zoom. In
  full screen, where the title bar slides away with the window buttons,
  the menu row moves to the top. The menu bar at the top of
  the screen keeps the AnovaCraft menu (About AnovaCraft, Settings… ⌘,,
  Services, Hide and Quit AnovaCraft ⌘Q) and a Window menu listing the open
  windows. Keyboard shortcuts work as shown in the menus.

  To put the menus in the menu bar at the top of the screen instead, as in
  other Mac applications, turn on **Show the menus in the Mac menu bar** in
  [Settings](settings.md). There a Window menu before Help lists the open
  windows, and items grey out, gain check marks and change their names as
  the window changes, as they do in the drawn menus. A shortcut shown beside
  an item (⌘C, ⌘Z, ⌘W…) acts on the window in front, the same as pressing it
  there: ⌘C in a text field copies the text, and ⌘W in a report's own window
  puts the report back. Number fields that a drawn menu holds (the count in
  Edit ▸ Add rows) are not in the system menu: its item uses the number set
  last. The window then has no separate title bar: its close, minimise and
  zoom buttons sit at the top of the sidebar, and the toolbar beside them
  takes the title bar's place. Drag the toolbar's empty part to move the
  window, and double-click it to zoom.
- **Windows:** in a row under the window's own title bar, which shows the
  AnovaCraft mark and the window's title at the left and Minimize,
  Maximize (Restore when maximized) and Close at the right. Drag the title
  bar's empty part to move the window, double-click it to maximize or
  restore, and drag the window's edges to resize it.
- **Linux:** in a row under the system's title bar.

The iPad has the same row under its title bar. Everything below the menu
row is the same on every system.

**Menus inside the window.** The drawn menus, each
report's ⋯ Options menu, right-click menus and the drop-down lists of
dialogs all open on the same panel: a step lighter than the page (darker in
the dark appearance), with large rounded corners, a fine edge and a soft
shadow. The row under the pointer is filled in the accent blue with white
text. A shortcut sits at the right end of its row in grey, and a row that
opens a submenu ends in ›. On/off items of the menu bar, and choices among
several (pairwise comparisons, a column's data type), show a tick (✓)
before the ones that are on; lists to pick from (the columns a column
picker offers, what Paste plot style copies) tick their entries the same
way. A report's on/off options are switches instead (see
[The options menu](../reports/reports.md#the-options-menu)). **Remove
report** is in red, and under the pointer its row turns red rather than
blue.

A menu or submenu taller than the window fits inside it and scrolls, as
desktop menus do: a menu of the menu bar never covers the bar, and other
menus may move up to use the window's whole height. There is no scroll
bar; where rows are cut off, the edge fades and shows ▾ (more below) or ▴
(more above), and resting the pointer on that edge scrolls the menu
steadily that way. The mouse wheel and trackpad scroll it too.

**Left sidebar.** It sits on a light grey, a step back from the content.
Drag its right edge to make it wider or narrower, down to 100 points; in a
narrow sidebar, names that do not fit end in "…" (hover over one to read it
whole). The width you leave it at is kept for the next time AnovaCraft starts.

- *Open projects* lists every open table, grouped by project when a project
  holds several. The table the window shows is filled in the accent blue.
  Click one to switch to it; right-click it to save, export
  or close it. A • after the name means it has unsaved changes. The chevron
  before a table folds its list of reports and graphs away; click a report
  to go to it.
- *Scripts* (click the heading to open it) lists the scripts in your scripts
  folder and those kept in the active project; click one to open it, or
  right-click to run it.
- *Variables* lists the active table's columns. Each shows its measurement
  level as an icon with a tooltip (a ruler for continuous, a tag for nominal,
  a numbered list for ordinal) and its data type. Formula columns are marked
  ƒ. Click a variable to select its column in the grid and scroll to it;
  right-click it for the same menu as the column's heading; drag it onto a
  graph canvas shelf. When a table has more than eight columns, a **Filter**
  box beside the heading shows only the variables whose names contain what
  you type.
- At the foot of the sidebar, one line counts the active table's rows: the
  total, selected and excluded rows (and hidden rows, or rows outside the
  active subset, when there are any). The row subset sits under it.
- *Notes*, at the very bottom, holds free-text notes about the project. It
  starts folded unless the project has notes; click **Notes** (or its
  chevron) to open or fold it. The box is tall enough for a paragraph or
  two; drag the short bar at its top edge up to make it taller or down to
  make it shorter (AnovaCraft remembers the height). The notes say what the data are,
  decisions, things to check. They are saved in the project file, and the
  first line shows under Recent projects on the start page. The notes are
  always those of the project you are working in, so switching to a table of
  another project switches to its notes. The small window button beside the
  heading moves the notes into a window of their own (which also follows the
  project you work in); **Back to sidebar**, or closing that window, puts
  them back.

**Getting-started tips.** The first time you open a dataset, a few short
tips sit under the workspace tabs. **Got it** hides them for good (File ▸
Settings… can show them again).

**Toolbar.** Above the center area, the toolbar names the table, with its
row and report counts under the name. In its middle, a three-part switch
chooses **Data** (the grid),
**Results** (the reports for this table, with their count) or **Side by
side** (the grid with the reports in a pane beside it, useful for brushing).
⌘1, ⌘2 and ⌘3 (Ctrl+1/2/3 on Windows and Linux) switch between them.
**Open in window** (a small window glyph with its label), at the toolbar's right end, moves the grid (or the results) into a window
of its own, for example onto a second screen; see
[Views in windows of their own](../data/documents.md#views-in-windows-of-their-own).

**Document tabs.** Along the bottom edge, on a strip in the sidebar's grey,
one tab per open document; the shown one is raised. The ×
closes it (you are asked first if it has unsaved changes), + opens another
file, and right-click offers the same actions as the sidebar. A • after a
tab's name, and "(edited)" in the window title, mean the document has
unsaved changes.

**Status bar.** A quiet grey line above the document tabs. Shows the result of the last action (shortened with "…"
when it is longer than the space beside the row counts), ⏺ Recording while
actions are being recorded. For 30 seconds after a report is removed,
**Undo remove** floats in a small note just above the status bar, clear of
its messages and counts. Hover the round **?** beside the row counts for a
reminder of the selection gestures: click or drag in a plot or on the grid's row numbers to select
rows; Shift adds (on row numbers, the run of rows between two clicks),
⌘/Ctrl toggles, ⌥/Alt removes. The right end shows the cell at the grid's
cursor with its column and value, and how many rows are selected, excluded
and hidden.

## The start page

The app starts on the start page, and shows it again whenever nothing is
open (opening a file from Finder or the command line skips it).

- **Start**: **New data table** (an empty table to type or paste into),
  **Open a file or project…**, **Import** from delimited text, a spreadsheet
  workbook, a database or a web address, and **Paste from clipboard** (cells
  copied from a spreadsheet; a first line of names becomes the column names).
  You can also drop files onto the window.
- **Recent projects**, most recent first: each project with when you last
  opened or saved it, its tables and the first line of its notes ("No notes"
  when it has none); a plain data file shows its rows and columns. Click one
  to open it. **Show all recent** lists the rest.
- **What do you want to do?**: six common tasks, each naming the menu item it
  opens (Describe ▸ Distribution, Compare ▸ Two or more groups, Model ▸ Linear models ▸
  Linear model, Quality ▸ Control charts ▸ Control chart, the Design menu's designs, and Time
  Series ▸ Exponential smoothing). Designing an experiment needs no data;
  the others, chosen with no table open, show an **Open data for …** box in
  front of the start page: **Choose a file…**, **Start an empty table** or
  one of the samples listed there, after which the task's dialog opens on
  that table. **Cancel** (or Escape) closes the box and opens nothing.
- **Learn**: **Sample data** lists every sample by topic (see
  [Sample data](sample-data.md)), **Ask the manual** finds the sections of
  both manuals that answer a question typed in your own words (see [Ask the
  manual](ask-the-manual.md)), **Quick guide** and **Reference
  manual** open the plain-language guide or this manual as a PDF, and a tip with **Next** for another.

The page's height changes with the tip and the number of recent projects.
When the app opens, the window grows just enough to show the whole page
without scrolling, up to the height of the screen (less room for the menu bar
and the Dock or taskbar). It is not resized again after that, so a window you
make smaller, or a start page shown again after closing every table, scrolls
instead.

![The window with nothing open, showing the start page with recent projects, the task cards and a tip](../images/welcome-page.png)

Help ▸ Ask the manual… (F1) searches both manuals for the sections that
answer a question in everyday words and shows them in the app (see [Ask the
manual](ask-the-manual.md)). Help ▸ Quick guide and Help ▸ Reference manual open the two manuals, and Help ▸ Validation study opens the paper on how the accuracy of the results was checked ([Validation study](../reference/validation-study.md)). The manuals
are built into the app as PDFs: AnovaCraft writes the one you ask for to the
`manuals` folder beside its settings file (in `~/Library/Application
Support/Statistical Engine` on macOS, `%APPDATA%\Statistical Engine` on
Windows, `~/.config/statistical-engine` on Linux) and opens it in the system's
PDF viewer, so they work offline and always describe the version you are
running. Each PDF has a linked contents page and a bookmark for every
chapter; links into the other manual go to its pages on GitHub. A newer
version of the app replaces the old copies the first time you open them.
Help ▸ About AnovaCraft also links to both, and to the manuals' pages online.
It names AnovaCraft's licence (the Apache License 2.0 or the MIT licence, at
your option; `COPYRIGHT`, `LICENSE-APACHE` and `LICENSE-MIT` in the
repository), and its **Open-source licences** button shows the third-party
notices built into the app: the copyright notices and licence texts of the
bundled fonts (Inter, JetBrains Mono, Liberation Sans and Serif, DejaVu Sans
and egui's default fonts), the Lucide icons, the VADER sentiment lexicon and
every Rust library compiled into the app. The same text is
`THIRD-PARTY-NOTICES.txt` in the repository, in the macOS app bundle's
Resources folder and beside the Windows program; `anovacraft-run --licences`
prints it, and Publish as web app… writes it into the published folder.

Help ▸ Keyboard shortcuts lists every shortcut. The most used are ⌘O open,
⌘N new table, ⌘S save, ⇧⌘S save as, ⌘W close, ⌘Z undo, ⌘F find, and ⌘1/2/3
for the workspace views (Ctrl instead of ⌘ on Windows and Linux).
