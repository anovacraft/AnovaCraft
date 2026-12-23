# Changelog

## 1.0.0 (2026-12-23)

The first App Store release: AnovaCraft for iPhone, iPad and the Mac App
Store (one universal purchase), alongside the macOS and Windows downloads,
with a published study of its accuracy.

New platforms:

- AnovaCraft for iPhone, built with native iPhone controls on the same
  engine: every analysis, data editing, designed experiments, graphs,
  dashboards, scripts and notebooks, with its own Quick Guide and Reference
  Manual.
- AnovaCraft for iPad: the whole desktop app in a touch layout.
- A sandboxed Mac App Store build (Apple silicon, macOS 13 or later); the
  download from the Releases page stays universal.

Accuracy:

- Help ▸ Validation study: a paper on nearly 200,000 accuracy checks of
  every statistical routine against certified and independent references,
  run on Linux, macOS (Apple silicon and Intel) and Windows with none
  failing. Its harness and a black-box suite (`blackbox-validation/`) run
  from the source.

New in the app:

- Models: negative binomial, zero-inflated and hurdle, beta, Tweedie, Firth
  logistic, quantile and robust regression; lack-of-fit, Durbin–Watson and
  Breusch–Pagan tests; partial dependence, ICE and Shapley explanations of
  predictive models.
- Folded normal capability, empirical distribution plots, stem-and-leaf
  displays, stacked areas and margin histograms.
- Import of Parquet, Stata (`.dta`) and SAS transport (`.xpt`) files.
- AI agents: Settings ▸ AI agents lets assistants that speak the Model
  Context Protocol open data, run analyses and read reports; Shortcuts and
  Siri actions in the iPad and Mac App Store versions.
- Help ▸ Ask the manual answers questions from the Quick Guide and Reference
  Manual.
- One short menu row on every platform (File, Edit, Data, Analyze, Design,
  Visualize, Scripts, Help), with the analysis menus under Analyze; the
  sidebar shrinks to 100 pt and remembers its width; data grids, results
  and reports can open in a window of their own (Open in window).
- Graph canvas: opens on a blank plot to drop columns on, summaries drawn on
  top with their numbers, stacked panels aligned, and columns dragged off a
  shelf to remove them.
- Auto-recovery writes a copy seconds after each change, recognises a crash
  as soon as the app reopens, and keeps the Script window's text and the
  window layout.
- Report tables can mark significant p-values (Settings).
- An open report's ⋯ Options, Export… and × sit on a row above its title,
  so the title has the pane's whole width; report titles are a little
  smaller.
- The sidebar's notes box starts taller and is dragged taller or shorter
  from the grip at its top edge (the height is remembered).
- Optional Developer ID signing and notarization of the macOS download.

Fixes:

- Turning a 3-D scatter, surface or surface profiler by dragging no longer
  makes the report page jump.
- Seven rounds of fixes from a review of the whole code: results that were
  wrong at extreme units, near-constant data or edge cases (life and
  detection-limit fits, pooled tests after imputation, cross-correlation of
  unequally spaced signals, the PCA chart's SPE limit, the contingency-table
  Bayes factor, numbers with thousands separators in some files, and more)
  now match their definitions or say why no answer exists; inputs that hung
  or crashed the app now finish or stop with a message; large inputs are
  much faster.

From the November 2026 bug checks:

- Gamma quantiles at very small probabilities (shapes of about 1.3 to 5)
  were wildly wrong, for example in the Distribution calculator and in
  quantile plots of very large samples.
- Removing rows from a dialog (such as Remove duplicates) or a script while
  a report with plots was open could crash the app.
- An image plot of a grid larger than the graphics card's largest picture
  crashed the app; it is now averaged down to fit.
- Monitoring limits of counts in the hundreds of thousands or more took
  minutes, and were wrong above ten million.
- The Bayesian comparison of two rates is immediate for any number of
  events.
- Model reports say when continuous predictors are centered in higher-order
  terms; mixed models show a variance component at zero, or with no usable
  upper limit, as such; power for proportions and rates names the test it
  is calculated for; the Fisher row of two proportions names its interval.
- File ▸ Open recent tells files with the same name apart; dialogs that
  must be answered no longer show a close button that does nothing; on
  Windows the window's resize bands are thinner, clear of scroll bars and
  the Close button.

## 0.1.0 (first public release)

The first public release of AnovaCraft: a desktop application for
statistical analysis, design of experiments and predictive modelling, with
linked brushing across every plot and data view.

- Analyses under Describe, Compare, Model, Multivariate, Design, Quality,
  Reliability, Series and Signals, and Visualize; [FEATURES.md](FEATURES.md)
  lists them all.
- Sample data for every analysis (File ▸ Open sample data).
- Projects (`.acraft`) that reopen every report exactly; import of CSV, TSV,
  JSON and spreadsheet workbooks; export to CSV, TSV, JSON and `.xlsx`.
- Rhai scripting, formula columns, recorded actions and the headless
  `anovacraft-run` runner.
- Quick Guide and Reference Manual built into the app (Help menu).
- Accuracy checked against the NIST Statistical Reference Datasets and other
  independent references ([docs/validation.md](docs/validation.md)).

Downloads: a universal macOS app (Apple silicon and Intel, macOS 11 or
later) and a 64-bit Windows app. Neither is code-signed yet; see
[README.md](README.md#installing) for how to open them the first time.
