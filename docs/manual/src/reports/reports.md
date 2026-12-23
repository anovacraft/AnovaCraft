# Reading a report

Each analysis produces a **report**: a tree of collapsible sections, such as
fit statistics, parameter estimates, test tables and plots. Reports appear
on the document's **Results** tab (newest first) and in **Side by side**
view.

![A linear model report with its ⋯ Options menu open](../images/report-options-menu.png)

## The report's heading

Each report reads like a document page: a row with the kind of analysis in
small blue capitals (LINEAR MODEL) at its left and the report's commands at
its right, over the title in large type (the model formula, or the columns
analysed), which has the pane's whole width to itself. Click the title, or the chevron before it, to fold the
report down to its heading. A folded report is one line: the kind of
analysis in semibold, then its title in grey (*Principal Components
(correlations)* Sepal length, Sepal width, …), so reports of the same
columns stay told apart. Charts and capability studies are split the same
way ("Xbar Chart" over "Diameter"). **⋯ Options**, **Export…** and × sit at
the right end of the row above the title (and of a folded report's line); a report on a dashboard tile or in a window of its
own has no × there (the tile's × or the window's close button does that
job, and **Remove report** stays in ⋯ Options). Reports are parted by a
thin line.

## Sections

Click a section's heading (or its chevron) to collapse or expand it. Open
sections are parted by a little space. Tables have a heading row in grey
semibold over a firmer rule, and a thin rule under each row instead of
stripes. Numeric table cells use a
monospaced font, so digits line up.

The results scroll up and down only: reports keep to the width of their
window or pane. Section titles too long for one line wrap onto the next,
rows of controls (a plot's settings, the graph canvas's shelves and
choices) wrap where they run out of room, and a Response Explorer with
more factors than fit across lays its panels out in rows. The few
contents that cannot shrink, such as a table with many columns or a
diagram laid out to fit its text, scroll sideways inside their own
section, with a scroll bar under them, while the rest of the report stays
put. Where they are cut off, the edge fades with a ▸ (◂ at the left once
scrolled), so the hidden columns are not mistaken for none. A table's rules
run under all of its columns.

**Collapse all** and **Expand all**, buttons on a bar above the reports
(set off from them by a thin rule), close every report down to its title
or open every report and all its sections. **Export
all…**, beside them, saves all of the table's reports (or the ones you
pick) as a document; see
[Saving plots and results](exporting.md#whole-reports-as-documents). The × beside a
report's ⋯ Options button removes that report; for 30 seconds a small
floating note just above the status bar offers **Undo remove**, which puts
it back where it was. When rows are
excluded, a faint "N of M rows excluded" note sits beside the buttons;
click it to select the excluded rows.

With two to four reports, a **Go to** line lists their titles (newest
first); click one to open that report and scroll to it. With more, a **Go to
▾** list beside the buttons holds the titles instead, so the line never wraps.
Titles too long for their room are shortened so that reports of one kind
stay told apart: where two titles share their start, the shortened title
keeps its kind and the words where it differs ("Linear Model: …Time +
Pressure"); otherwise it is cut at its end. Numbers are never cut in two.
The sidebar shortens table and report names the same way, and the full
name shows when you point at it.

P-values below 0.05 in report tables are shown in strong text with
conventional significance stars after them, the same stars the Effect
Pareto uses: \*\*\* p < 0.001, \*\* p < 0.01, \* p < 0.05. They stand
out without relying on colour, the values stay lined up whether or not they
carry stars, and a small key under the table (\*\*\* p < 0.001, \*\* p <
0.01, \* p < 0.05) says so. In a table that also has adjusted p-values (a
multiple-comparison or false-discovery-rate adjustment) the stars mark the
adjusted p-value instead, and the key reads Adjusted p: \*\*\* < 0.001,
\*\* < 0.01, \* < 0.05: a raw p-value below 0.05 that the adjustment does
not reject is left unmarked. A table that sets several adjustments side by
side (Adjust p-values) marks none, since each column answers a different
question. The stars follow the p-value as the table shows it (0.04996 shows
as 0.0500 and is not starred, while the Effect Pareto, which reads the
unrounded value, stars it), and they are a screen aid: exported reports
give the p-values without them. Turn this off in File ▸ Settings… (Mark
p-values below 0.05 with stars). Decimal points line up in each column
(on by default), and Settings can also separate thousands with commas
(184,150,146).
Copied tables carry the plain numbers. While the getting-started tips are on,
the line beside the buttons is a reminder of how to work the plots; the round
**?** button beside each plot (**Plot tips**) shows the same reminder when you
point at it, and keeps it open when you click it.

## The options menu

Each report has a **⋯ Options** menu, also opened by right-clicking the
report's heading or any section heading. From top to bottom:

- **Show in report**: the report's on/off options, each a switch with its
  label at the left and the switch at the right edge of the menu. A switch
  that is on is filled in blue with its knob at the right end, so the
  knob's place shows the state as well as the colour; click anywhere on the
  row to flip it. Under the pointer the row turns blue and its switch
  white, the knob of a switch that is on taking the blue. The options add or remove sections in place
  (diagnostics, extra tests, plots) without running the analysis again;
  choices with several settings (pairwise comparisons, chart type, run
  rules) open a submenu, marked ›. Options that fit only some models appear
  only for them: the one-way options (tests of equal variances, pairwise
  comparisons, a linear trend, comparisons with a control or with the best)
  are listed only when the model has a single categorical factor. The
  chapters on each analysis list its options.
- **Save to the table ›** lists the columns the report can add to the
  table, such as predicted values, residuals, component scores or cluster
  numbers.
- **Edit analysis…** reopens the report's dialog with its settings filled
  in; **Update** changes the report in place (see
  [Using analysis dialogs](../getting-started/dialogs.md#editing-an-analysis)).
  **Open in window** shows the report in a window of its own (in that
  window the item reads **Back to main window**; see
  [Views in windows of their own](../data/documents.md#views-in-windows-of-their-own)),
  **Add to dashboard ›** puts a copy on a dashboard, and **Duplicate on
  another table…** makes the same report on another open table.
- **Filter rows…** narrows this report alone to chosen rows, and the
  **Column picker** switch steps it through other columns (see
  [Filtering a report and switching its column](#filtering-a-report-and-switching-its-column)).
- **Export report…** saves the report as a document, **Copy as script**
  copies the script call that recreates it (see
  [Scripting and recording](../reference/scripting.md)), and **Bootstrap a
  table ›** re-runs it on resampled rows.
- **Collapse all sections** and **Expand all sections** close or open every
  section of this report at once, and **Reset all plot views** re-fits
  every plot in it.
- **Remove report**, in red at the foot of the menu (its row turns red
  under the pointer), closes the report; the status bar offers **Undo
  remove** for 30 seconds.

Right-clicking the report's heading gives the same options, followed by
Edit analysis…, Open in window, Add to dashboard and Export report….
Right-clicking a section heading puts that section's own items first.
Right-clicking the heading of a plot section also offers to save the plot
(see [Saving plots and results](exporting.md)).

## Filtering a report and switching its column

**⋯ Options ▸ Filter rows…** gives a report a row filter of its own. A
**Row filter** line appears under the report's title: **+ Add condition**
lists the table's columns. A categorical column becomes a condition with a
check box per level; a continuous one becomes a **from** / **to** interval
(ends included). Each condition shows as a button such as
`Region ∈ {East, West}` or `20 ≤ Age ≤ 40`; click it to change the levels or
the interval, or to remove the condition. A row must pass every condition.
**Clear** (or ⋯ Options ▸ **Remove row filter**) takes the filter away.

**Filter panel** on the same line opens the conditions as a form under it:
each condition in a box with its column's name, a list of its levels with
**Select all** and **Clear** (a categorical column) or a **from** and a **to**
slider (a continuous one), and **×** to remove it; **+ Add condition** sits
at the bottom. **Step through** on a condition shows one slice at a time:
a categorical column one level at a time, a continuous column a window of
fixed width (the interval you set, or a tenth of the column's range when
the interval spans all of it) moved along by its own width. **◀ Previous**
and **Next ▶** step by hand and wrap round at the ends; **▶ Play** steps on
by itself at the number of seconds shown (0.2 to 10) until **⏸ Pause**. A
note such as "Level 2 of 3: B" or "Window 4 of 10: 1950 ≤ Year ≤ 1951.5"
says where it stands. Each step recomputes the report, so this shows how an
analysis changes across the levels of another column, in the manner of
Cleveland's conditioning plots (*Visualizing Data*, 1993). Adjacent windows
share their end points, so a value exactly on a boundary appears in both.
The steps are ordinary filter edits: the filter shown when you save is the
one saved.

![Plant growth: a report with its filter panel open on Fertilizer, stepping through the levels](../images/report-filter-panel.png)

The filter changes this report only. The rows it leaves out are not excluded
or hidden in the table, so the data grid and every other report still use
them. The report recomputes from the rows that pass (an interval dragged with
the mouse applies when you let go), its plots leave the other rows out, and a
faint "N of M rows filtered out" note beside the title says how many it left
out. Selecting points in a filtered report still selects those rows
everywhere. The filter is saved with the report in a project and in
**Copy as script**, and a column used by a filter cannot be deleted while the
report is open (a renamed column is followed).

Reports built around one response or measured column (linear, generalized
linear, penalized and stepwise models; distributions; control charts and
capability studies; bivariate fits, whose Y column switches; multi-vari
charts and analysis of means) also offer **⋯ Options ▸ Column picker**. A
line under the title shows the column now in that role, with **Previous**,
**Next** and a list to pick another, and "2 of 6" for its place in the list.
Choosing a column recomputes the report on it, with every other setting
kept, so you can step one analysis through many columns. The list starts
with every column of the same kind (numeric or text) that the report does
not already use in another role; **choices…** ticks which ones it holds, and
**×** removes the picker. For a capability study, the line below holds
the **specification limits for** the column shown: each column keeps its own
limits as you step through, and a column seen for the first time starts with
the limits of the one before. A generalized linear model's event level goes
back to its default when the response changes.

The same reports take a column dropped on a plot axis. Drag a column from
the variables list over a plot: an axis whose title is the report's own
column (the response of a model's fit plots, the column of a distribution's
histogram or a control chart's values) is outlined, and a note beside the
pointer says "Analyse Weight instead of Height". Letting go there switches
the report to that column, just as choosing it in the column picker does
(the picker need not be on). A column of another kind, or one the report
already uses in another role, is refused with a note saying so; axes that
show other quantities (counts, residuals, quantiles) take no drops.

![A distribution report with a row filter on one categorical column and the column picker on](../images/report-filter-switcher.png)

## Reports stay current

A report is bound to its table's data and row states. Editing the data or
excluding rows re-runs it. Projects store each report's request and display
options, and reopening the project re-runs it exactly.

Reports are computed in the background, so typing in the grid, excluding
rows or scrolling never waits for a slow analysis. A report that takes more
than a moment shows a spinner and **Updating…** in its title bar, with its
previous result dimmed beneath until the new one arrives. Analyses with many
repeated steps (random forests, boosted trees, Bayesian sampling, bootstrap
intervals, the model search) count them: **Updating… 120 of 500**.

**Cancel** in the title bar stops the computation, including predictive
model fits and their tuning. The report keeps its
previous result and says **Computation cancelled**; **Compute again** starts
it once more. A further edit to the data also starts it again. When rows were
added, removed or reordered, the previous result no longer lines up with the
table, so the report shows a short note instead of it until the new result
arrives.

If an analysis stops with an unexpected error, the report keeps its previous
result and shows the error above it; the rest of the app carries on.
New reports, and the reports of a project being reopened, appear at once and
fill in as they finish. Exporting reports first finishes any that are still
updating, so exported files always hold current results.

## Model reports

Every model report includes an **Effect Pareto**, a bar chart of −log₁₀ p for
each effect, so the strongest effects stand out. It sits on a tinted card,
with dashed lines at p = 0.05 and p = 0.01 and each effect's p-value and
significance stars beside its bar. Models keep the hierarchy
principle: an interaction or a power implies its lower-order effects. Model
dialogs enforce it, stepwise selection respects it, and a report notes when
a model breaks it.

Linear, generalized linear, penalized, nonlinear and decision tree reports end with a
**Prediction Formula** section showing the fitted equation, with a **Copy
formula** button. **Save prediction formula** writes it as a
[formula column](../reference/formulas.md), so predictions follow edits to the
data and are computed for new rows.
