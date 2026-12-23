# Reports

A report is the result of one analysis. It opens when the analysis has
run, and stays in the table's **Reports** list.

![A report](../images/iphone-report.png)

## Reading a report

A report is a stack of cards: tables of numbers, plots and short notes.
Tap a card's heading to fold or unfold it. Long tables show their first
rows with **Show more rows**; wide ones scroll sideways. Plots can be
tapped, dragged and opened full screen (see [Plots](plots.md)).

## The report's ⋯ menu

The **⋯** at the top right holds everything you can do with the report:

- **Edit analysis…** reopens the form with the report's settings, to
  **Update** the report or **Run as new** beside it. **Settings…** changes
  choices in place, such as the pairwise comparison method or a control
  chart's run rules; the report recomputes as you change them.
- **Save to the table**: columns the analysis can add to the data, such as
  predicted values, residuals or cluster numbers.
- **Show in report**: switches for the parts a report can show or leave
  out, such as residual plots, extra tests or the Response Explorer.
- **Filter rows…** makes this report use only some rows, without
  excluding them anywhere else. **Column switcher…** lets you step the
  report through other columns with arrows above it. A capability report
  also has **Specification limits…**.
- Some reports add their own commands, such as opening a model's report
  for each response, adding proposed runs to a design, or saving
  forecasts as a table.
- **Rows**: the row commands (see [Data](data.md)).
- **Add to dashboard**, **Duplicate on another table…** (the same
  analysis on another open table, after you match up its columns), **Copy as
  script** and **Export as** (PDF, Word, PowerPoint, web page, Markdown,
  Excel).
- **Collapse all sections** and **Expand all sections**.
- **Remove report**.

The share button beside it sends the report as a PDF to Mail, Messages,
Files or any app.

## A card's ⋯ menu

Each card has its own **⋯** (touch and hold its heading for the same
menu). A table's card has **Copy table**, **Save as data table** and
**Bootstrap…** (rerun the analysis on resampled rows to get intervals for
every number in the table). A plot's card has the plot commands described
in [Plots](plots.md).

## Interactive parts

Model reports can show more than numbers:

- **Response Explorer**: a small plot per factor showing how the
  prediction changes as that factor changes, the others held still. Drag
  the vertical line in any plot, or move the slider under it, and every
  plot and the predicted value follow. **Reset settings** goes back.
- **3-D Response Surface**: the fitted surface over two factors. Turn it
  with one finger, pinch to zoom, double-tap to reset; pick which factors
  go across and in depth.
- **Model explanations** (predictive models): partial dependence and ICE
  curves, and Shapley values saying how much each predictor moved one
  row's prediction.
- **Several responses**: when a model has more than one response, set a
  goal for each (maximize, minimize, hit a target) and **Find best
  settings** searches for the factor settings that best meet them all.

Turn these on in **Show in report** if a report does not show them.
