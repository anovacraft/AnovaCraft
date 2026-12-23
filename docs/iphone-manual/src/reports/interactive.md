# Interactive model views

Model reports can end with views you work with your fingers. Turn them on
in the report's ⋯ ▸ **Show in report** when a report does not show them.

## Response Explorer

One panel per factor shows the predicted response, with its confidence
band, as that factor varies while the others stay at their settings; the
prediction and its interval are above the panels. Tap a panel, or hold
and drag along it, to move that factor's setting, or use the slider
(continuous factors) or level picker (categorical factors) under it;
every panel and the prediction follow. All panels share one vertical
scale, so effects compare directly. Tap the number beside a slider to
type an exact value (it stays inside the factor's range). **Reset
settings** returns every factor to its starting setting, and the share
button saves every panel as one figure (PNG, SVG, PDF or EPS).

## 3-D surface profiler

The predicted response over two continuous factors, shaded by height,
with contour lines on the surface and a contour map on the floor; the
other factors stay at the Response Explorer's settings, and a dot marks
the current setting.

- Touch and hold one finger on it until the phone gives a light tap,
  then drag to turn it; a quick swipe scrolls the page instead (in full
  screen it turns at once). Pinch to zoom, double-tap to reset. The card's ⋯ has **Reset
  view**, **View from above** and **Side view**.
- **Across** and **Depth** choose the two factors when the model has more.
- Observed rows, when shown, are dots joined to the surface; tap one to
  select its row.
- *Factor settings* under it sets each other factor's value (typed or
  picked; **Reset settings** returns to the starting settings) until the
  Response Explorer moves again.
- *Display* sets **Grid divisions** (8 to 40) and **Contour levels** (0
  to 20), and turns **Contours on surface**, **Contour map on floor** and
  **Grid lines** on or off.
- The share button saves the surface as drawn (in the light appearance)
  as a PNG, SVG, PDF or EPS figure.

## 3-D scatter and data surfaces

A **3-D scatter plot** report draws its points in a card that turns under
one finger after the same touch and hold (with the same light tap), pinches to zoom and double-taps back to its saved view; the
angle it is left at is saved with the report. Points take the report's
colour, size and marker columns (with their key under the card), drop
lines when switched on, excluded rows hollow and selected rows ringed;
tap a point to select its row. A **Contour and surface plot** report
shows its 3-D surface the same way, with **Show in report** choosing what
it shows (contour plot, surface, filled or mesh surface, contour lines on
the surface, floor map, points).

## Contour look

On a report with a contour plot, the section's ⋯ (and the 3-D card's) has
**Contour look…**: **Fill between levels**, **Level lines** and **Level
values**; the **Colours** ramp, **Reverse colours** and **Opacity**;
**Centre at a value** for diverging ramps; **Set the number of levels**
and a **Fixed range**. **Lines only** and **Default** are quick starts;
**Default** returns to the report's own look.

## Model explanations

A predictive model report (decision tree, random forest, boosted trees,
neural network, support vector machine, partial least squares, adaptive
splines, penalized regression, Gaussian process) has a *Model
explanations* submenu in its ⋯ menus:

- **Partial dependence with ICE curves**: how the prediction changes with
  each predictor on average (the thick line) and for each row (the thin
  lines), and **Centre the curves at the first value** to compare their
  shapes.
- **Shapley values**: how much each predictor moved each row's prediction
  away from the average; **Explain the selected row** breaks down the
  first selected row's prediction (the menu names the row).
- **Save Shapley values**: one column per predictor in the table.

The settings are saved with the report.

## Several responses

A **Model ▸ Several responses** report ends with four cards.

- **Linked Response Explorer**: each response's prediction (with its
  interval), **Find best settings** (then **Set to** #1, #2, … with each
  solution's overall desirability D), **Reset settings**, the share button
  (the whole linked explorer as a figure), and for each factor its panel
  for every response and for the overall desirability, moved together by
  one slider or level picker. The settings are saved with the report once
  the moves pause.
- **Goals (desirability)**: each response's **Goal** (*Maximize*,
  *Minimize*, *Target* or *None*), its limits, target, importance and
  shapes, with the **Predicted** value, its **Desirability** and the
  **Overall desirability**. A goal that is not valid is named and not
  applied.
- **Constraints on the factors**: the limits the best-settings and
  robust-settings searches keep to, typed one per line in the factors'
  units, with **Apply**.
- **Simulation setup**: **Simulate variation around the current
  settings**; each continuous factor's **Distribution** (*Fixed*,
  *Normal*, *Uniform* or *Triangular*) and spread; each response's noise
  SD (**Use RMSE**) and specification limits; runs and seed; **Check a
  specification region around the settings** (each factor's low and high,
  **Center on the current settings**); **Find robust settings**; and
  **Save simulated runs as a new table**.

The report's own sections (best settings, simulation summary, region and
histograms) compute again after each change.
