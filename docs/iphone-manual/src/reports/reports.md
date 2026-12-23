# Reading a report

![A report](../images/iphone-report.png)

A report opens when its analysis has run and stays in its table's
**Reports** list (tap to open, swipe left to remove). Its title is the
analysis; above its cards, chips show the report's own row filter and
column switcher when it has them (see [Report menus](menus.md#filter-switcher-and-limits)).

## Cards

A report is a stack of cards, one per section, in the same order as on
the desktop. Tap a card's heading to open or close it; long tables of
values start closed. Each card has a ⋯ menu beside its heading (touching
and holding the heading opens it too).

- **Tables** keep their numbers right-aligned in digits of equal width
  and wrap long row labels. A table too wide for the screen first
  switches to smaller text, then scrolls sideways, with a fade at the
  right edge showing there is more. A table of more than 200 rows shows
  the first 200, with **Show more rows** under them. **Settings ▸ Report
  tables** can mark p-values below 0.05 with stars, separate thousands
  with commas and line up decimal points.
- **Plots** are drawn on the phone and answer to touch (see
  [Plots](plots.md)): scatter and fit plots, control charts, histograms
  and bar charts, box plots, survival curves, Pareto charts, heat maps and
  spectrograms, word clouds, images, decision trees and cause-and-effect
  diagrams. A wide tree or diagram scrolls sideways.
- The **Effect Pareto** of a model report is drawn as bars, each with its
  −log₁₀ p printed beside it and a rule at p = 0.05.
- **Notes** say what a report could not do, or how to read it.
- **Interactive views** (Response Explorer, 3-D surface, several
  responses, model explanations) are described in [Interactive model
  views](interactive.md).

When the data change (an edit, excluded rows, another subset), every open
report computes again.

## Sharing

The share button at the top writes the report as a PDF and opens the
share sheet. The report's ⋯ ▸ **Export as** writes other formats (see
[Exporting and sharing](../files/exporting.md)).
