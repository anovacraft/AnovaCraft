# Graph builder

**New analysis ▸ Visualize ▸ Graph canvas** opens the graph builder inside
the list of analyses, so **Back** returns to the Visualize group; tapping
a graph report in a table's list opens it too. Graphs are drawn by the
desktop's figure code, so a graph looks the same on both.

![The graph builder](../images/iphone-graph.png)

## Starting a graph

The page is laid out like the finished report: its title, then a
**Graph** card (its ⋯ menu matches the toolbar's). A new graph starts on a
blank plot: drop a column on the left strip for the Y axis, on the bottom
strip or the plot for the X axis, or tap **Choose variables…** to pick X,
Y and Color from lists and **Draw**. On a drawn graph, a column dropped on
its left part goes to Y, anywhere else to X. The graph is drawn on a dark
page in dark appearance; exported and shared pictures keep a white one.

## Shelves

Drag a column from the tray at the top onto a shelf (**X axis**, **Y
axis**, **Color**, **Facets**, and under **More encodings** the right
axis, marker size and shape, subgroups, weight, frequency, point labels
and pages), or tap a column and pick its shelf. Drag a chip from one shelf
to another to move it, or tap its × to take it off. Touching and holding
a column on a shelf offers **Add a column picker**; the **Column
pickers** card then steps that shelf through its columns (◀ ▶ or the
menu), and **Columns to step through…** chooses them.

## Cards

- **Chart**: the chart form and its settings.
- **Layers**: each layer's switch (points, fits, smoothers, box plots,
  violins, summaries, ellipses, contours, bins, formula curves, bars,
  lines, heat maps, histograms, dot plots, probability plots) with its
  settings cog to its left, holding the desktop's layer settings. A
  formula curve takes `y =` formulas (**Add a formula**). **Bring
  forward** and **Send backward** change the drawing order.
- **Axes and key**: **X axis scale** and **Y axis scale** (linear, log,
  and the others), where the **Key** goes, the titles, each axis's
  settings (**Range** with **Fit to the data**; **Automatic tick
  spacing**, **Minor ticks**, **Tick labels**; **Grid lines**; **Break
  the axis**) and **Edit key** (rename, hide and reorder entries, **Reset
  key**).
- **Row filter**: **Add a condition** on a column; **Show only matching
  rows**, **Analyse only matching rows** and **Select matching rows**.
  Each condition can step through its levels (or a moving window of its
  range) with ◀ ▶ or Play, its place shown as *3 of 8*.
- **Reference lines**: **Add a line** or **Add a band** at a typed value
  or a statistic (mean, median, quantile, mean ± k SD, individuals-chart
  centre and limits), drawn for the whole graph, each panel or each
  subgroup, with label, colour, width, pattern and opacity.
- **Notes**: the notes added from the ⋯ menu, to edit or remove.

The picture redraws after each change.

## The ⋯ menu

- **Save graph** (to the table's reports) or **Save changes** (to the graph
  opened).
- **Export picture**: PNG, SVG, PDF or EPS.
- **Add to figure page**.
- **Select rows**: **Tap**, **Box** or **Lasso** on the picture, linked
  to every plot and the grid.
- **Add a note**: **Text**, **Arrow**, **Line** or **Rectangle**, placed
  by tapping or dragging on the plot.
- **Save graph file…** (`.graph.json`, the desktop's pipeline file) and
  **Open graph file…** onto this table.
- **Start again**.
