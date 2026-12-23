# Describe

Summaries of one column or a few: distributions, relationships between two columns, correlations, tables of counts, areas under curves and a distribution calculator.

Each entry gives what the analysis does, samples that come with a report of it (in **Sample data**), and its form's fields in the order the form shows them. Fields under a heading such as *Options* sit in a group of their own further down the form; a field shown only for some choices says when it appears. Anything the form leaves out takes the same default as the desktop app's dialog.

## Distribution

One column: summary statistics, quantiles, histogram, normal fit, normality tests, tolerance intervals, outlier tests.

*In the samples:* Michelson light speed (NIST), Clinic wait times (simulated), Customer survey (simulated).

- **Column**: a column (any), required.

*Censored values:*

- **Censored when nonzero**: a column (continuous or ordinal).
- **A flagged value is**: one of Below the value (non-detect) (the default), Above the value; shown when **Censored when nonzero** is filled in.
- **Upper end**: a column (continuous or ordinal); shown when **Censored when nonzero** is left empty.

*Options:*

- **Quantile definition**: one of Type 8, median-unbiased (the default), Type 9, unbiased for normal data, Type 7, linear, Type 6, p(n + 1), Type 5, midpoint knots, Type 4, linear empirical CDF, Type 3, nearest even order statistic, Type 2, inverse CDF averaged, Type 1, inverse empirical CDF.

## Identify distribution

Fit up to fourteen distributions (with thresholds) and rank them by Anderson–Darling and AICc.

*In the samples:* Seal strength (simulated).

- **Column**: a column (continuous), required.
- **Distributions**: any of Normal, Lognormal, Lognormal with threshold, Exponential, Exponential with threshold, Weibull, Weibull with threshold, Gamma, Gamma with threshold, Logistic, Log-logistic, Log-logistic with threshold, Smallest extreme value, Largest extreme value (Normal, Lognormal, Lognormal with threshold, Exponential, Exponential with threshold, Weibull, Weibull with threshold, Gamma, Gamma with threshold, Logistic, Log-logistic, Log-logistic with threshold, Smallest extreme value, Largest extreme value at the start).

*Options:*

- **Johnson and Box–Cox transformations**: a switch, on at the start.
- **Quantile plots of the best fits**: a whole number from 0 to 14, starting at 4.

## Bivariate

Two columns: scatter with fit, one-way comparison, contingency table or logistic fit, by the columns' levels.

*In the samples:* Plant growth (simulated), Clinic wait times (simulated).

- **X**: a column (any), required.
- **Y**: a column (any), required.

*Options:*

- **All-pairs comparisons**: one of Tukey–Kramer (the default), Games–Howell, Holm-adjusted t, Bonferroni t, Šidák t, Holm–Šidák t, Fisher LSD (unadjusted), Newman–Keuls, Tamhane T2, Dunnett T3, None.

## Correlations

Pearson, Spearman and partial correlation matrices with tests and a scatterplot matrix.

*In the samples:* Flower measurements (simulated), Course evaluation (simulated).

- **Columns**: 2 or more columns (continuous or ordinal), required.
- **Rows with a missing value**: one of Pairwise (the default), Listwise.

*Options:*

- **Confidence level**: a number from 0.5 to 0.999, starting at 0.95.
- **Spearman's rank correlations**: a switch, off at the start.
- **Partial correlations**: a switch, on at the start.
- **Covariance matrix**: a switch, off at the start.

## Multi-way table

Counts, percentages and statistics of continuous columns by classification columns.

*In the samples:* Multi-centre trial (invented).

- **Rows**: one or more columns (any).
- **Columns**: one or more columns (any).
- **In each cell**: any of Count, Row %, Column %, Total % (Count at the start).
- **Continuous columns**: one or more columns (continuous or ordinal).
- **Of each continuous column**: any of N, Mean, SD, Median, Min, Max, Sum (Mean at the start).
- **Totals**: a switch, on at the start.
- **Subtotals of outer levels**: a switch, off at the start.

*Options:*

- **Frequency column**: a column (continuous or ordinal).

## Multiple response

Check-all-that-apply items: frequencies, cross-tab by a group, tests.

*In the samples:* Visitor survey (simulated).

- **Answer column (lists)**: a column (any).
- **Items separated by**: text, starting as “;”; shown when **Answer column (lists)** is filled in.
- **Item columns**: one or more columns (any); shown when **Answer column (lists)** is left empty.
- **Cross-tab by**: a column (any).
- **Order items**: one of Most picked first (the default), As found.

## Area under a curve

Area under x–y curves with baselines and peaks.

*In the samples:* Plasma concentration (simulated).

- **X (time, dose)**: a column (continuous or ordinal), required.
- **Response**: a column (continuous or ordinal), required.
- **One curve per**: a column (any).
- **Baseline: mean of the first points**: a whole number from 1 to 1000, left empty at the start.
- **Baseline value**: a number, starting at 0; shown when **Baseline: mean of the first points** is left empty.

*Options:*

- **Confidence level**: a number from 0.5 to 0.999, starting at 0.95.
- **Smallest peak listed (share of tallest)**: a number from 0 to 1, starting at 0.

## Pharmacokinetic parameters

Non-compartmental pharmacokinetics: Cmax, Tmax, AUC, half-life, clearance.

*In the samples:* PK profiles (invented).

- **Subject**: a column (any), required.
- **Time**: a column (continuous or ordinal), required.
- **Concentration**: a column (continuous or ordinal), required.
- **Treatment or period**: a column (any).
- **Dose (same for all)**: a number, left empty at the start.
- **Dose column**: a column (continuous or ordinal); shown when **Dose (same for all)** is left empty.
- **Administration**: one of Extravascular (the default), IV bolus, IV infusion.
- **Infusion duration**: a number from 0 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Administration** is *IV infusion*.

*Options:*

- **Area rule**: one of Linear up, log down (the default), Linear trapezoid.
- **Terminal phase**: one of Best fit (the default), Last points, Time range.
- **Points**: a whole number from 3 to 50, starting at 3; shown when **Terminal phase** is *Last points*.
- **From and to times**: numbers, separated by commas or spaces; shown when **Terminal phase** is *Time range*.

## Distribution calculator

Probabilities and quantiles of a chosen distribution.

- **Distribution**: one of Normal (the default), Lognormal, Exponential, Gamma, Weibull, Logistic, Log-logistic, Smallest extreme value, Largest extreme value, Uniform, Triangular, Beta, Student's t, Chi-square, F, Noncentral t, Noncentral chi-square, Noncentral F, Studentized range, Binomial, Poisson, Hypergeometric.
- **Mean μ**: a number, starting at 0; shown when **Distribution** is *Normal*.
- **Standard deviation σ**: a number, starting at 1; shown when **Distribution** is *Normal*.
- **Location μ (log scale)**: a number, starting at 0; shown when **Distribution** is *Lognormal* or is *Log-logistic*.
- **Location μ**: a number, starting at 0; shown when **Distribution** is *Logistic* or is *Smallest extreme value* or is *Largest extreme value*.
- **Scale σ (log scale)**: a number, starting at 1; shown when **Distribution** is *Lognormal*.
- **Scale σ (log scale)**: a number, starting at 0.5; shown when **Distribution** is *Log-logistic*.
- **Scale σ**: a number, starting at 1; shown when **Distribution** is *Logistic* or is *Smallest extreme value* or is *Largest extreme value*.
- **Mean θ**: a number, starting at 1; shown when **Distribution** is *Exponential*.
- **Shape k**: a number, starting at 2; shown when **Distribution** is *Gamma*.
- **Scale θ**: a number, starting at 1; shown when **Distribution** is *Gamma*.
- **Shape β**: a number, starting at 2; shown when **Distribution** is *Weibull*.
- **Scale α**: a number, starting at 1; shown when **Distribution** is *Weibull*.
- **Threshold γ**: a number, starting at 0; shown when **Distribution** is *Lognormal* or is *Exponential* or is *Gamma* or is *Weibull* or is *Log-logistic*.
- **Lower a**: a number, starting at 0; shown when **Distribution** is *Uniform* or is *Triangular*.
- **Mode c**: a number, starting at 0.5; shown when **Distribution** is *Triangular*.
- **Upper b**: a number, starting at 1; shown when **Distribution** is *Uniform* or is *Triangular*.
- **Shape a**: a number, starting at 2; shown when **Distribution** is *Beta*.
- **Shape b**: a number, starting at 3; shown when **Distribution** is *Beta*.
- **Degrees of freedom ν**: a number, starting at 5; shown when **Distribution** is *Student's t* or is *Chi-square*.
- **Degrees of freedom ν**: a number, starting at 10; shown when **Distribution** is *Noncentral t*.
- **Degrees of freedom ν**: a number, starting at 4; shown when **Distribution** is *Noncentral chi-square*.
- **Numerator DF ν₁**: a number, starting at 3; shown when **Distribution** is *F* or is *Noncentral F*.
- **Denominator DF ν₂**: a number, starting at 20; shown when **Distribution** is *F* or is *Noncentral F*.
- **Noncentrality δ**: a number, starting at 1; shown when **Distribution** is *Noncentral t*.
- **Noncentrality λ**: a number, starting at 2; shown when **Distribution** is *Noncentral chi-square* or is *Noncentral F*.
- **Number of means k**: a whole number of at least 0, starting at 3; shown when **Distribution** is *Studentized range*.
- **Degrees of freedom ν**: a number, starting at 20; shown when **Distribution** is *Studentized range*.
- **Trials n**: a whole number of at least 0, starting at 10; shown when **Distribution** is *Binomial*.
- **Probability p**: a number, starting at 0.5; shown when **Distribution** is *Binomial*.
- **Mean m**: a number, starting at 3; shown when **Distribution** is *Poisson*.
- **Population N**: a whole number of at least 0, starting at 50; shown when **Distribution** is *Hypergeometric*.
- **Successes in population K**: a whole number of at least 0, starting at 10; shown when **Distribution** is *Hypergeometric*.
- **Draws n**: a whole number of at least 0, starting at 8; shown when **Distribution** is *Hypergeometric*.
- **Probability of**: one of X ≤ a (the default), X ≥ a, a ≤ X ≤ b, X \< a or X \> b.
- **a**: a number, left empty at the start.
- **b**: a number, left empty at the start; shown when **Probability of** is *a ≤ X ≤ b* or is *X \< a or X \> b*.
- **Quantile at probability p**: a number from 0.0001 to 0.9999, starting at 0.05.

## Goodness of fit for counts

Chi-square goodness of fit to given proportions or a Poisson distribution.

*In the samples:* Horse-kick deaths (von Bortkiewicz 1898).

- **Test**: one of Categories in given proportions (the default), Counts from a Poisson.
- **Categories**: a column (any), required; shown when **Test** is *Categories in given proportions*.
- **Counts**: a column (continuous or ordinal), required; shown when **Test** is *Counts from a Poisson*.
- **Frequency column**: a column (continuous or ordinal).
- **Proportions (equal when empty)**: a list of rows, each with Level, Proportion; shown when **Test** is *Categories in given proportions*.

*Options:*

- **Pool cells until each expects at least**: a number from 0 to 50, starting at 5; shown when **Test** is *Counts from a Poisson*.
