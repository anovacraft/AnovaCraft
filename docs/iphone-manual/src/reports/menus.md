# Report menus

The ⋯ at the top of a report holds everything that acts on the whole
report. Each card's ⋯ holds that card's own commands, then the report's
options again. **Show in report**, **Save to the table**, **Model
explanations** and **Rows** are submenus.

## Settings and Edit analysis

- **Edit analysis…** opens the report's form filled with its columns and
  settings. **Update** changes this report; **Run as new** adds another
  report with the new settings and opens it, leaving this one as it was.
  Either way the report keeps its display choices (Show in report
  switches, plot looks, row filter). A graph is changed in the graph
  builder instead.
- **Settings…** lists the report's settings that are choices, numbers or
  lists, as on the desktop's report menus: for example a one-way model's
  pairwise comparison method, comparisons with a control (Dunnett) or the
  best (Hsu), comparisons within slices and slopes by group; a control
  chart's type, subgroup size, moving-average span and run rules; an
  attribute chart's type and run rules; capability's layout, probability
  plot and bootstrap intervals; a distribution's tolerance interval,
  outlier tests and runs test; Pareto pooling into Other; and, for the
  comparisons, power and the Series and Signals reports, the analysis's
  own settings (level, alternative, hypothesized values, methods, windows,
  smoothing). Each change computes the report again at once (typed numbers
  after a short pause).

## Save to the table

The columns the report can add to its table, as on the desktop: predicted
values, residuals, a prediction formula column, scores, cluster numbers
and so on. The column is added at the end of the table and a message names
it. Undo in the data grid takes it away.

## Show in report

The report's switches: extra tables, plots and tests, the Response
Explorer and the 3-D surface profiler, and for 3-D views their own
switches (drop lines, wireframe, floor map). Turning one on or off
computes the report again.

Predictive models have a **Model explanations** submenu beside it (see [Interactive model
views](interactive.md#model-explanations)).

## Filter, switcher and limits

- **Filter rows…** (or **Add a filter condition…**): conditions on
  columns (levels to keep, or a range of a continuous column). The report
  is computed on the rows kept; the table and its other reports keep
  every row.
- **Column switcher…**: the column the report can swap, and the columns
  to swap it with.
- **Specification limits…** (capability reports): lower limit, upper
  limit and target.

Filters and the switcher show as chips under the report's title, with the
number of rows kept; tap a chip to **Change…** or remove it, and the
switcher's arrows step through its columns. Each change is one step of
Undo and is saved with the report.

## The report's own commands

Some reports add commands of their own:

- Open a listed model as its own report: each model of a model search,
  each best-subsets model, stepwise's selected model, each response of
  several responses, a screened response.
- **Add proposed runs to the table** (Propose next runs).
- **Save forecasts as data table**, **Save limits as data table** and
  **Make stacked table**, each opening the new table in the project.

## Row commands

Under **Rows**: **Clear selection**, **Invert selection**, **Exclude selected rows**,
**Include all rows**, **Hide selected rows** and **Show all rows**.
Excluding or including rows computes every report of the table again.

## The whole report

- **Add to dashboard**: one of the project's dashboards, or **New
  dashboard**.
- **Duplicate on another table…**: the same analysis on another open
  table; pick the stand-in for each column whose name differs, and
  **Duplicate**.
- **Copy as script**: the script lines that make this report.
- **Export as**: PDF, Word, PowerPoint, web page, Markdown or Excel.
- **Collapse all sections** and **Expand all sections**.
- **Remove report**.

## A card's own commands

| Card | Commands |
|---|---|
| A table | **Copy table** (tab-separated), **Save as data table** (a new table in the project), **Bootstrap…** (see [Running an analysis](../analyses/forms.md#bootstrap)) |
| A plot | **Reset view**, **Full screen**, **Show all branches** (trees), the plot commands (see [Plots](plots.md#the-plots-menu)) and **Rows** |
| A contour plot | **Contour look…** (see [Interactive model views](interactive.md#contour-look)) |
| The 3-D surface | **Reset view**, **View from above**, **Side view**, **Contour look…** and **Rows** |
