# Model

Models that explain or predict one column from others: linear, generalized, nonlinear and mixed models, predictive models with validation, model comparison and search, and Bayesian models.

Each entry gives what the analysis does, samples that come with a report of it (in **Sample data**), and its form's fields in the order the form shows them. Fields under a heading such as *Options* sit in a group of their own further down the form; a field shown only for some choices says when it appears. Anything the form leaves out takes the same default as the desktop app's dialog.

## Linear models

### Linear model

Least-squares regression, ANOVA and ANCOVA with effect tests, diagnostics and the response explorer.

*In the samples:* Longley economy (NIST), Norris calibration (NIST), Plant growth (simulated).

- **Response**: a column (continuous), required.
- **Predictors**: one or more columns (any), required.
- **Effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).

*More options:*

- **Shape**: for each column of **Predictors**, one of Straight line, Natural spline, 3 knots, Natural spline, 4 knots, Natural spline, 5 knots, Linear B-spline, 3 knots, Quadratic B-spline, 3 knots, Cubic B-spline, 3 knots.

### Stepwise selection

Stepwise selection of model terms (p-value, AIC or BIC) with heredity.

*In the samples:* Hald cement (1932).

- **Response**: a column (continuous), required.
- **Predictors**: one or more columns (any), required.
- **Candidate effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).
- **Direction**: one of Mixed (the default), Forward, Backward.
- **Criterion**: one of p-value (the default), AIC, BIC.
- **p to enter**: a number from 0 to 1, starting at 0.15; shown when **Criterion** is *p-value*.
- **p to remove**: a number from 0 to 1, starting at 0.15; shown when **Criterion** is *p-value*.

*More options:*

- **Heredity**: one of Strong (the default), Weak, None.

### Best subsets

Best models of each size by R², adjusted R², Cp, AICc or BIC.

*In the samples:* Hald cement (1932).

- **Response**: a column (continuous), required.
- **Predictors**: one or more columns (any), required.
- **Candidate effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).
- **Best model by**: one of BIC (the default), AICc, Mallows' Cp, Adjusted R², R².

*More options:*

- **Effects in every model**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).
- **Heredity**: one of Strong (the default), Weak, None.
- **Models kept per size**: a whole number of at least 1, starting at 3.
- **Largest model**: a whole number of at least 1, left empty at the start.

### Regression model

Negative binomial, zero-inflated, hurdle, beta, Tweedie, Firth, quantile and robust regression.

*In the samples:* Doctor visits (simulated), Fishing trips (simulated), School pass rates (simulated).

- **Model**: one of Negative binomial (the default), Zero-inflated Poisson, Zero-inflated negative binomial, Hurdle Poisson, Hurdle negative binomial, Beta, Tweedie, Firth logistic, Quantile, Robust (Huber), Robust (bisquare).
- **Response**: a column (any), required.
- **Event**: a level of **Response**; shown when **Model** is *Firth logistic*.
- **Predictors**: one or more columns (any), required.
- **Effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).
- **Predictors of the zeros**: one or more columns (any); shown when **Model** is *Zero-inflated Poisson* or is *Zero-inflated negative binomial* or is *Hurdle Poisson* or is *Hurdle negative binomial*.
- **Link**: one of Logit (the default), Probit, Complementary log-log; shown when **Model** is *Beta*.
- **Predictors of the precision**: one or more columns (any); shown when **Model** is *Beta*.
- **Variance power**: one of 1.5 (the default), Estimate, or *Fixed at* with a number from 1.01 to 1.99, starting at 1.5 typed; shown when **Model** is *Tweedie*.
- **Quantiles**: numbers, separated by commas or spaces; shown when **Model** is *Quantile*.
- **Tuning constant**: one of Default (the default), or *Custom* with a number from 0.5 to 10, starting at 1.345 typed; shown when **Model** is *Robust (Huber)* or is *Robust (bisquare)*.

*More options:*

- **Confidence**: one of 95% (the default), 90%, 99%.

## Generalized, nonlinear and mixed

### Generalized linear model

Logistic, Poisson, gamma and other generalized linear models.

*In the samples:* Customer churn (simulated).

- **Response distribution**: one of Binomial (yes/no) (the default), Poisson (counts), Normal, Gamma (positive, skewed).
- **Response**: a column (any), required.
- **Event**: a level of **Response**; shown when **Response distribution** is *Binomial (yes/no)*.
- **Predictors**: one or more columns (any), required.
- **Effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).

*More options:*

- **Link**: one of Logit (the default), Probit, Complementary log-log; shown when **Response distribution** is *Binomial (yes/no)*.
- **Link**: one of Log (the default), Identity; shown when **Response distribution** is *Poisson (counts)*.
- **Link**: one of Identity (the default), Log, Inverse; shown when **Response distribution** is *Normal*.
- **Link**: one of Inverse (the default), Log, Identity; shown when **Response distribution** is *Gamma (positive, skewed)*.
- **Shape**: for each column of **Predictors**, one of Straight line, Natural spline, 3 knots, Natural spline, 4 knots, Natural spline, 5 knots, Linear B-spline, 3 knots, Quadratic B-spline, 3 knots, Cubic B-spline, 3 knots.
- **Compare within slices**: one of Off (the default), Tukey, Holm, Bonferroni, Tests only.
- **Compare slopes**: one of Off (the default), Tukey, Holm, Bonferroni, Tests only.

### Ordinal logistic regression

Proportional-odds model for an ordered response.

*In the samples:* Service ratings (simulated).

- **Response**: a column (nominal or ordinal), required.
- **Categories, lowest first**: levels of **Response**.
- **Predictors**: one or more columns (any), required.
- **Effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).

### Nominal logistic regression

Multinomial logistic model for an unordered response.

*In the samples:* Commute modes (simulated).

- **Response**: a column (nominal or ordinal), required.
- **Reference category**: a level of **Response**.
- **Predictors**: one or more columns (any), required.
- **Effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).

### Nonlinear regression

Nonlinear least squares: built-in curves or formulas, robust fits, curve comparison.

*In the samples:* Seedling growth (simulated), Compound potency (simulated), Assay standard curve (simulated).

- **Response**: a column (continuous), required.
- **Curve**: one of Logistic (3 parameters) (the default), Logistic (4 parameters), Logistic (5 parameters), Dose–response, log dose, Dose–response, Exponential, Exponential to an asymptote, Two exponentials, Gompertz, Weibull growth, Beta growth, Michaelis–Menten, Power, Rational, Straight line, Segmented line, Gaussian peak, Lorentzian peak, Formula.
- **X**: a column (continuous), required; shown when **Curve** is *Logistic (3 parameters)* or is *Logistic (4 parameters)* or is *Logistic (5 parameters)* or is *Dose–response, log dose* or is *Dose–response* or is *Exponential* or is *Exponential to an asymptote* or is *Two exponentials* or is *Gompertz* or is *Weibull growth* or is *Beta growth* or is *Michaelis–Menten* or is *Power* or is *Rational* or is *Straight line* or is *Segmented line* or is *Gaussian peak* or is *Lorentzian peak*.
- **Formula**: text; shown when **Curve** is *Formula*.
- **Data sets**: a column (any).

*More options:*

- **Parameters**: a list of rows, each with Name, Start, Lower bound, Upper bound, Shared across data sets.
- **Weighting**: one of Equal (the default), 1 / Y², 1 / Y.
- **Fit**: one of Least squares (the default), Robust, Remove outliers.
- **Outlier Q**: a number from 0.0001 to 0.5, starting at 0.01; shown when **Fit** is *Remove outliers*.
- **Compare with**: one of None (the default), Logistic (3 parameters), Logistic (4 parameters), Logistic (5 parameters), Dose–response, log dose, Dose–response, Exponential, Exponential to an asymptote, Two exponentials, Gompertz, Weibull growth, Beta growth, Michaelis–Menten, Power, Rational, Straight line, Segmented line, Gaussian peak, Lorentzian peak; shown when **Curve** is *Logistic (3 parameters)* or is *Logistic (4 parameters)* or is *Logistic (5 parameters)* or is *Dose–response, log dose* or is *Dose–response* or is *Exponential* or is *Exponential to an asymptote* or is *Two exponentials* or is *Gompertz* or is *Weibull growth* or is *Beta growth* or is *Michaelis–Menten* or is *Power* or is *Rational* or is *Straight line* or is *Segmented line* or is *Gaussian peak* or is *Lorentzian peak*.
- **Profile likelihood intervals**: a switch, on at the start.
- **Maximum iterations**: a whole number of at least 1, starting at 200.
- **Confidence**: one of 95% (the default), 90%, 99%.

### Dose–response (probit)

Probit or logit dose–response with effective doses and fiducial limits.

*In the samples:* Rotenone (Martin 1942).

- **Dose**: a column (continuous), required.
- **Number responding**: a column (continuous), required.
- **Number of subjects**: a column (continuous).
- **Link**: one of Probit (the default), Logit, Complementary log-log.
- **Dose scale**: one of log₁₀ (the default), ln, Linear.
- **Effective dose probabilities**: numbers, separated by commas or spaces.

*More options:*

- **Fiducial level**: one of 95% (the default), 90%, 99%.
- **Heterogeneity test level**: a number from 0.001 to 0.5, starting at 0.05.

### Mixed model

Linear and generalized linear mixed models with random effects.

*In the samples:* Plant growth (simulated), Wine bitterness (Randall 1989).

- **Response distribution**: one of Normal (the default), Binomial, Poisson, Gamma, Negative binomial, Ordinal.
- **Response**: a column (any), required.
- **Trials**: a column (continuous); shown when **Response distribution** is *Binomial*.
- **Categories, lowest first**: levels of **Response**; shown when **Response distribution** is *Ordinal*.
- **Fixed effects**: one or more columns (any).
- **Effects**: the model's effects, built from **Fixed effects** (their main effects when left alone; see [Effects](forms.md#effects)).
- **Random effects**: a list of rows, each with Grouping, Nested in, Intercept, Slopes, Correlated.

*More options:*

- **REML**: a switch, on at the start; shown when **Response distribution** is *Normal*.
- **Estimation**: one of Laplace (the default), or *Quadrature points* with a whole number of at least 2, starting at 7 typed; shown when **Response distribution** is *Binomial* or is *Poisson* or is *Gamma* or is *Negative binomial* or is *Ordinal*.
- **Offset**: a column (continuous); shown when **Response distribution** is *Binomial* or is *Poisson* or is *Gamma* or is *Negative binomial*.
- **Frequency**: a column (continuous).
- **Weight**: a column (continuous); shown when **Response distribution** is *Normal* or is *Poisson* or is *Gamma* or is *Negative binomial* or is *Ordinal*.
- **Residual variance differs by**: a column (nominal or ordinal); shown when **Response distribution** is *Normal*.
- **Denominator df**: one of Satterthwaite (the default), Between–within; shown when **Response distribution** is *Normal*.
- **Robust standard errors**: a switch, off at the start; shown when **Response distribution** is *Normal*.
- **Compare within slices**: one of Off (the default), Tukey, Holm, Bonferroni, Tests only.
- **Compare slopes**: one of Off (the default), Tukey, Holm, Bonferroni, Tests only.

### Treatment effects

Propensity-score weighting, matching and doubly robust treatment effects.

*In the samples:* Cardiac rehabilitation (invented).

- **Treatment**: a column (any), required.
- **Treated value**: a level of **Treatment**.
- **Outcome**: a column (any), required.
- **Outcome kind**: one of Continuous (the default), Binary (0/1), Count.
- **Covariates**: one or more columns (any), required.
- **Method**: one of Weighting (the default), Doubly robust, Matching.
- **Effect**: one of Average effect (ATE) (the default), Effect on the treated (ATT).

*More options:*

- **Matches per row**: a whole number of at least 1, starting at 1; shown when **Method** is *Matching*.
- **Match with replacement**: a switch, off at the start; shown when **Method** is *Matching*.
- **Caliper (SD)**: one of 0.2 (the default), None, or *Other* with a number of at least 0, starting at 0.2 typed; shown when **Method** is *Matching*.
- **Stabilized weights**: a switch, on at the start; shown when **Method** is *Weighting* or is *Doubly robust*.
- **Trim scores below**: a number from 0 to 0.49, starting at 0.
- **Intervals**: one of Sandwich (the default), Bootstrap.
- **Bootstrap samples**: a whole number of at least 10, starting at 500; shown when **Intervals** is *Bootstrap*.
- **Seed**: a whole number of at least 0, starting at 1; shown when **Intervals** is *Bootstrap*.
- **Confidence**: one of 95% (the default), 90%, 99%.
- **Subgroups**: one or more columns (any).

## Method comparison and stability

### Method comparison

Deming and Passing–Bablok regression for method comparison.

*In the samples:* Glucose methods (simulated).

- **Comparison method (X)**: a column (continuous), required.
- **Test method (Y)**: a column (continuous), required.
- **Deming**: a switch, on at the start.
- **Passing–Bablok**: a switch, on at the start.
- **Error-variance ratio Y : X**: a number of at least 0, starting at 1; shown when **Deming** is on.
- **Confidence**: one of 95% (the default), 90%, 99%.

### Shelf life

Stability shelf life by ICH Q1E pooling of batches.

*In the samples:* Tablet stability (simulated), Capsule stability, six lots (simulated).

- **Time**: a column (continuous), required.
- **Response**: a column (continuous), required.
- **Batch**: a column (any).
- **Batches are**: one of Fixed (ICH Q1E pooling) (the default), A random sample of batches; shown when **Batch** is filled in.
- **Bound for**: one of A future batch (the default), The mean of all batches; shown when **Batches are** is *A random sample of batches*.
- **Time unit**: one of Months (the default), Weeks, Days, Years, Not stated.
- **Lower limit**: a number, left empty at the start.
- **Upper limit**: a number, left empty at the start.

*More options:*

- **Longest time searched**: a number, left empty at the start.
- **Poolability test level**: a number from 0.01 to 0.5, starting at 0.25.
- **Confidence**: one of 95% (the default), 90%, 99%.

## Predictive models

### Penalized regression

Lasso, ridge and elastic net with cross-validated penalty.

*In the samples:* Longley economy (NIST), Customer churn (simulated).

- **Response**: a column (any), required.
- **Predictors**: one or more columns (any), required.
- **Penalty**: one of Lasso (the default), Ridge, or *Elastic net α* with a number from 0 to 1, starting at 0.5 typed.

*More options:*

- **Folds**: a whole number of at least 2, starting at 10.
- **Seed**: a whole number of at least 0, starting at 1.

### Decision tree

Classification and regression trees with pruning.

*In the samples:* Loan applications (simulated).

- **Response**: a column (any), required.
- **Predictors**: one or more columns (any), required.
- **Validation**: one of Hold back random rows (the default), K-fold cross-validation, Roles from a column, None (all rows train).
- **Validation share**: a number from 0 to 0.8, starting at 0.25; shown when **Validation** is *Hold back random rows*.
- **Test share**: a number from 0 to 0.8, starting at 0; shown when **Validation** is *Hold back random rows*.
- **Folds**: a whole number from 2 to 50, starting at 10; shown when **Validation** is *K-fold cross-validation*.
- **Role column**: a column (any), required; shown when **Validation** is *Roles from a column*.

*Validation rows:*

- **Seed**: a whole number of at least 0, starting at 1; shown when **Validation** is *Hold back random rows* or is *K-fold cross-validation*.
- **Stratify by the response**: a switch, on at the start; shown when **Validation** is *Hold back random rows*.
- **Keep groups together**: a column (any); shown when **Validation** is *Hold back random rows*.

*More options:*

- **Split criterion**: one of Gini (the default), Entropy.
- **Smallest node to split**: a whole number of at least 2, starting at 20.
- **Smallest leaf**: a whole number of at least 1, starting at 7.
- **Maximum depth**: a whole number of at least 1, starting at 10.
- **Pruning**: one of One standard error (the default), Minimum error, None.

### Random forest

Random forests with out-of-bag error and variable importance.

*In the samples:* Loan applications (simulated).

- **Response**: a column (any), required.
- **Predictors**: one or more columns (any), required.
- **Validation**: one of None (all rows train) (the default), Hold back random rows, K-fold cross-validation, Roles from a column.
- **Validation share**: a number from 0 to 0.8, starting at 0.25; shown when **Validation** is *Hold back random rows*.
- **Test share**: a number from 0 to 0.8, starting at 0; shown when **Validation** is *Hold back random rows*.
- **Folds**: a whole number from 2 to 50, starting at 10; shown when **Validation** is *K-fold cross-validation*.
- **Role column**: a column (any), required; shown when **Validation** is *Roles from a column*.
- **Trees**: a whole number of at least 1, starting at 100.

*Validation rows:*

- **Seed**: a whole number of at least 0, starting at 1; shown when **Validation** is *Hold back random rows* or is *K-fold cross-validation*.
- **Stratify by the response**: a switch, on at the start; shown when **Validation** is *Hold back random rows*.
- **Keep groups together**: a column (any); shown when **Validation** is *Hold back random rows*.

*More options:*

- **Predictors per split**: one of Automatic (the default), or *Fixed* with a whole number of at least 1, starting at 2 typed.
- **Sample fraction**: a number from 0.01 to 1, starting at 1.
- **Split criterion**: one of Gini (the default), Entropy.
- **Smallest node to split**: a whole number of at least 2, starting at 5.
- **Smallest leaf**: a whole number of at least 1, starting at 2.
- **Maximum depth**: a whole number of at least 1, starting at 30.
- **Seed**: a whole number of at least 0, starting at 1.

### Boosted trees

Gradient-boosted trees.

*In the samples:* Loan applications (simulated), Home heating energy (simulated), Fuel consumption (simulated).

- **Response**: a column (any), required.
- **Predictors**: one or more columns (any), required.
- **Validation**: one of Hold back random rows (the default), K-fold cross-validation, Roles from a column, None (all rows train).
- **Validation share**: a number from 0 to 0.8, starting at 0.25; shown when **Validation** is *Hold back random rows*.
- **Test share**: a number from 0 to 0.8, starting at 0; shown when **Validation** is *Hold back random rows*.
- **Folds**: a whole number from 2 to 50, starting at 10; shown when **Validation** is *K-fold cross-validation*.
- **Role column**: a column (any), required; shown when **Validation** is *Roles from a column*.
- **Rounds**: a whole number of at least 1, starting at 300.
- **Learning rate**: a number from 0.001 to 1, starting at 0.1.

*Validation rows:*

- **Seed**: a whole number of at least 0, starting at 1; shown when **Validation** is *Hold back random rows* or is *K-fold cross-validation*.
- **Stratify by the response**: a switch, on at the start; shown when **Validation** is *Hold back random rows*.
- **Keep groups together**: a column (any); shown when **Validation** is *Hold back random rows*.

*More options:*

- **Tree depth**: a whole number of at least 1, starting at 3.
- **Smallest leaf**: a whole number of at least 1, starting at 5.
- **L2 penalty**: a number of at least 0, starting at 1.
- **Row share per round**: a number from 0.01 to 1, starting at 0.8.
- **Stop after rounds without gain**: a whole number of at least 0, starting at 20.
- **Loss (continuous response)**: one of Squared (the default), Absolute.
- **Seed**: a whole number of at least 0, starting at 1.

### Partial least squares

Partial least squares regression and PLS-DA.

*In the samples:* Flower measurements (simulated), Fuel spectra (simulated).

- **Response**: a column (any), required.
- **Predictors**: one or more columns (continuous), required.
- **Validation**: one of Hold back random rows (the default), K-fold cross-validation, Roles from a column, None (all rows train).
- **Validation share**: a number from 0 to 0.8, starting at 0.25; shown when **Validation** is *Hold back random rows*.
- **Test share**: a number from 0 to 0.8, starting at 0; shown when **Validation** is *Hold back random rows*.
- **Folds**: a whole number from 2 to 50, starting at 10; shown when **Validation** is *K-fold cross-validation*.
- **Role column**: a column (any), required; shown when **Validation** is *Roles from a column*.
- **Factors**: one of Chosen by validation (the default), or *Fixed* with a whole number of at least 1, starting at 2 typed.

*Validation rows:*

- **Seed**: a whole number of at least 0, starting at 1; shown when **Validation** is *Hold back random rows* or is *K-fold cross-validation*.
- **Stratify by the response**: a switch, on at the start; shown when **Validation** is *Hold back random rows*.
- **Keep groups together**: a column (any); shown when **Validation** is *Hold back random rows*.

*More options:*

- **Most factors**: a whole number of at least 1, starting at 10.
- **Algorithm**: one of SIMPLS (the default), NIPALS.
- **Standardize predictors**: a switch, on at the start.

### Support vector machine

Support vector machines with tuned kernels.

*In the samples:* Pump sensors (simulated).

- **Response**: a column (any), required.
- **Predictors**: one or more columns (any), required.
- **Validation**: one of Hold back random rows (the default), K-fold cross-validation, Roles from a column, None (all rows train).
- **Validation share**: a number from 0 to 0.8, starting at 0.25; shown when **Validation** is *Hold back random rows*.
- **Test share**: a number from 0 to 0.8, starting at 0; shown when **Validation** is *Hold back random rows*.
- **Folds**: a whole number from 2 to 50, starting at 10; shown when **Validation** is *K-fold cross-validation*.
- **Role column**: a column (any), required; shown when **Validation** is *Roles from a column*.
- **Kernel**: one of Radial (the default), Polynomial, Linear.
- **Degree**: a whole number from 1 to 10, starting at 3; shown when **Kernel** is *Polynomial*.

*Validation rows:*

- **Seed**: a whole number of at least 0, starting at 1; shown when **Validation** is *Hold back random rows* or is *K-fold cross-validation*.
- **Stratify by the response**: a switch, on at the start; shown when **Validation** is *Hold back random rows*.
- **Keep groups together**: a column (any); shown when **Validation** is *Hold back random rows*.

*More options:*

- **Cost C**: one of Tuned (the default), or *Fixed* with a number of at least 0, starting at 1 typed.
- **γ**: one of Tuned (the default), or *Fixed* with a number of at least 0, starting at 0.1 typed; shown when **Kernel** is *Radial* or is *Polynomial*.
- **ε (regression)**: a number of at least 0, starting at 0.1.
- **Seed**: a whole number of at least 0, starting at 1.

### Adaptive regression splines

Multivariate adaptive regression splines.

*In the samples:* Fuel consumption (simulated).

- **Response**: a column (continuous), required.
- **Predictors**: one or more columns (any), required.
- **Validation**: one of None (all rows train) (the default), Hold back random rows, K-fold cross-validation, Roles from a column.
- **Validation share**: a number from 0 to 0.8, starting at 0.25; shown when **Validation** is *Hold back random rows*.
- **Test share**: a number from 0 to 0.8, starting at 0; shown when **Validation** is *Hold back random rows*.
- **Folds**: a whole number from 2 to 50, starting at 10; shown when **Validation** is *K-fold cross-validation*.
- **Role column**: a column (any), required; shown when **Validation** is *Roles from a column*.
- **Interaction degree**: a whole number from 1 to 5, starting at 2.

*Validation rows:*

- **Seed**: a whole number of at least 0, starting at 1; shown when **Validation** is *Hold back random rows* or is *K-fold cross-validation*.
- **Stratify by the response**: a switch, on at the start; shown when **Validation** is *Hold back random rows*.
- **Keep groups together**: a column (any); shown when **Validation** is *Hold back random rows*.

*More options:*

- **Linear only**: one or more columns (continuous).
- **Most terms**: one of Automatic (the default), or *Fixed* with a whole number of at least 2, starting at 21 typed.
- **Penalty per knot**: one of Automatic (the default), or *Fixed* with a number of at least 0, starting at 3 typed.
- **Smallest R² gain**: a number from 0 to 0.999, starting at 0.001.
- **Rows between knots**: one of Automatic (the default), or *Fixed* with a whole number of at least 1, starting at 1 typed.
- **Rows beyond end knots**: one of Automatic (the default), or *Fixed* with a whole number of at least 1, starting at 1 typed.

### Neural network

Neural networks with one or two hidden layers.

*In the samples:* Home heating energy (simulated), Polymer batches (simulated).

- **Response**: a column (any), required.
- **Predictors**: one or more columns (any), required.
- **Validation**: one of Hold back random rows (the default), K-fold cross-validation, Roles from a column, None (all rows train).
- **Validation share**: a number from 0 to 0.8, starting at 0.25; shown when **Validation** is *Hold back random rows*.
- **Test share**: a number from 0 to 0.8, starting at 0; shown when **Validation** is *Hold back random rows*.
- **Folds**: a whole number from 2 to 50, starting at 10; shown when **Validation** is *K-fold cross-validation*.
- **Role column**: a column (any), required; shown when **Validation** is *Roles from a column*.
- **Hidden nodes per layer**: numbers, separated by commas or spaces.
- **Activation**: one of tanh (the default), Logistic, ReLU, Identity.

*Validation rows:*

- **Seed**: a whole number of at least 0, starting at 1; shown when **Validation** is *Hold back random rows* or is *K-fold cross-validation*.
- **Stratify by the response**: a switch, on at the start; shown when **Validation** is *Hold back random rows*.
- **Keep groups together**: a column (any); shown when **Validation** is *Hold back random rows*.

*More options:*

- **Penalty**: one of Tuned (the default), or *Fixed* with a number of at least 0, starting at 0.01 typed.
- **Solver**: one of Automatic (the default), L-BFGS, Adam.
- **Random starts**: a whole number of at least 1, starting at 3.
- **Maximum iterations**: a whole number of at least 1, starting at 2000.
- **Seed**: a whole number of at least 0, starting at 1.

### Gaussian process

Gaussian-process regression.

*In the samples:* Reaction yield (simulated).

- **Response**: a column (continuous), required.
- **Predictors**: one or more columns (any), required.
- **Validation**: one of None (all rows train) (the default), Hold back random rows, K-fold cross-validation, Roles from a column.
- **Validation share**: a number from 0 to 0.8, starting at 0.25; shown when **Validation** is *Hold back random rows*.
- **Test share**: a number from 0 to 0.8, starting at 0; shown when **Validation** is *Hold back random rows*.
- **Folds**: a whole number from 2 to 50, starting at 10; shown when **Validation** is *K-fold cross-validation*.
- **Role column**: a column (any), required; shown when **Validation** is *Roles from a column*.
- **Kernel**: one of Matérn 5/2 (the default), Squared exponential.

*Validation rows:*

- **Seed**: a whole number of at least 0, starting at 1; shown when **Validation** is *Hold back random rows* or is *K-fold cross-validation*.
- **Stratify by the response**: a switch, on at the start; shown when **Validation** is *Hold back random rows*.
- **Keep groups together**: a column (any); shown when **Validation** is *Hold back random rows*.

*More options:*

- **Nugget**: one of Estimated (the default), or *Fixed* with a number of at least 0, starting at 0.000001 typed.
- **Likelihood starts**: a whole number of at least 1, starting at 10.
- **Seed**: a whole number of at least 0, starting at 1.

## Compare and optimize

### Compare models

Compare saved prediction columns of several models.

*In the samples:* Loan applications (simulated), Pump sensors (simulated), Fuel consumption (simulated).

- **Response**: a column (any), required.
- **Prediction columns**: one or more columns (continuous), required.
- **Event**: a level of **Response**.
- **Role column**: a column (any).

### Model search

Fit every suitable predictive model on the same validation and compare them.

*In the samples:* Polymer batches (simulated).

- **Response**: a column (any), required.
- **Predictors**: one or more columns (any), required.
- **Validation**: one of Hold back random rows (the default), K-fold cross-validation, Roles from a column, None (all rows train).
- **Validation share**: a number from 0 to 0.8, starting at 0.25; shown when **Validation** is *Hold back random rows*.
- **Test share**: a number from 0 to 0.8, starting at 0; shown when **Validation** is *Hold back random rows*.
- **Folds**: a whole number from 2 to 50, starting at 10; shown when **Validation** is *K-fold cross-validation*.
- **Role column**: a column (any), required; shown when **Validation** is *Roles from a column*.
- **Models**: any of Decision tree, Random forest, Boosted trees, Neural network, Support vector machine, Adaptive regression splines, Partial least squares, Discriminant analysis (Decision tree, Random forest, Boosted trees, Neural network, Support vector machine, Adaptive regression splines, Partial least squares, Discriminant analysis at the start).

*Validation rows:*

- **Seed**: a whole number of at least 0, starting at 1; shown when **Validation** is *Hold back random rows* or is *K-fold cross-validation*.
- **Stratify by the response**: a switch, on at the start; shown when **Validation** is *Hold back random rows*.
- **Keep groups together**: a column (any); shown when **Validation** is *Hold back random rows*.

*More options:*

- **Seed**: a whole number of at least 0, starting at 1.
- **Repeats**: a whole number from 1 to 50, starting at 1.
- **Nested tuning**: a switch, off at the start.

### Several responses

Several responses together: desirability and best settings.

*In the samples:* Coating formulation (simulated).

- **Responses**: one or more columns (continuous), required.
- **Factors**: one or more columns (any), required.
- **Model**: one of Full quadratic (the default), Main effects and interactions, Main effects.
- **Goals**: a list of rows, each with Goal, Low, Target, High, Shape, Shape above target, Importance.

*More options:*

- **Settings**: a value for each column of **Factors** (a number, or a level of a categorical column).
- **Constraints**: text.

*Term selection:*

- **Select terms**: one of Off (the default), Mixed stepwise, Forward, Backward.
- **Criterion**: one of p-value (the default), AIC, BIC; shown when **Select terms** is *Mixed stepwise* or is *Forward* or is *Backward*.
- **p to enter**: a number from 0 to 1, starting at 0.15; shown when **Criterion** is *p-value*.
- **p to remove**: a number from 0 to 1, starting at 0.15; shown when **Criterion** is *p-value*.
- **Heredity**: one of Strong (the default), Weak, None; shown when **Select terms** is *Mixed stepwise* or is *Forward* or is *Backward*.

*Simulation:*

- **Runs**: a whole number of at least 1, left empty at the start.
- **Seed**: a whole number of at least 0, starting at 1; shown when **Runs** is filled in.
- **Factor variation**: a list of rows, each with Variation, Spread; shown when **Runs** is filled in.
- **Response noise SD**: numbers, separated by commas or spaces; shown when **Runs** is filled in.
- **Lower specs**: numbers, separated by commas or spaces; shown when **Runs** is filled in.
- **Upper specs**: numbers, separated by commas or spaces; shown when **Runs** is filled in.
- **Region (low, high per factor)**: pairs of numbers (Low, High); shown when **Runs** is filled in.

## Bayesian

### Bayesian estimation

Bayesian estimation of means, proportions and rates.

*In the samples:* Response rates by site (simulated).

- **Estimate**: one of Mean (the default), Proportion, Rate.
- **Response**: a column (any), required.
- **Event**: a level of **Response**; shown when **Estimate** is *Proportion*.
- **Trials**: a column (continuous); shown when **Estimate** is *Proportion*.
- **Exposure**: a column (continuous); shown when **Estimate** is *Rate*.
- **Groups (two)**: a column (nominal or ordinal).
- **Paired with**: a column (continuous); shown when **Estimate** is *Mean*.

*More options:*

- **Frequency**: a column (continuous).
- **Equal variances**: a switch, off at the start; shown when **Estimate** is *Mean*.
- **Contrast**: one of Difference (the default), Ratio, Odds ratio; shown when **Estimate** is *Proportion*.
- **Contrast**: one of Difference (the default), Ratio; shown when **Estimate** is *Rate*.
- **Prior**: one of Default (the default), Flat, Informative.
- **Prior mean**: a number, left empty at the start; shown when **Prior** is *Informative*.
- **Prior spread**: a number, left empty at the start; shown when **Prior** is *Informative*.
- **Reference value**: a number, left empty at the start.
- **Equivalence range**: numbers, separated by commas or spaces.
- **Credible level**: one of 95% (the default), 90%, 99%.

### Bayes factor tests

Default Bayes factors for t tests, correlation and tables.

*In the samples:* Stroop reaction times (simulated).

- **Test**: one of One-sample (the default), Paired, Two groups, Correlation, Contingency table.
- **Column**: a column (continuous), required; shown when **Test** is *One-sample*.
- **Hypothesized mean**: a number, starting at 0; shown when **Test** is *One-sample*.
- **First**: a column (continuous), required; shown when **Test** is *Paired*.
- **Second**: a column (continuous), required; shown when **Test** is *Paired*.
- **Response**: a column (continuous), required; shown when **Test** is *Two groups*.
- **Groups**: a column (nominal or ordinal), required; shown when **Test** is *Two groups*.
- **X**: a column (continuous), required; shown when **Test** is *Correlation*.
- **Y**: a column (continuous), required; shown when **Test** is *Correlation*.
- **Rows**: a column (nominal or ordinal), required; shown when **Test** is *Contingency table*.
- **Columns**: a column (nominal or ordinal), required; shown when **Test** is *Contingency table*.
- **Frequency**: a column (continuous); shown when **Test** is *Contingency table*.
- **Alternative**: one of Two-sided (the default), Greater, Less; shown when **Test** is *One-sample* or is *Paired* or is *Two groups* or is *Correlation*.

*More options:*

- **Sampling**: one of Joint multinomial (the default), Poisson, Fixed row totals, Fixed column totals; shown when **Test** is *Contingency table*.
- **Prior scale**: a number, left empty at the start.
- **Credible level**: one of 95% (the default), 90%, 99%.

### Bayesian linear model or ANOVA

Bayesian linear models with model averaging.

*In the samples:* Stroop reaction times (simulated).

- **Response**: a column (continuous), required.
- **Predictors**: one or more columns (any), required.
- **Effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).

*More options:*

- **Coefficient prior**: one of Zellner–Siow (the default), Hyper-g.
- **Prior scale**: a number, left empty at the start.
- **Prior scale (categorical)**: a number of at least 0, starting at 0.5.
- **Model prior**: one of Uniform (the default), Beta-binomial.
- **Full model only**: a switch, off at the start.
- **Draws**: a whole number of at least 100, starting at 10000.
- **Seed**: a whole number of at least 0, starting at 1.
- **Credible level**: one of 95% (the default), 90%, 99%.

### Bayesian regression or hierarchical model

Bayesian generalized linear models with group effects (NUTS sampler).

*In the samples:* Response rates by site (simulated), Eight schools (Rubin 1981).

- **Response distribution**: one of Normal (the default), Binomial, Poisson, Negative binomial.
- **Response**: a column (any), required.
- **Trials**: a column (continuous); shown when **Response distribution** is *Binomial*.
- **Known SD**: a column (continuous); shown when **Response distribution** is *Normal*.
- **Predictors**: one or more columns (any).
- **Effects**: the model's effects, built from **Predictors** (their main effects when left alone; see [Effects](forms.md#effects)).
- **Group effects**: a list of rows, each with Grouping, Nested in, Intercept, Slopes.

*More options:*

- **Offset**: a column (continuous); shown when **Response distribution** is *Binomial* or is *Poisson* or is *Negative binomial*.
- **Parameter plotted**: text.
- **Credible level**: one of 95% (the default), 90%, 99%.

*Priors:*

- **Coefficient prior**: one of Normal (the default), Student t, Cauchy.
- **Degrees of freedom**: a number of at least 0.1, starting at 3; shown when **Coefficient prior** is *Student t*.
- **Coefficient scale**: a number of at least 0, starting at 2.5.
- **Intercept location**: a number, left empty at the start.
- **Intercept scale**: a number of at least 0, starting at 2.5.
- **SD prior**: one of Exponential (the default), Half-normal, Half-t (3 df), Half-Cauchy.
- **SD scale**: a number of at least 0, starting at 1.
- **Scale priors to the data**: a switch, on at the start.

*Sampling:*

- **Chains**: a whole number of at least 1, starting at 4.
- **Warm-up draws**: a whole number of at least 20, starting at 1000.
- **Draws per chain**: a whole number of at least 20, starting at 1000.
- **Target acceptance**: a number from 0.5 to 0.999, starting at 0.8.
- **Seed**: a whole number of at least 0, starting at 1.
