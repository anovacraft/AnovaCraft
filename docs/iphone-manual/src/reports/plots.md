# Plots

Every plot is drawn on the phone from the same marks, key and ranges as
the desktop's figure, and works as it does on the desktop.

## Gestures

- **Axis rulers.** Hold briefly on an axis's numbers and drag: near either
  end of the axis the drag moves that limit only (the value under your
  finger follows it), elsewhere it shifts the whole axis. Pinching and
  scrolling never move a plot.
- **Selecting rows.** Tap a point, bar or tree node to select its rows;
  tap empty space to clear the selection. Hold briefly inside the plot and
  drag to select the rows in a box, or, with **Selection shape ▸ Lasso**
  in the card's ⋯ menu, inside a freehand outline. The selection is
  shared by every plot of the table, which ring the selected points (bars
  fill their selected share), and by the data grid, which highlights them.
- **Reset view.** Double-tap a plot, or choose **Reset view** from its
  card's ⋯ menu, to fit it to its data again.
- **Full screen** in the same menu shows the plot alone, where drags start
  without the brief hold. Its ⋯ menu has the same commands.
- **Trees.** Double-tap a node to hide or show its branches (**Show all
  branches** brings them all back).
- **Tapped points.** Tapping a point also shows a small card with its row
  number, its values on both axes, the values of the columns chosen with
  **Columns shown for a tapped point…** (saved with the table, as on the
  desktop), and whether the row is excluded. Tap the card, empty space or
  another point to close or replace it.

Inside a report the brief hold before a drag lets an ordinary swipe scroll
the page.

## The plot's menu

- **Copy plot** puts the plot on the clipboard as PNG and PDF, so another
  app pastes whichever it reads.
- **Save plot as…** (see below).
- **Add to figure page** (see below). Touching and holding a plot drawn as
  a picture offers it too.
- **Plot settings…**: the plot's **Title** and each axis's title (empty
  fields keep the defaults, shown greyed), minimum and maximum, tick
  spacing, **Grid lines** (*None*, *Major*, *Major and minor*), **Minor
  ticks**, **Tick marks** (*Inside*, *Outside*, *Both*), **Tick labels**
  and their **Number format** (*Automatic*, *Decimals*, *Percent* or
  *Scientific*, with **Digits**), **Show key** and **Equal scale on both
  axes**. X–y plots also take **Reference lines** and **Reference
  bands**: horizontal or vertical, at a typed value or a statistic of the
  plotted data (mean, median, a quantile, mean plus k standard
  deviations, an individuals chart's centre line or limits), with a
  label, colour, pattern (*Solid*, *Dashed*, *Dotted*, *Dash-dot*), width
  and, for bands, opacity and edge lines and values; swipe one away to
  delete it. **Reset plot settings** goes back to the defaults. **Done**
  keeps the settings; Undo in the data grid takes them back.
- **Copy plot style** and **Paste plot style…**: paste any of **Axis
  ranges**; **Ticks, grid and spines**; **Font and size**; **Reference
  lines**; and the **Key** onto **This plot** or **Every plot in this
  report**.
- **Selection shape**: *Box* or *Lasso*.
- **Columns shown for a tapped point…**.

Plot settings and styles are kept with the report in the project file,
exactly where the desktop keeps them, so a plot styled on the phone looks
the same on a Mac or iPad, and the other way round. Axis breaks and tick
labels typed on the desktop are drawn on the phone too.

## Saving a plot

**Save plot as…** writes **PNG**, **SVG**, **PDF** or **EPS**. Choose a
**Size on paper** (in millimetres or inches, or a **Journal width**: one
column 89 mm, one and a half 120 mm, two columns 183 mm; **Keep
proportions** links width and height), the PNG **Resolution**, a sans-serif
or serif **Font**, the **Text size** and a **Transparent background**,
with a preview; **Save** opens the Files exporter. The plot keeps these
choices, as on the desktop.

## The figure page

**Add to figure page** (in a plot's menu, or the graph builder's ⋯) puts a
plot on the figure page; plots can come from any open table. The **Figure
page** entry on the Projects tab shows the page:

- a preview;
- the **Panels** in order (drag to reorder, swipe to remove, **Columns
  spanned** for each);
- the **Page**: its size (journal-column and paper sizes, or typed in
  millimetres), **Columns**, spacing, **Title**, **Panel letters** and
  their **Letter size**, and **Plots keep their own titles**;
- the **File**: **Format** (PNG, SVG, PDF or EPS), **Resolution**,
  **Font**, **CMYK colour** and **Transparent background**.

**Export** writes the page as one file.
