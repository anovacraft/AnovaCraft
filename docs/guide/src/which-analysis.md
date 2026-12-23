# Which analysis do I need?

Start from your question. Each answer names the menu item to use; the
[Menus](menus/file.md) pages say more about each one.

## "What do my numbers look like?"

- One column of measurements: **Describe ▸ Distribution…** (average,
  spread, a histogram, and whether it looks bell-shaped).
- Two columns against each other: **Describe ▸ Bivariate…** (a scatter
  plot and the correlation).
- Counts of categories: **Describe ▸ Multi-way table…**.
- Any picture you like: **Visualize ▸ Graph canvas…**.

## "Is there a difference?"

- One group against a target value: **Compare ▸ One sample vs a value…**.
- Two or more groups (for example, three suppliers): **Compare ▸ Two or
  more groups…**.
- The same things measured twice (before and after): **Compare ▸ Paired or
  repeated measures…**.
- Percentages (pass rates, yes/no answers): **Compare ▸ Proportions…**.
- How many people or samples you need: **Compare ▸ Power and sample
  size…**.
- How likely a difference is, as a probability rather than a p-value, or
  evidence that there is *no* difference: the **Bayesian** submenu under
  **Compare**.

## "What drives the result?"

- A measurement explained by one or more other columns: **Model ▸ Linear models ▸ Linear
  model…**.
- A yes/no outcome, or a count: **Model ▸ Generalized, nonlinear and mixed ▸ Generalized linear model…**.
- Many possible predictors and you want the useful ones: **Model ▸ Linear models ▸
  Stepwise selection…** or **Model ▸ Penalized regression…**.
- Prediction is what matters, not explanation: the decision tree, forest
  and boosting items under **Model**. To see afterwards what such a model
  learned, turn on partial dependence or Shapley values in its report's
  **⋯ Options** menu.
- A curve that bends or levels off (growth, decay, a dose–response curve):
  **Model ▸ Generalized, nonlinear and mixed ▸ Nonlinear regression…**, or **Model ▸ Generalized, nonlinear and mixed ▸ Curve templates…** for a
  laboratory assay such as an immunoassay standard curve or enzyme
  kinetics.

## "Some of my values are missing"

- Fill the gaps with estimates, or make several filled-in copies so that
  later results allow for the uncertainty: **Data ▸ Impute missing
  values…**.

## "How do many columns relate?"

- Which columns move together: **Multivariate ▸ Relationships ▸ Correlations…**.
- Boil many columns down to a few: **Multivariate ▸ Reduce dimensions ▸ Principal
  components…**.
- Find natural groups of rows: the clustering items under **Multivariate**.

## "What are people saying?"

- The words and themes in a column of comments: **Multivariate ▸ Text ▸ Text
  exploration…** or **Multivariate ▸ Text ▸ Topic model…**.
- Whether the comments are positive or negative: **Multivariate ▸ Text ▸
  Sentiment scores…**.

## "How should I run my experiment?"

Use the **Design** menu. It makes a new table listing the runs to do. You
do not need any data to start. After the experiment, fill in the results
and analyse them, usually with **Model ▸ Linear models ▸ Linear model…** or **Model ▸ Linear models ▸
Response surface (second-order model)…**.

## "Is my process stable and capable?"

- Watch a process over time: **Quality ▸ Control charts ▸ Control chart…**.
- Does it meet its specification limits: **Quality ▸ Process capability ▸ Process
  capability…**.
- Can we trust our measuring device: the gauge study items under
  **Quality**.

## "How long until it fails?"

- Time until an event, with some units still running: **Reliability ▸ Life data ▸
  Survival curves…**.
- Fit a life distribution (such as Weibull): **Reliability ▸ Life data ▸ Life
  distributions…**.

## "What happens next month?"

Use the **Series and Signals** menu: describe the series, then forecast it.
