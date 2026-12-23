# Response Explorer and 3-D profiler

## Response Explorer

For a fitted model, the Response Explorer shows a row of slice plots, one per
factor. Each plot shows the predicted response as that factor varies, with a
confidence band, while the other factors are held at their current settings.

- Drag a factor's vertical setting line (or click in its panel) to change
  its setting. Every panel and the predicted value update as you drag. You
  can also type an exact value below each panel. The setting line is drawn
  in a neutral slate grey (light grey in the dark appearance). That colour
  is used for nothing else in the panels, so the line never blends with the
  predictions or intervals (red), the points (blue) or selected rows
  (orange). A dashed grey line across the panels marks the current
  prediction.
- A categorical factor's panel shows the prediction at each level with its
  confidence interval as a bar; click a level to choose it. The chosen
  level's prediction is a diamond instead of a dot. Its interval bar is
  drawn over the setting line, in the same solid colour as the other bars,
  so it reads just like the others.
- All panels share one vertical scale, so you can compare the size of each
  factor's effect directly. Penalized fits are shown without bands.
- A button returns to the starting settings: continuous factors at their
  means, categorical factors at their most common level.
- In a **mixture** model, moving one component rescales the others so the
  mixture still sums to one.
- In the **several responses** report there is one row per response, plus a
  row for the overall desirability, all linked (see
  [Model: several responses](../analyses/several-responses.md)).
- The panels share one size. Drag the strip under them to make every panel
  taller or shorter together; drag its right-hand corner, or the strip beside
  the last panel, to make every panel wider or narrower. Double-click the
  strip to go back to the default size, which fills the pane's width with
  as many panels as fit across, each row as full as the next. Panels that
  no longer fit side by side wrap onto another row, so a model with many
  factors (forty wavelengths, say) gives several rows of panels within the
  pane rather than one row running off to the right; a long factor name
  under a panel wraps within the panel's width. The size is kept
  for each report while the application is open, and a saved figure uses it.

Add it from a model report's ⋯ Options menu. It is available for linear,
response-surface, mixture, generalized linear (population level for mixed
models), penalized, decision tree, random forest, boosted tree, partial
least squares, support vector machine and adaptive regression spline
models, for the model chosen by stepwise selection, for proportional
hazards (the hazard ratio, or survival at a chosen time) and for parametric
survival regression (a predicted percentile). Right-clicking the 3-D
profiler saves the surface at its current angle and settings.

![The Response Explorer for the Catalyst factorial sample, with one reference line mid-drag](../images/response-explorer.png)

## 3-D surface profiler

The 3-D surface profiler draws the fitted surface over two continuous factors,
with the observed points. Drag to rotate it. Other factors are held at their
current settings. Resize it with the handles under it and along its right
edge, as any other plot (see [Plots](plots.md#resizing)).

The current setting is marked on the surface with a slate-grey dot and a
dashed drop line, plus a crosshair on the floor: the same colour as the
Response Explorer's setting lines, not the orange of selected rows.

Both views can be saved as figures from their right-click menu (see
[Saving plots and results](exporting.md)). Saved figures use the same
colours.
