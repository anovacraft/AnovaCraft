# Data operations

The Data menu's operations that open a form, in the menu's order (see [The Data menu](data-menu.md) for the rest of the menu). Each shows a **Preview** of its result's first rows before it is made.

## Rows

### Sort

Order rows by one or more columns.

- **Sort by**: a list of rows, each with Column, Descending.
- **Put the result in a new table**: a switch, off at the start.

### Remove duplicates

Keep the first of each set of repeated rows.

- **Compare columns (all when none)**: one or more columns (any).
- **Put the result in a new table**: a switch, off at the start.

### Subset and sample

Chosen rows and columns, or a random sample, as a new table.

- **Rows**: one of All rows (the default), Selected rows, Rows not excluded, Rows meeting conditions.
- **Conditions**: a list of rows, each with Column, Keep rows with, Values, From, To; shown when **Rows** is *Rows meeting conditions*.
- **Columns to keep (all when none)**: one or more columns (any).
- **Take a random sample of these rows**: a switch, off at the start, that shows the settings below it.
- **Sample size**: one of Percent of the rows (the default), Number of rows; shown when **Take a random sample of these rows** is on.
- **Percent**: a number from 0 to 100, starting at 10; shown when **Sample size** is *Percent of the rows*.
- **Rows**: a whole number of at least 1, starting at 10; shown when **Sample size** is *Number of rows*.
- **Stratify by**: one or more columns (nominal or ordinal); shown when **Take a random sample of these rows** is on.
- **Seed**: a whole number of at least 0, starting at 1; shown when **Take a random sample of these rows** is on.

## Reshape

### Stack columns

Wide to long: columns become a label and a value column.

- **Columns to stack**: 2 or more columns (any), required.
- **Label column name**: text, starting as “Label”.
- **Value column name**: text, starting as “Value”.

### Unstack by label

Long to wide: one column per level of a label column.

- **Label column (its levels become columns)**: a column (any), required.
- **Value columns**: one or more columns (any), required.
- **ID columns (one result row each)**: one or more columns (any).

### Transpose

Rows become columns.

- **Columns to transpose**: one or more columns (any), required.
- **Name the new columns by**: a column (any).

### Distance matrix

The distance between every pair of rows as a new table.

- **Distance**: one of Euclidean (the default), Manhattan (city block), Gower (mixed types), Jaccard (presence/absence), Bray–Curtis, Hamming (count of differences), Simple matching (share of differences).
- **Columns to compare**: one or more columns (any), required.
- **Standardize columns first (recommended when units differ)**: a switch, on at the start; shown when **Distance** is *Euclidean* or is *Manhattan (city block)*.
- **Name the rows and columns by**: a column (any).

## Merge

### Combine rows

Append other tables' rows, matching columns by name.

- **Record each row's table in a column**: a switch, off at the start.
- **Column name**: text, starting as “Source table”; shown when **Record each row's table in a column** is on.

### Join

Match rows of another table by key columns.

Its screen is described in [The Data menu](data-menu.md).

## Summarize by group

Statistics of columns for each group, as a new table.

- **Summarize**: one or more columns (continuous), required.
- **Group by**: one or more columns (nominal or ordinal).
- **Statistics**: any of N (values), Missing, Mean, Standard deviation, Minimum, Maximum, Median, Sum (N (values), Mean, Standard deviation at the start).
- **Quantiles (%)**: numbers, separated by commas or spaces.

*Options:*

- **Quantile definition**: one of Type 8 — median-unbiased (recommended) (the default), Type 9 — unbiased for normal data, Type 7 — linear, 1 + p(n − 1), Type 6 — p(n + 1), Type 5 — midpoint knots, Type 4 — linear empirical CDF, Type 3 — nearest even order statistic, Type 2 — inverse CDF, averaged, Type 1 — inverse empirical CDF.
- **Include excluded rows**: a switch, off at the start.

## New rank column

A formula column of the ranks of a numeric column.

- **Column to rank**: a column (continuous), required.
- **Within groups of**: a column (nominal or ordinal).
- **Tied values**: one of Average (ties share the mean rank) (the default), Minimum (1, 2, 2, 4), Maximum (1, 3, 3, 4), Dense (1, 2, 2, 3), First (ties in row order).
- **New column name**: text.

## New random column

A seeded column of random draws from any distribution.

- **Distribution**: one of Normal (the default), Lognormal, Exponential, Gamma, Weibull, Logistic, Log-logistic, Smallest extreme value, Largest extreme value, Uniform, Triangular, Beta, Student's t, Chi-square, F, Noncentral t, Noncentral chi-square, Noncentral F, Studentized range, Binomial, Poisson, Hypergeometric.
- **Mean μ**: a number, starting at 0; shown when **Distribution** is *Normal*.
- **Standard deviation σ**: a number, starting at 1; shown when **Distribution** is *Normal*.
- **Location μ (log scale)**: a number, starting at 0; shown when **Distribution** is *Lognormal*.
- **Scale σ (log scale)**: a number, starting at 1; shown when **Distribution** is *Lognormal*.
- **Threshold γ**: a number, starting at 0; shown when **Distribution** is *Lognormal*.
- **Mean θ**: a number, starting at 1; shown when **Distribution** is *Exponential*.
- **Threshold γ**: a number, starting at 0; shown when **Distribution** is *Exponential*.
- **Shape k**: a number, starting at 2; shown when **Distribution** is *Gamma*.
- **Scale θ**: a number, starting at 1; shown when **Distribution** is *Gamma*.
- **Threshold γ**: a number, starting at 0; shown when **Distribution** is *Gamma*.
- **Shape β**: a number, starting at 2; shown when **Distribution** is *Weibull*.
- **Scale α**: a number, starting at 1; shown when **Distribution** is *Weibull*.
- **Threshold γ**: a number, starting at 0; shown when **Distribution** is *Weibull*.
- **Location μ**: a number, starting at 0; shown when **Distribution** is *Logistic*.
- **Scale σ**: a number, starting at 1; shown when **Distribution** is *Logistic*.
- **Location μ (log scale)**: a number, starting at 0; shown when **Distribution** is *Log-logistic*.
- **Scale σ (log scale)**: a number, starting at 0.5; shown when **Distribution** is *Log-logistic*.
- **Threshold γ**: a number, starting at 0; shown when **Distribution** is *Log-logistic*.
- **Location μ**: a number, starting at 0; shown when **Distribution** is *Smallest extreme value*.
- **Scale σ**: a number, starting at 1; shown when **Distribution** is *Smallest extreme value*.
- **Location μ**: a number, starting at 0; shown when **Distribution** is *Largest extreme value*.
- **Scale σ**: a number, starting at 1; shown when **Distribution** is *Largest extreme value*.
- **Lower a**: a number, starting at 0; shown when **Distribution** is *Uniform*.
- **Upper b**: a number, starting at 1; shown when **Distribution** is *Uniform*.
- **Lower a**: a number, starting at 0; shown when **Distribution** is *Triangular*.
- **Mode c**: a number, starting at 0.5; shown when **Distribution** is *Triangular*.
- **Upper b**: a number, starting at 1; shown when **Distribution** is *Triangular*.
- **Shape a**: a number, starting at 2; shown when **Distribution** is *Beta*.
- **Shape b**: a number, starting at 3; shown when **Distribution** is *Beta*.
- **Degrees of freedom ν**: a number, starting at 5; shown when **Distribution** is *Student's t*.
- **Degrees of freedom ν**: a number, starting at 5; shown when **Distribution** is *Chi-square*.
- **Numerator DF ν₁**: a number, starting at 3; shown when **Distribution** is *F*.
- **Denominator DF ν₂**: a number, starting at 20; shown when **Distribution** is *F*.
- **Degrees of freedom ν**: a number, starting at 10; shown when **Distribution** is *Noncentral t*.
- **Noncentrality δ**: a number, starting at 1; shown when **Distribution** is *Noncentral t*.
- **Degrees of freedom ν**: a number, starting at 4; shown when **Distribution** is *Noncentral chi-square*.
- **Noncentrality λ**: a number, starting at 2; shown when **Distribution** is *Noncentral chi-square*.
- **Numerator DF ν₁**: a number, starting at 3; shown when **Distribution** is *Noncentral F*.
- **Denominator DF ν₂**: a number, starting at 20; shown when **Distribution** is *Noncentral F*.
- **Noncentrality λ**: a number, starting at 2; shown when **Distribution** is *Noncentral F*.
- **Number of means k**: a whole number, starting at 3; shown when **Distribution** is *Studentized range*.
- **Degrees of freedom ν**: a number, starting at 20; shown when **Distribution** is *Studentized range*.
- **Trials n**: a whole number, starting at 10; shown when **Distribution** is *Binomial*.
- **Probability p**: a number, starting at 0.5; shown when **Distribution** is *Binomial*.
- **Mean m**: a number, starting at 3; shown when **Distribution** is *Poisson*.
- **Population N**: a whole number, starting at 50; shown when **Distribution** is *Hypergeometric*.
- **Successes in population K**: a whole number, starting at 10; shown when **Distribution** is *Hypergeometric*.
- **Draws n**: a whole number, starting at 8; shown when **Distribution** is *Hypergeometric*.
- **Column name**: text, starting as “Random”.

*Options:*

- **Seed**: a whole number of at least 0, starting at 1.
