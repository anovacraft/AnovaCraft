# Model

Explaining or predicting one column (the *response*) from others (the
*predictors* or *factors*). A model is an equation; the report says how
well it fits, which predictors matter, and lets you try "what if"
settings. Tap **New analysis ▸ Model**; the analyses are listed under the
headings below.

## Linear models

**Linear model** is the workhorse. It explains a measurement from one or
more other columns, which can be measurements or categories, and from
their combinations. The report gives the equation, how much of the
variation it explains (R²), which predictors matter, a plot of the fit,
and a Response Explorer where you drag each factor's setting and watch the
prediction change. *Try it:* sample *Longley economy*.

**Stepwise selection** chooses which of many candidate predictors to keep,
adding or dropping one at a time. *Try it:* sample *Hald cement*.

**Best subsets** fits every combination of the candidate predictors and
lists the best model of each size. *Try it:* sample *Hald cement*.

**Regression model** covers the regressions a linear model cannot: counts
that vary a lot or have extra zeros, proportions between 0 and 1, amounts
that are often exactly zero, rare yes/no outcomes, quantiles such as the
median instead of the mean, and fits that ignore gross outliers.
*Try it:* samples *Food spending* (quantiles) and *Sensor calibration*
(robust).

## Generalized, nonlinear and mixed

**Generalized linear model** handles yes/no outcomes (logistic
regression), counts (Poisson regression) and positive skewed
measurements. *Try it:* sample *Customer churn*.

**Ordinal logistic regression** and **Nominal logistic regression**
predict a category: ordered (small, medium, large) or not.

**Nonlinear regression** fits a curve of a chosen shape, such as growth
or decay, or a formula of your own. Its form starts with **Curve
templates** for laboratory assays, binding and kinetics.

**Dose–response (probit)** finds the dose that affects a given share of
subjects, with its limits.

**Mixed model** handles grouped data, such as several measurements on
each patient or batch, by treating the groups as random.

**Treatment effects** estimates the effect of a treatment from
observational data, balancing the groups by propensity scores. *Try it:*
sample *Cardiac rehabilitation*.

## Method comparison and stability

**Method comparison** checks whether two measuring methods agree.
*Try it:* sample *Glucose methods*.

**Shelf life** finds how long a product stays within its limits.
*Try it:* sample *Tablet stability*.

## Predictive models

These aim to predict well rather than to explain. Each holds back some
rows to check its predictions honestly.

- **Penalized regression** (lasso, ridge, elastic net) shrinks or drops
  weak predictors. *Try it:* sample *Longley economy*.
- **Decision tree**, **Random forest** and **Boosted trees** split the
  data by its predictors, one tree or many. *Try it:* sample *Loan
  applications*.
- **Partial least squares** predicts from many correlated columns, such
  as spectra. *Try it:* sample *Fuel spectra*.
- **Support vector machine**, **Adaptive regression splines**, **Neural
  network** and **Gaussian process** are further kinds of predictive
  model. *Try it:* samples *Pump sensors*, *Polymer batches* and
  *Reaction yield (simulated)*.

To see what a predictive model learned, turn on **Partial dependence with
ICE curves** or **Shapley values** in its report's ⋯ menu.

## Compare and optimize

**Compare models** puts the fit measures of saved prediction columns side
by side. **Model search** fits every suitable predictive model and ranks
them. *Try it:* samples *Loan applications* and *Polymer batches*.

**Several responses** models several responses at once (with the same
terms for all, or each response's own terms chosen stepwise), finds the
factor settings that balance all your goals, and simulates how variation
in the settings spreads to the results. *Try it:* sample *Coating
formulation*.

## Bayesian

**Bayesian estimation**, **Bayes factor tests**, **Bayesian linear model
or ANOVA** and **Bayesian regression or hierarchical model** answer the
same questions as their ordinary versions as probabilities: how likely
the effect is to be above zero, or how strongly the data favour no
effect. *Try it:* samples *Stroop reaction times* and *Eight schools*.
