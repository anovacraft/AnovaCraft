# Explaining predictive models

Predictive models such as random forests, boosted trees, neural networks
and support vector machines predict well but have no coefficients to read.
Two kinds of explanation show what such a model has learned. Both are
available in every predictive model report: penalized regression, decision
trees, random forests, boosted trees, partial least squares, support vector
machines, adaptive regression splines, neural networks and Gaussian
processes. Turn them on from the report's **⋯ Options** menu:

- **Partial dependence with ICE curves**: one plot per predictor.
- **Centre the curves at the first value**: start every curve at zero
  (available when partial dependence is on).
- **Shapley values**: a summary table, a plot of every row's values, and
  one row's breakdown.
- **Explain the selected row**: break down the first selected row (select
  a row in the data or in any plot first).
- **Save Shapley values**: add one column per predictor to the table.

What is explained is the prediction the Response Explorer shows: the
predicted value of a continuous response, or the probability of the class
the Explorer shows for a categorical one. The choices are saved with the
report in a project, and scripts can turn them on with an `explain` member
in the report request (see [Scripting](../reference/scripting.md)).

The "Home heating energy (simulated)" sample (**File ▸ Sample data**) opens
with a boosted-tree model and a neural network of 400 homes' daily energy
use, with both explanations turned on.

## Partial dependence and ICE curves

For predictor *j*, the **partial dependence** at a value *g* is the average
prediction when every training row's *j* is set to *g* and its other
predictors keep their own values (Friedman 2001):

PD(g) = (1/n) Σᵢ f(g, the other predictors of row i).

The thick line is this average over a grid of 25 values spanning the
predictor's training range (or its distinct values when it has 25 or
fewer; each level of a categorical predictor). It answers "how does the
prediction change, on average, as this predictor changes?"

The thin lines are **individual conditional expectation (ICE) curves**
(Goldstein et al. 2015): each is one row's prediction as only that
predictor moves. Their average is the partial dependence. When they run
parallel, the predictor acts the same way in every row. When they fan out
or cross, its effect depends on other predictors (an interaction), which
the average alone hides. In the Home heating energy sample the curves for
outdoor temperature fan out: heating rises much faster in poorly insulated
homes. Up to 60 rows' curves are drawn; the points mark every row at its
own value and its own prediction, and they are linked to the data like any
other plot.

Centred curves subtract each curve's value at the first grid point, so all
start at zero and differences in their shape stand out.

The average uses the training rows (up to 500, spread evenly through
them). Partial dependence moves one predictor while the others stay put, so
where predictors are strongly correlated it also averages over
combinations that never occur in the data; read it together with the data.

![Partial dependence of energy use on outdoor temperature, with ICE curves](../images/partial-dependence.png)

## Shapley values

A **Shapley value** splits one row's prediction among the predictors
(Shapley 1953; Štrumbelj & Kononenko 2014; Lundberg & Lee 2017). The
values add up exactly:

prediction for the row = baseline + Σ Shapley values,

where the baseline is the average prediction. A positive value means the
predictor's value in that row pushed the prediction up; a negative value
pushed it down. Each value is the predictor's average contribution over
every order in which the predictors could be added to the model, which is
the only split with this additivity that treats equal contributors equally
and gives nothing to a predictor that makes no difference.

How they are computed depends on the model:

| Model | Method | Rows explained |
|---|---|---|
| Decision tree, random forest, boosted trees | Exact path-dependent TreeSHAP (Lundberg et al. 2020): a predictor not yet added is averaged over the tree's own training rows at each split | Every training row (up to 5,000) |
| Every other model, up to 8 predictors | Exact interventional values: all 2ᵖ subsets of the predictors, a predictor not yet added taking the values of 25 background training rows | Up to 200 training rows, spread evenly |
| Every other model, more than 8 predictors | The same values estimated from 8 pairs of random predictor orders (each order and its reverse), with Monte Carlo standard errors | Up to 200 training rows |

For a boosted classifier the values are on the model's score scale, the
log-odds of the class shown for two classes, since that is where the trees
add up. The summary's title says which scale applies.

The report adds three sections:

- **Shapley Value Summary**: each predictor's mean absolute Shapley value
  (a measure of its importance in the model's predictions), its share of
  the total and its mean value, largest first. Sampled values add the
  largest standard error of each predictor's values.
- **Shapley Values by Row**: every explained row's value for each predictor,
  one line of points per predictor (most influential at the top), stacked
  where they crowd. Marker shape and colour show whether the row's value of
  that predictor is in the lowest, middle or highest third of its values,
  so you can see, for example, that low temperatures give large positive
  values. Points are linked to the data: select some to find those rows.
- **Shapley Values for Row *n***: the chosen row's predictors from the
  largest effect to the smallest, with the running total from the baseline
  to the row's prediction. Choose the row with **Explain the selected row**.

![Shapley values of every row, by predictor](../images/shapley-values.png)

Interventional values (the model-agnostic ones) answer "what if this
predictor had taken a typical value instead?" and treat predictors as
independent; path-dependent tree values follow the splits the trees learned,
so correlated predictors share credit as the trees used them. Both are
exact for the quantity they define; they can differ when predictors are
correlated.

## References

- Friedman, J. H. (2001). Greedy function approximation: a gradient
  boosting machine. *Annals of Statistics* 29(5), 1189–1232.
- Goldstein, A., Kapelner, A., Bleich, J. and Pitkin, E. (2015). Peeking
  inside the black box: visualizing statistical learning with plots of
  individual conditional expectation. *Journal of Computational and
  Graphical Statistics* 24(1), 44–65.
- Shapley, L. S. (1953). A value for n-person games. In *Contributions to
  the Theory of Games* II, 307–317.
- Štrumbelj, E. and Kononenko, I. (2014). Explaining prediction models and
  individual predictions with feature contributions. *Knowledge and
  Information Systems* 41(3), 647–665.
- Lundberg, S. M. and Lee, S.-I. (2017). A unified approach to interpreting
  model predictions. *Advances in Neural Information Processing Systems* 30.
- Lundberg, S. M., Erion, G., Chen, H. et al. (2020). From local
  explanations to global understanding with explainable AI for trees.
  *Nature Machine Intelligence* 2, 56–67.
