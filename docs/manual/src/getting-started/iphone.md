# iPhone app

On an iPhone, AnovaCraft is a **companion app** built with Apple's own
controls (SwiftUI) on the same analysis engine as the desktop and iPad
versions. It opens, makes and saves projects, edits data, makes designed
experiments, runs any analysis, builds graphs, dashboards and figure pages,
reads its reports and runs scripts and notebooks. It is the same app as the
iPad version: on an iPad or a Mac the whole desktop application runs
instead.

## What it does

**Projects.** Open an AnovaCraft project (`.acraft`) or a data file (CSV,
TSV, text, JSON, Excel or OpenDocument workbook) from Files or iCloud Drive
with **Open**, or from another app with *Open in AnovaCraft*. Files you
open appear under **Recent** and reopen in place. **New project** and **New design** come first on the Projects
tab, then **Sample data**, which lists the desktop's File ▸ Sample data
samples by topic (one page per topic; a sample has no file of its own, so
**Save** asks where to put it; the search looks through all of
them), each with its ready-made reports. A project or sample slides in as a
new page, opening with every table it holds, and a table lists its
reports. A tip of the day sits at the top of the tab, with **Next tip**;
its ✕, or **Tip of the day** in Settings, turns it off.

**Autosave.** A few seconds after each change, and whenever the app leaves
the screen, every open document is copied to the app's own storage. If the
app is closed from the app switcher or stops unexpectedly, the next launch
opens the same documents again with all their work. Each still belongs to
its own file and is still marked unsaved, so **Save** writes it where it
came from. Closing a document removes its copy. A copy that cannot be read
is moved to the **Recovered** folder of AnovaCraft in the Files app, and a
message names it.

**Reports.** A report is shown as a stack of cards, one per section, which
open and close with a tap (long value tables start closed, as on the
desktop). Tables keep their numbers right-aligned in tabular digits and
wrap long row labels; a table that does not fit the screen first switches
to smaller text, then scrolls sideways, with a fade at the right edge
showing there is more. A table of more than 200 rows shows the first 200,
with **Show more rows** under them. The Effect Pareto is drawn as bars, each with its
−log₁₀ p printed beside it and a rule at p = 0.05. **Share** writes the
report as a PDF and opens the share sheet.

**Plots.** Every plot is drawn on the phone from the same marks, key and
ranges as the desktop's figure: scatter and fit plots, control charts,
histograms and bar charts, box plots, survival curves, Pareto charts, heat
maps and spectrograms, word clouds, images, decision trees and
cause-and-effect diagrams. They work as on the desktop:

- **Axis rulers.** Press briefly on an axis's numbers and drag: near either
  end of the axis the drag moves that limit only (the value under your
  finger follows it), elsewhere it shifts the whole axis. Pinching and
  scrolling never move a plot.
- **Selecting rows.** Tap a point, bar or tree node to select its rows; tap
  empty space to clear the selection. Press briefly inside the plot and drag
  to select the rows in a box, or, with **Selection shape ▸ Lasso** in the
  card's ⋯ menu, inside a freehand outline. The selection is shared by every plot of the
  table, which ring the selected points (bars fill their selected share),
  and by the data grid, which highlights them.
- **Reset view.** Double-tap a plot, or choose Reset view from its card's
  ⋯ menu, to fit it to its data again. **Full screen** in the same menu
  shows the plot alone, where drags start without the brief press.
- **Trees.** A wide tree or diagram scrolls sideways; double-tap a node to
  hide or show its branches (Show all branches brings them all back).
- **Tapped points.** Tapping a point also shows a small card with its row
  number, its values on both axes and the values of the columns chosen with
  **Columns shown for a tapped point…** (the desktop's *Show on hover in
  plots*, saved with the table), and whether the row is excluded. Tap the
  card, empty space or another point to close or replace it.

**Each plot's menu.** A plot card's ⋯ menu also has:

- **Copy plot** puts the plot on the clipboard as PNG and PDF, so another
  app pastes whichever it reads, drawn at its saved size and font.
- **Save plot as…** writes PNG, SVG, PDF or EPS. Choose a size on paper (in
  millimetres or inches, or a journal width: one column 89 mm, one and a
  half 120 mm, two columns 183 mm; Keep proportions links width and
  height), the PNG resolution, a sans-serif or serif font, the text size and
  a transparent background, with a preview; Save opens the Files exporter.
  The plot keeps these choices, as on the desktop.
- **Add to figure page** puts the plot on the figure page.
- **Plot settings…**: the plot's title and each axis's title (empty fields
  keep the defaults, shown greyed), minimum and maximum, tick spacing, grid
  lines, minor ticks, tick marks inside, outside or both, tick labels and
  their number format (decimals, percent or scientific with a number of
  digits), the key, and equal scale on both axes. X–y plots also take
  **reference lines** and **bands**: horizontal or vertical, at a typed
  value or a statistic of the plotted data (mean, median, a quantile, mean
  plus k standard deviations, an individuals chart's centre line or
  limits), with a label, colour, pattern and width; swipe one away to
  delete it. **Reset plot settings** goes back to the defaults. Done keeps
  the settings and draws them; Undo on the data grid takes them back.
- **Copy plot style** and **Paste plot style…**: paste any of axis ranges;
  ticks, grid and spines; font and size; reference lines; and the key onto
  this plot, every plot of its report or every plot of the project.

All of these are kept in the report's plot styles in the project file,
exactly where the desktop keeps them, so a plot styled on the phone looks
the same on a Mac or iPad, and the other way round. Axis breaks and tick
labels typed on the desktop are drawn on the phone too: a broken axis
leaves out its stretches, marks each cut with two slashes and labels its
ticks with the data values, and a tapped point on it reads its own value.
The same items are in the ⋯ menu of a plot shown full screen.

Inside a report the brief press before a drag lets an ordinary swipe
scroll the page.

**Options and rows.** Each card's ⋯ menu (also a long press on its
heading), and the ⋯ button at the top of the report, hold the report's
*Save to the table* items (the columns the report can add to its table, as
on the desktop: predicted values, residuals, a prediction formula column,
scores, cluster numbers and so on; Undo on the data grid takes one away),
its *Show in report* switches (extra tables, plots and tests, and the Response
Explorer) and its *Rows* commands, each group a submenu: Clear selection, Invert selection, Exclude
selected rows, Include all rows, Hide selected rows and Show all rows.
Excluding or including rows computes every open report again. A table's
⋯ menu also has **Bootstrap…**: choose its columns and rows, the number of
replicates, the confidence level and the seed, and Run adds a bootstrap
report (bias, standard error, percentile and BCa intervals), shown at once.

**Names that fit.** Axis titles, category names and the names on the 3-D
views' axes are measured (`LabelFit.swift`): one too wide takes a second
line or smaller type, and a 3-D axis name moves to the nearest free place
on the drawing.
The names are drawn after the data, with a soft edge in the page's colour
(`drawAxisName`), and an upright axis seen end on shows no tick labels
(`UprightLabels`).

**Report menu.** The ⋯ button at the top of a report also holds what the
desktop's report menu does beyond switches:
- Items that open a listed model as its own report: each model of a model
  search, each best-subsets model, stepwise's selected model, each
  response of several responses, a screened response.
- *Add proposed runs to the table*.
- *Save forecasts as data table*, *Save limits as data table* and *Make
  stacked table*, each opening the new table in the project.
- *Add to dashboard*.
- *Duplicate on another table…*, which picks the stand-in column when
  names differ.
- *Copy as script*.
- *Export as* PDF, Word, PowerPoint, HTML, Markdown or Excel.
- *Collapse all sections* and *Expand all sections*.
- *Remove report*. Swiping a report left on the table's page removes it
  too.

Each table card's ⋯ adds *Copy table* (tab-separated) and *Save as data
table*. Every change is one step of Undo. A table imported from a database
or the web has **Refresh from source** at the top of its Data menu.
**Sample data** starts with the sample **Projects** (several tables with
dashboards), which open as project files.

**Settings and Edit analysis.** The same menus open two more pages.
**Settings…** lists a report's settings that are choices, numbers or
lists, as on the desktop's options menus: a one-way linear model's
pairwise comparison method, comparisons with a control (Dunnett) or with
the best (Hsu), and comparisons within slices and slopes by group; a
control chart's type, subgroup size, moving-average span, run chart centre
and run rules for each chart; an attribute chart's type and run rules;
capability's layout, probability plot, Ppk chart order and bootstrap
intervals; a distribution's tolerance interval, outlier tests and runs
test; Pareto pooling into Other; multi-vari replicates; survival band
scale; gauge pooling and interactions; response-surface contour axes;
data-surface method; 3-D scatter drop lines; and, for comparisons, power
and the Series and Signals reports, the analysis's own settings (level,
alternative, hypothesized values, methods, windows, smoothing and so on).
Each change computes the report again at once (typed numbers after a
short pause), and Undo on the data grid takes it back. **Edit analysis…**
opens the report's form filled with its columns and settings. **Update**
changes this report; **Run as new** adds another report with the new
settings and opens it, leaving this one as it was. Either way the report
keeps its display choices (Show in report switches, plot looks, row
filter). A graph is changed on its graph canvas, and a
differential-equation curve fit on a Mac or iPad.

**Response Explorer.** When a model report shows its Response Explorer, the
last card has one panel per factor with the predicted response and its
confidence band, the prediction and its interval above them. Tap a panel or
press and drag along it to move that factor's setting, or use the slider
(continuous factors) or level picker (categorical factors) under it; every
panel and the prediction follow. All panels share one vertical scale. Tap
the number beside a slider to type an exact value (it stays inside the
factor's range). **Reset settings** returns every factor to its starting
setting, and the share button saves every panel as one figure (PNG, SVG,
PDF or EPS).

**Model explanations.** A predictive model report (decision tree, random
forest, boosted trees, neural network, support vector machine, partial
least squares, adaptive splines, penalized regression, Gaussian process)
has a *Model explanations* group in its ⋯ menus, as on the desktop:
**Partial dependence with ICE curves** (and **Centre the curves at the
first value**), **Shapley values**, **Explain the selected row** (the first
selected row's prediction broken down; the menu names the row explained)
and **Save Shapley values** (one column per predictor). The settings are
saved with the report.

**Several responses.** A several-responses report ends with four cards.
*Linked Response Explorer*: each response's prediction (with its
interval), **Find best settings** (then **Set to** #1, #2, … with each
solution's overall desirability), **Reset settings**, the share button
(the whole linked explorer as a figure), and for each factor its panel for
every response and for the overall desirability, moved together by one
slider or level picker; the settings are saved with the report once the
moves pause. *Goals (desirability)*: each response's goal (Maximize,
Minimize, Target or None), its limits, target, importance and shapes, with
the predicted value, its desirability and the overall desirability; a goal
that is not valid is named and not applied. *Constraints on the factors*:
the limits the best-settings and robust-settings searches keep to, typed
one per line in the factors' units, with **Apply**. *Simulation Setup*:
**Simulate variation around the current settings**, each continuous
factor's distribution (Fixed, Normal, Uniform or Triangular) and spread,
each response's noise SD (**Use RMSE**) and specification limits, runs,
seed, **Check a specification region around the settings** (each factor's
low and high, **Center on the current settings**), **Find robust
settings** and **Save simulated runs as a new table**. The report's own
sections (best settings, simulation summary, region and histograms)
compute again after each change.

**3-D surface profiler.** When a report shows its 3-D surface profiler, a
card draws the predicted response over two continuous factors, shaded by
height, with contour lines on the surface and a contour map on the floor;
the other factors stay at the Response Explorer's settings, and the dot
marks the current setting. Touch and hold one finger on it, then drag to
turn it: turning waits for the same hold as box selection on the plots, a
light haptic tap says it has started, and a swipe that starts on the card
scrolls the page (the full-screen view turns at once). Pinch to zoom, double-tap to reset; the card's ⋯ menu also has View from above
and Side view, and the two pickers under it choose the factors when the
model has more than two. Observed rows, when shown, are dots joined to the
surface; tap one to select its row. *Factor settings* under it sets each
factor's value (typed or picked; **Reset settings** returns to the
starting settings) until the Response Explorer moves again; *Display* sets
the grid divisions (8 to 40) and the number of contour levels (0 to 20)
and turns contours on the surface, the contour map on the floor and grid
lines on or off. The share button saves the surface as drawn (in the light
appearance) as a PNG, SVG, PDF or EPS figure.

**3-D scatter and data surfaces.** A 3-D scatter report (Visualize ▸ 3-D
scatter) draws its points in a card that turns under one finger after the
same touch and hold (with the same haptic tap), pinches to
zoom and double-taps back to its saved view; the angle it is left at is saved
with the report. Points take the report's colour, size and marker columns
(with their key under the card), drop lines when switched on, excluded rows
hollow and selected rows ringed; tap a point to select its row. A Contour and
surface plot report shows its 3-D Surface the same way, with the card's ⋯
menu choosing what it shows (contour plot, surface, filled or mesh surface,
contour lines on the surface, floor map, points).

**Contour look.** On a report with a contour plot, the section's ⋯ menu (and
the 3-D card's) has *Contour look…*: filled bands or lines, line labels,
the colour ramp and its direction, opacity, a centre value for diverging
ramps, the number of levels and a fixed range, as on the desktop. *Default*
returns to the report's own look.

**Data.** A table's rows in a grid that scrolls both ways, with each
column's measurement level as an icon (ruler for continuous, tag for
nominal, numbered list for ordinal) and excluded rows marked ⊘ and dimmed.

**Selecting rows and columns.** Tap a row number to select that row (tap
it again to clear it), or a column heading to select that column. **Select**
in the bar under the grid starts selecting several: each tap on a row
number, a column heading or a cell adds its row or column to the selection
or takes it away, until **Done**. Selected rows are highlighted and ringed
in every plot; selected columns are shaded. The bar counts what is
selected; tap the count to select all rows or columns or to clear either.
Forms opened next, for an analysis or a Data menu operation, start with
the selected columns in their main roles, in the order they were selected
(a model's response takes the first continuous one, its predictors the
rest; Sort sorts by them), and Subset and sample starts with the selected
rows. The bar's **+** starts a new analysis.

The grid is editable. Tap a cell to open it in the edit bar above the
keyboard (a number pad with punctuation for numeric columns); **Return**
stores the value and moves down a row, the check button stores it and
stays, and tapping another cell stores it and moves there. Values are
checked as on the desktop: a numeric column refuses text, and in a column
with value labels typing a label stores the value it names. A formula
column's cells cannot be typed into.

Press and hold a column's name for *Add column to selection*, *Edit
column*, *Insert column before*, *Insert column after*, *Insert columns…*,
*Insert formula column before* or *after*, *Delete column* and, when
several columns are selected, *Delete selected columns*; press and hold a
row number for *Add to selection*, the row commands, *Insert row above*,
*Insert row below*, *Insert rows…*, *Delete row* and, when several rows are
selected, *Delete selected rows*. **+** in the toolbar adds a row, several
rows, a column, several columns or a formula column at the end. *Insert
rows…* and *Add rows…* ask how many; *Insert columns…* and *Add columns…*
ask how many, a name (several columns are numbered from it: Rep 1, Rep 2,
…) and the data type. *Edit column* changes the name, the
data type (number, text, date, date and time, time of day, duration), the
measurement level, the formula (empty it, or *Keep values, remove formula*,
to keep the values it computed) and the value labels (value → label;
swipe a label away to remove it), and deletes the column. For a date or
time column its *Display* section sets the decimal places of seconds and
the offset from UTC the values are shown at (they are stored in UTC), and
*Swap day and month* rereads dates that were written day first but read
month first.

**Clipboard and blocks of cells.** The clipboard button in the bar under
the grid opens the Edit menu: *Cut*, *Copy*, *Copy with column names*,
*Paste*, *Clear*, *Fill down*, *Select all cells*, *Clear cell selection*,
*Delete selected rows*, *Delete selected columns* and *Column charts*. They
act on the block of cells, else on the selected rows in the selected
columns (every column when none is selected), else on every row of the
selected columns, else on the cell being edited. Press and hold a cell for
the same clipboard commands on that cell (or on the block or selected rows
it lies in), *Select cells to here*, which picks the block from the cell
being edited to this one (hold another cell to change its far corner), and
*Whole text*. Copy writes tab-separated text, which spreadsheets and Notes
read as cells; Paste reads tab- or comma-separated text with the top-left
value at the block's corner, the edited cell or the first selected row,
adds rows and columns at the end as needed, skips a first line that
repeats the column names, and refuses the whole paste when a value does not
fit its column. *Fill down* copies the top row of the cells into the rest.
Formula columns are left alone. Each of these is one step for Undo.

**Find and replace.** The magnifier in the bar opens the find bar: type
the text and press Search or the down arrow to step to the next cell that
contains it (across each row, then down, wrapping round), with **Aa** to
match letter case. It searches the selected columns, or every column when
none is selected, and counts the rows with a match; *Select rows* selects
them. *Replace* changes the found cell and moves on; *All* replaces every
match at once (one step for Undo) and says how many cells changed and how
many could not take the new text (letters in a numeric column, formula
columns).

**Column charts and long text.** Above each column's name a small chart
shows its values over the rows analyses use: a histogram for a continuous
column, level counts for a categorical one, the values in row order for a
date or time column. Tap a bar to select its rows. *Column charts* in the
Edit menu turns them off or on. *Whole text*, in the edit bar or a held
cell's menu, opens the cell's whole value in a larger editor for long text
such as comments. A type change
that leaves values unconvertible says how many became missing and offers
Undo. A new formula column has a name and a formula, with a button for each
column that inserts it into the formula (by name, or as `col("…")` when
the name is not a plain identifier); formulas are the same Rhai formulas
as on the desktop (see [Formula columns](../reference/formulas.md)).

As on the desktop, reports follow their columns when columns are inserted,
deleted or renamed, a column a report uses cannot be deleted until the
report is closed (the column's editor lists those reports), and formula
columns recompute after every edit.

**Undo** and **Redo** in the toolbar take back and repeat changes, one
list for the whole app (cell edits, rows, columns, column settings and the
Data menu's table operations, in the order they were made); the buttons
name the step for VoiceOver. A table with changes not yet saved shows as
changed until it is saved, and undoing back to the saved state makes it
unchanged again.

**Rename table** in the Data menu gives the table a new name, one step for
Undo.

**Data menu.** The Data menu opens over the lower half of the data grid
(from the grid's bar); the grid above it can still be scrolled and selected, and
the sheet pulls up to full height. It holds the desktop's Data menu, in
its order:

- *Row states*: select all rows, clear or invert the selection, **Select
  rows where** (conditions on columns, or a formula such as
  `Height > 10 && Group == "A"`, replacing, adding to or taking from the
  selection), exclude or include the selected rows, include all rows,
  select the excluded rows, hide or show the selected rows in plots, show
  all rows, and **Colour and marker by column** with its key (one colour
  and marker per level, or a colour ramp for a numeric column). The
  footer counts the rows, selected, excluded and hidden.
- *Row subsets*: save the selection as a named subset, choose which subset
  analyses use (or all rows), and select, replace, rename or delete the
  active one. Choosing a subset computes the reports again.
- *Rows*: Sort and Remove duplicates (in place, or into a new table),
  Subset and sample (all, selected, not excluded or matching rows, chosen
  columns, a seeded random sample by percent or count, stratified), and
  Use row as column names (select that one row first).
- *Reshape*: Stack columns, Unstack by label, Transpose and Distance
  matrix. *Merge*: Combine rows (with any other open tables) and Join (key
  column pairs, which rows to keep, and a check on the keys).
- Summarize by group (statistics, quantiles and the quantile definition),
  Recode values (each distinct value with its count and a new value; trim
  spaces and change case for all; in place or into a new column), Impute
  missing values (the imputation form), New random column (any
  distribution of the calculator, seeded) and New rank column (within
  groups, with a rule for ties).

Each operation's form has the desktop dialog's settings and defaults, and
**Preview** shows the first rows of the result before it is made. A new
table opens beside its source in the same project. A table made by an
operation shows what it was made from; when a source has changed since,
it says which, and **Update from sources** makes it again from them (rows
from one source row keep its exclusion, hiding and colour).

**New analysis.** Every analysis has a phone form. **New analysis**
lists them by menu, with each menu's sections, and searches them by name
and description. A form has the same settings and defaults as the
analysis's dialog: columns limited to the levels each role takes, numbers,
choices, switches, level lists, model effects (main effects, interactions
and powers), lists such as a design's factors, and settings that appear
only when another setting calls for them. Start one from a table's **New
analysis** button or from the **Analyze** tab. New reports are marked
*New* until saved. Bootstrapping starts from a report table, as on the
desktop.

**New design.** The Projects tab's **New design** lists every design the
Design menu creates, in the same groups: two-level, three-level,
fractional and mixed-level factorials; Plackett–Burman, definitive
screening and screening with categorical factors; central composite and
Box–Behnken; D-optimal, I-optimal and split-plot designs; the four
space-filling designs; simplex lattice, simplex centroid and extreme
vertices mixtures; robust-design orthogonal arrays; and gauge study
worksheets. Each form has its dialog's settings and starting values:
factors as a list (name, low and high, plus levels, type or how hard to
change where the design needs them), the design's own options, and run
order, units and the response name under *More*. Below the settings the
design is previewed as they change: its description and run count and the
desktop preview's notes (resolution and aliasing, efficiencies, the Scheffé
models a mixture supports, and for a definitive screening design the
*Compare run sizes* table). **Create** opens the design as a new table, the
same table the desktop dialog makes with the same settings (a split-plot
design with its declared plots and mixed-model script, an optimal design
built within constraints with its evaluation). Each table also lists
**Augment design** (fold-over, center, axial or D-optimal runs, or new
whole plots, as a new table) and **Simulate responses** (adds the
simulated columns to the table and opens their true coefficients as a new
table).

**Graph builder.** **New analysis ▸ Visualize ▸ Graph canvas** on a table opens the
graph builder inside the analysis list, so Back returns to the Visualize
menu; tapping a graph report opens it too. It is the phone's form of
Visualize ▸ Graph canvas.
The page is laid out like the finished report: its title, then a Graph
card (its ⋯ menu matches the toolbar's). A new graph starts on a blank
plot: drop a column on the left strip for the Y axis, on the bottom strip
or the plot for the X axis, or tap *Choose variables…* to pick X, Y and
Color from lists. On a drawn graph, a column dropped on its left part goes
to Y, anywhere else to X. Drag a column from the tray at the top onto a shelf (X axis, Y axis, Color,
Facets, and under *More encodings* the right axis, marker size and shape,
subgroups, weight, frequency, point labels and pages), or tap a column and
pick its shelf; drag a chip from one shelf to another to move it, or tap
its × to take it off. The Chart card picks the chart form and its settings;
the Layers card turns layers on and off, each switch with its settings cog to its left, opening a settings screen
holding the same settings as the desktop's layer settings. The Axes and key
card sets each axis's scale, where the key goes, and the titles; the Row
filter card keeps or selects rows by their values, and each condition can
step through its levels (or a moving window of its range) with the ◀ ▶
buttons or Play, the place shown as *3 of 8*. The Axes and key card also opens
each axis's settings (range, tick spacing, minor ticks, tick labels, grid
lines and an axis break) and *Edit key* (rename, hide and reorder entries,
Reset key). The Reference lines card adds lines and bands at a typed value
or a statistic (mean, median, quantile, mean ± k SD, individuals-chart
centre and limits), across the whole graph, each panel or each subgroup,
with label, colour, width, pattern and opacity. Pressing a column on a
shelf offers *Add a column picker*; the Column pickers card then steps that
shelf through its columns (◀ ▶ or the menu) and chooses which columns it
steps through. The picture redraws after each change, drawn by the
desktop's figure code, on a dark page in dark appearance
(`stat_viz::dark_page`; exported and shared pictures stay white). The ⋯ menu saves the graph as a report of the table
(or saves changes to the one opened), exports the picture as PNG, SVG, PDF
or EPS, adds it to the figure page, selects rows on the picture (Tap, Box
or Lasso, linked to every plot and the grid), adds notes (text, arrow, line
or rectangle, placed by tapping or dragging on the plot and listed in a
Notes card to edit or remove), saves the graph as a graph file
(`.graph.json`, the desktop's pipeline file) or opens one onto this table,
or starts again.

**Dashboards.** A project's dashboards are listed under **Dashboards**;
**New dashboard** opens a setup page: the dashboard's name, every
table's reports to tap and pick, text tiles (each can be a heading), their
order (Edit), and **Create dashboard**, which makes the dashboard with
those tiles. Its tiles show in reading order, each report
tile with its tables and plots, each graph tile with its graph, and text
tiles as written. The ⋯ menu adds a report (from any table of the
project), a text tile, a filter (levels to keep, or a range of a continuous
column) or a column switcher, renames the dashboard, exports it as a web
page, or deletes it. Filters and switchers sit above the tiles: tap one to
change or remove it. Every tile is recomputed on the filtered rows, as on
the desktop. A report tile is the live report: its plots take the report
screen's gestures (axis rulers, selection, Reset view, full screen), and
its Response Explorer and 3-D surface turn and follow their settings. A
tile's ⋯ menu (or a long press on its header) edits its text, moves it up
or down, sets its width in the desktop's grid, or removes it. Closing the
text sheet by swiping it away keeps the text. *Add graph canvas…* adds an
empty graph of a chosen table; a graph tile's *Edit graph…* opens it in the
graph builder, and Save keeps the change in the tile. The undo and redo
buttons step back and forward through the dashboard's changes (⌘Z and ⇧⌘Z
on a keyboard). *Publish as web app…* writes the dashboard into a folder
picked in Files as the desktop does: `index.html`, the web viewer, the
project holding just what the dashboard shows, and the licence notices;
served from a web server, the page shows the live dashboard. The build puts
the viewer in the app when `scripts/build-web-viewer.sh` has built it
(`scripts/build-intents-lib.sh` copies `target/web-viewer` and
`THIRD-PARTY-NOTICES.txt` into the app's resources); without it Publish
says so.

**Report filter, column switcher and limits.** A report's ⋯ menu has
*Filter rows…* (conditions on columns: levels to keep, or a range of a
continuous column; the report is computed on the rows kept), *Column
switcher…* (the column the report can swap, and the columns to swap it
with) and, for capability reports, *Specification limits…* (lower, target,
upper). Filters and the switcher show as chips under the report's title,
with the rows kept; the switcher's arrows step through its columns. Each
change is one step of Undo, and is saved in the project with the report.

**Opening more files.** Open, and *Add to this project* ▸ data file, also
take pictures (PNG, JPEG, TIFF, BMP), Parquet, Stata `.dta`, SAS transport
`.xpt` and Excel `.xlsm`/`.xlsb`. A picture asks first, as on the desktop:
grey or colour channels, and for a large picture whether to shrink it to
the largest side the app keeps, cut a region out (drag the rectangle on the
preview or type its corner and size), or keep every pixel; and the size of
one pixel. It opens as a table of pixel rows.

**Project folders.** **Folders** under a project lists its folders as a
tree: the toolbar's folder button adds one, and pressing a folder offers
*New folder inside…*, *Rename…*, *Move to* and *Remove folder* (what it
held moves up a level); pressing a table, report, dashboard or notebook
offers *Move to* a folder or to no folder. Tap an item to open it. The
folders are saved in the project and match the desktop's project tree.

**Figure page.** Touch and hold a report's plot and choose *Add to figure
page*, or use the graph builder's ⋯ menu. The **Figure page** entry on the
Projects tab shows the page: a preview, the panels in order (drag to
reorder, swipe to remove, set the columns each spans), the page size (from
journal-column and paper sizes, or typed in millimetres), columns, space,
title, panel letters and their size, and the file's format, resolution,
font, CMYK colour and transparent background. **Export** writes the page as
one PNG, SVG, PDF or EPS file.

**Notes.** **Notes** under a project holds its notes, saved with it.

**File.** The Projects tab's **New project** menu makes a new data table (one empty
column), a table from cells copied in a spreadsheet, or a new project from
a template, and imports from a web address (JSON, delimited text or a table
on a web page) or a database. A document's ⋯ menu saves the project (the
whole project: every table's data, row states and reports, its dashboards,
notes and notebooks), saves it as a new file or as a template, renames it,
adds tables to it (empty, from the clipboard, a data file, the web or a
database; swipe a table to remove it), exports a table's data (CSV, TSV,
JSON or Excel), exports an image column as a picture, exports a table's
reports to one file (*Export reports to one file…*, also the Export button
on a table's Reports heading: PDF, Word, PowerPoint, web page, Markdown or
Excel, on Letter or A4 paper), and closes the
project, asking first when something is not saved. Opening a data file
whose table does not start in the top-left cell shows its first rows, with
where the column names and the data start, which sheets to open and whether
to stack them, as the desktop's Open dialog does.

**Settings.** The gear on the Projects tab: colour scheme, text size, how
report tables write their numbers (stars on p-values below 0.05, commas in
thousands, decimal points lined up), whether plain data files open without
the choices, the tip of the day, the format and paper for exporting
reports, and *How to use AI with AnovaCraft* (the Shortcuts actions, Siri
phrases, and assistants connecting to the Mac, Windows or Linux version).

**Analysis forms.** Every form's ⋯ menu has *Copy script* (the analysis as
a script line with the form's settings, as the desktop dialog's Copy script
gives), *Show in report…* (the report's switches, set before it runs) and
*Recode values…* (the Data menu's recode, without leaving the form). Model ▸
Nonlinear regression starts with *Curve templates*: the desktop's assay,
growth, binding and kinetics templates, each with its equation, columns,
constants, parameter starts and bounds, weighting and template settings;
*Fit curve* adds the template's report.

**Keyboard.** With a hardware keyboard, ⌘1–⌘4 switch tabs, ⌘O opens, ⌘S
saves the project, ⌘, opens Settings, ⌘Z and ⇧⌘Z undo and redo in the data
grid and dashboards, and ⌘↩ runs a form.

**Scripts.** The Scripts tab holds everything the desktop's Scripts menu
does.

- *New script* opens the editor: Rhai with highlighting, line numbers and
  the bracket matching the one at the cursor tinted. A bar above the
  keyboard completes script functions (with their signatures) and, inside
  quotes, the current table's column names; with nothing to complete it
  offers brackets, quotes and `#{`. Tap ⊟ beside a line that opens a
  `{ … }` block to fold it (it shows as `{…}`) and ⊞ to unfold it; ⋯ ▸
  *Fold* has *Fold all blocks* and *Unfold all*, and moving the cursor into
  a folded block, an error or going to a line unfolds. ⋯ ▸ *Find and
  replace* searches with *Match case*, *Whole names*, *Replace* and *All*.
- ▶ runs the script, or (hold it) only the selection, keeping its line
  numbers. The script runs in the background on the open tables; the line
  *Runs on: …* under the screen's title names the table `current_table()`
  returns (with its project's name when the project has several tables or
  another name) and is tapped to pick another. *Run script* on a table's
  screen opens a new script that runs on that table. ■ stops a run.
  The output log under the editor shows printed lines, what the run
  changed and how long it took; an error names its line, marks it in the
  margin and goes there when tapped. A script's data edits merge as one
  change, its reports and row states are applied, and tables it shows open
  as documents of their own. A table edited while the script ran keeps its
  edits and the script's version opens as a new table.
- *Save* writes the script to the scripts folder (*On My iPhone ▸
  AnovaCraft ▸ Scripts* in Files). Text not saved yet is kept as a draft and
  is there again when the script is opened next. *Open from Files* copies one in, and
  *Share…* sends the `.rhai` file. *Keep in project…* stores the script in
  an open project file, optionally offered to run when the project opens:
  opening such a project asks *Run*, *Show in Scripts* or *Don't run*.
  Keeping one under the name of another asks before it replaces it.
  Scripts in the folder and kept in projects are listed in the tab; hold
  one to run it, keep it in a project or switch its offer to run on open;
  swipe to delete.
- *Record actions* follows everything done on the phone (opening files and
  samples, analyses, data and row-state changes, closing and saving) and
  *Stop recording* opens the script that repeats it in the editor, as
  Scripts ▸ Record actions does on the desktop. The tab shows ● while
  recording.
- *Notebooks* lists the notebooks of the open tables' projects and *New
  notebook* adds one. Code cells run with ▶ (or ⋯ ▸ *Run and go to next*),
  or all of them with ▶ in the bar; they share variables and functions
  until ⋯ ▸ *Restart*. Each shows its run number and outputs: printed
  lines, errors (tap to go to the line), its value (a table as its first
  50 rows, rows of maps as a table, a map as names and values), the reports
  it added (tap to open) and what it changed. Text cells show lines starting
  with `#` as headings; *Edit* changes them. Cells are added, moved,
  deleted and switched between text and code from their ⋯ menu; the
  notebook's ⋯ menu has *Clear outputs*, *Copy as one script*, *Open as
  script*, *Rename…* and *Delete notebook*. A project file's notebooks are
  saved back into it as they change.
- *Run script over a folder* runs a script from the scripts folder once
  for each data file in a folder picked in Files (optionally only files
  matching a pattern such as `*.csv`), shows what each run prints as it
  comes, can stop after the file being run, and opens what the runs
  returned as a table, *Batch results*, as the desktop's Scripts ▸ Run
  script over a folder does.
- *New formula column* gives a table a column computed per row: the
  formula editor has *Columns* and *Functions* browsers that insert at the
  cursor, the first ten rows previewed as you type, errors with their place,
  the formula set out as mathematics under *Reads as*, and *Store as* (the
  result's type, numbers, text, or a date or time type). The column is
  added as one change.

**Manual.** Ask a question and read the matching passages of the iPhone
app's own Quick Guide and Reference Manual (`docs/iphone-guide`,
`docs/iphone-manual`, written for the phone), with the
same offline search as Help ▸ Ask the manual. Above the search, those two
books and the Validation Study open as PDFs, and *About AnovaCraft* gives the version and
the open-source licences. *AI and Shortcuts* is the page Settings also
opens. *Crash reports* lists the reports written when a step stopped with an
internal error (the app carries on and says a report was saved), to read,
share or delete.
