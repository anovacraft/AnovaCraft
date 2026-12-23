# Compare

Tests and intervals for differences: one sample against a value, two or more groups, paired and repeated measures, proportions, rates and counts, equivalence, permutation tests, p-value adjustment, and power and sample size.

Each entry gives what the analysis does, samples that come with a report of it (in **Sample data**), and its form's fields in the order the form shows them. Fields under a heading such as *Options* sit in a group of their own further down the form; a field shown only for some choices says when it appears. Anything the form leaves out takes the same default as the desktop app's dialog.

## One sample vs a value

One-sample t, sign and signed-rank tests, intervals, equivalence.

*In the samples:* Michelson light speed (NIST).

- **Column**: a column (continuous or ordinal), required.
- **Separately by**: a column (any).
- **Hypothesized mean (and median)**: a number, starting at 0.
- **Alternative**: one of ≠ two-sided (the default), \< less, \> greater.

*Options:*

- **Known standard deviation (z test)**: a number, left empty at the start.
- **Test the standard deviation against**: a number, left empty at the start.
- **Equivalence bounds of the mean**: numbers, separated by commas or spaces.
- **Confidence level**: a number from 0.5 to 0.999, starting at 0.95.

## Two or more groups

Two or more groups: t tests, ANOVA, Welch, rank tests, equal variances, multiple comparisons.

*In the samples:* Silicon resistivity (NIST), Sleep drug trial (1908), Blood counts (Dunnett 1955).

- **Data**: one of One column, groups in another (the default), One column per group.
- **Response**: a column (continuous or ordinal), required; shown when **Data** is *One column, groups in another*.
- **Groups**: a column (any), required; shown when **Data** is *One column, groups in another*.
- **Columns**: 2 or more columns (continuous or ordinal), required; shown when **Data** is *One column per group*.
- **Hypothesized difference (two groups)**: a number, starting at 0.
- **Alternative**: one of ≠ two-sided (the default), \< less, \> greater.

*Options:*

- **Equivalence bounds (two groups)**: numbers, separated by commas or spaces.
- **All-pairs method**: one of Tukey–Kramer (the default), Games–Howell, Holm-adjusted t, Bonferroni t, Šidák t, Holm–Šidák t, Fisher LSD (unadjusted), Newman–Keuls, Tamhane T2, Dunnett T3, Dunn (rank-based).
- **Linear trend across the groups**: a switch, off at the start.
- **Ratio of the two means (Fieller)**: a switch, off at the start.
- **Control (Dunnett)**: a level of **Groups**; shown when **Data** is *One column, groups in another*.
- **Control column (Dunnett)**: text; shown when **Data** is *One column per group*.
- **Comparisons with the best (Hsu)**: one of Off (the default), Larger is better, Smaller is better.
- **Median test: values at the median count as**: one of Not above (the default), Above, Left out.
- **Confidence level**: a number from 0.5 to 0.999, starting at 0.95.

## Two groups, many variables

The same two-group test on many columns with false discovery rate control.

*In the samples:* Gene screen (simulated).

- **Variables**: one or more columns (continuous or ordinal), required.
- **Groups (two levels)**: a column (any), required.
- **Test**: one of Welch t (the default), Pooled t, Rank-sum.
- **Adjust p-values by**: one of Benjamini–Hochberg (the default), Benjamini–Yekutieli, Bonferroni, Šidák, Holm, Hochberg.
- **Significance level α**: a number from 0.0001 to 0.5, starting at 0.05.
- **Order the table by**: one of Column order (the default), Smallest p-value first, Largest difference first.

## Paired or repeated measures

Paired t, signed-rank and sign tests, equivalence.

*In the samples:* Sleep drug trial (1908).

- **Data**: one of One column, with condition and subject (the default), One column per condition.
- **Response**: a column (continuous or ordinal), required; shown when **Data** is *One column, with condition and subject*.
- **Condition**: a column (any), required; shown when **Data** is *One column, with condition and subject*.
- **Subject**: a column (any), required; shown when **Data** is *One column, with condition and subject*.
- **Columns**: 2 or more columns (continuous or ordinal), required; shown when **Data** is *One column per condition*.
- **Hypothesized difference (first − second)**: a number, starting at 0.
- **Alternative**: one of ≠ two-sided (the default), \< less, \> greater.

*Options:*

- **Equivalence bounds**: numbers, separated by commas or spaces.
- **Bounds are ratios of geometric means**: a switch, off at the start; shown when **Equivalence bounds** is filled in.
- **Confidence level**: a number from 0.5 to 0.999, starting at 0.95.

## Factorial repeated measures

Repeated-measures ANOVA with within- and between-subject factors.

*In the samples:* Reaction times by task and cue (simulated).

- **Response**: a column (continuous or ordinal), required.
- **Subject**: a column (any), required.
- **Within-subject factors**: one or more columns (any), required.
- **Between-subject factors**: one or more columns (any).

*Options:*

- **Simple effects of**: a column (any).
- **At each level of**: a column (any); shown when **Simple effects of** is filled in.

## Nested comparison

Groups with subjects nested within them.

*In the samples:* Dendrite lengths per mouse (simulated).

- **Response**: a column (continuous or ordinal), required.
- **Groups**: a column (any), required.
- **Subject (nested in groups)**: a column (any), required.

*Options:*

- **Confidence level**: a number from 0.5 to 0.999, starting at 0.95.

## Proportions

One or more proportions: exact and score intervals, tests, comparisons.

*In the samples:* Customer churn (simulated).

- **Outcome**: a column (any), required.
- **Event (counted value)**: a level of **Outcome**.
- **Compare**: one of By group column (the default), One sample vs a value, Paired.
- **Groups**: a column (any), required; shown when **Compare** is *By group column*.
- **Hypothesized proportion**: a number from 0.001 to 0.999, starting at 0.5; shown when **Compare** is *One sample vs a value*.
- **Second outcome**: a column (any), required; shown when **Compare** is *Paired*.
- **Alternative**: one of ≠ two-sided (the default), \< less, \> greater; shown when **Compare** is *By group column* or is *One sample vs a value*.

*Options:*

- **Confidence level**: a number from 0.5 to 0.999, starting at 0.95.

## Event rates

Poisson rates: intervals and comparisons.

*In the samples:* Customer churn (simulated).

- **Event count**: a column (continuous or ordinal), required.
- **Exposure**: a column (continuous or ordinal).
- **Groups**: a column (any).
- **Hypothesized rate**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Groups** is left empty.
- **Alternative**: one of ≠ two-sided (the default), \< less, \> greater.

*Options:*

- **Confidence level**: a number from 0.5 to 0.999, starting at 0.95.

## Crossover trial and equivalence

Two-period crossover (bioequivalence) analysis.

*In the samples:* Bioequivalence crossover (simulated).

- **Response**: a column (continuous or ordinal), required.
- **Subject**: a column (any), required.
- **Period (two values)**: a column (any), required.
- **Treatment (two values)**: a column (any), required.
- **Compare**: one of Ratio of geometric means (the default), Difference of means.
- **Equivalence bounds (0.8, 1.25 when empty)**: numbers, separated by commas or spaces; shown when **Compare** is *Ratio of geometric means*.
- **Equivalence bounds**: numbers, separated by commas or spaces; shown when **Compare** is *Difference of means*.

*Options:*

- **Reference treatment**: a level of **Treatment (two values)**.
- **α of each one-sided test**: a number from 0.001 to 0.25, starting at 0.05.

## Stratified tables and exact tests

Two-way tables by strata: Cochran–Mantel–Haenszel, common odds ratio, exact tests.

*In the samples:* Multi-centre trial (invented).

- **Rows**: a column (any), required.
- **Columns**: a column (any), required.
- **Strata**: one or more columns (any).
- **Fisher's exact test of each table**: a switch, on at the start.

*Options:*

- **Frequency column**: a column (continuous or ordinal).
- **Adjust each stratum's p-values**: one of Off (the default), Benjamini–Hochberg, Benjamini–Yekutieli, Storey q-values.
- **Confidence level of the common odds ratio**: a number from 0.5 to 0.999, starting at 0.95.
- **Monte Carlo tables when too large**: a whole number of at least 100, starting at 10000; shown when **Fisher's exact test of each table** is on.
- **Seed**: a whole number of at least 0, starting at 1; shown when **Fisher's exact test of each table** is on.

## Permutation test

Permutation tests of a statistic.

*In the samples:* Repair times (invented).

- **Design**: one of Two groups (the default), Paired columns, Correlation.
- **Response**: a column (continuous or ordinal), required; shown when **Design** is *Two groups*.
- **Groups (two levels)**: a column (any), required; shown when **Design** is *Two groups*.
- **First**: a column (continuous or ordinal), required; shown when **Design** is *Paired columns*.
- **Second**: a column (continuous or ordinal), required; shown when **Design** is *Paired columns*.
- **X**: a column (continuous or ordinal), required; shown when **Design** is *Correlation*.
- **Y**: a column (continuous or ordinal), required; shown when **Design** is *Correlation*.
- **Statistic**: one of Mean difference (the default), Median difference; shown when **Design** is *Two groups*.
- **Statistic**: one of Pearson (the default), Spearman; shown when **Design** is *Correlation*.
- **Alternative**: one of Two-sided (the default), Statistic lower, Statistic higher.

*Options:*

- **Exact when arrangements are at most**: a whole number of at least 1, starting at 100000.
- **Otherwise, random arrangements**: a whole number of at least 99, starting at 9999.
- **Seed**: a whole number of at least 0, starting at 1.

## Adjust and combine p-values

Adjust a column of p-values (Bonferroni, Holm, Benjamini–Hochberg, q-values).

*In the samples:* Trial endpoints (invented).

- **p-values**: a column (continuous or ordinal), required.
- **Test names**: a column (any).
- **Significance level α**: a number from 0.0001 to 0.5, starting at 0.05.
- **Storey's λ**: a number from 0 to 0.95, starting at 0.5.

*Options:*

- **Weights for Stouffer's test**: a column (continuous or ordinal).

## Power and sample size

Power, sample size or detectable effect for tests and designs.

*In the samples:* Sleep drug trial (1908).

- **Test or interval**: one of Two-sample t (the default), One-sample or paired t, One-way ANOVA, One proportion, Two proportions, One standard deviation, Two variances, Equivalence, one sample or paired, Equivalence, two samples, One-sample z, Paired t, One Poisson rate, Two Poisson rates, Margin of error: mean, Margin of error: proportion, Margin of error: standard deviation, Margin of error: rate, Tolerance interval, Tolerance interval, distribution-free, Two-level factorial, Screening design, General full factorial.
- **Difference to detect**: a number, starting at 0.5; shown when **Test or interval** is *One-sample or paired t* or is *One-sample z*.
- **Difference between means**: a number, starting at 0.5; shown when **Test or interval** is *Two-sample t*.
- **Mean difference to detect**: a number, starting at 0.5; shown when **Test or interval** is *Paired t*.
- **Lower bound**: a number, starting at -0.5; shown when **Test or interval** is *Equivalence, one sample or paired* or is *Equivalence, two samples*.
- **Upper bound**: a number, starting at 0.5; shown when **Test or interval** is *Equivalence, one sample or paired* or is *Equivalence, two samples*.
- **True difference**: a number, starting at 0; shown when **Test or interval** is *Equivalence, one sample or paired* or is *Equivalence, two samples*.
- **Number of groups**: a whole number of at least 2, starting at 3; shown when **Test or interval** is *One-way ANOVA*.
- **Largest difference between means**: a number from 0 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Test or interval** is *One-way ANOVA*.
- **Hypothesized proportion p₀**: a number from 0.001 to 0.999, starting at 0.5; shown when **Test or interval** is *One proportion*.
- **True proportion p₁**: a number from 0.001 to 0.999, starting at 0.6; shown when **Test or interval** is *One proportion*.
- **First proportion p₁**: a number from 0.001 to 0.999, starting at 0.6; shown when **Test or interval** is *Two proportions*.
- **Second proportion p₂**: a number from 0.001 to 0.999, starting at 0.5; shown when **Test or interval** is *Two proportions*.
- **Hypothesized σ₀**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Test or interval** is *One standard deviation*.
- **True σ₁**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1.5; shown when **Test or interval** is *One standard deviation*.
- **Variance ratio σ₁²/σ₂²**: a number from 0.000001 to 1000000, starting at 2; shown when **Test or interval** is *Two variances*.
- **Hypothesized rate λ₀**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 2; shown when **Test or interval** is *One Poisson rate*.
- **True rate λ₁**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 2.5; shown when **Test or interval** is *One Poisson rate*.
- **First rate λ₁**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 3; shown when **Test or interval** is *Two Poisson rates*.
- **Second rate λ₂**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 2; shown when **Test or interval** is *Two Poisson rates*.
- **Margin of error E**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 0.5; shown when **Test or interval** is *Margin of error: mean* or is *Margin of error: rate*.
- **Margin of error E**: a number from 0.0001 to 0.5, starting at 0.05; shown when **Test or interval** is *Margin of error: proportion*.
- **Margin of error E (upper limit − s)**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 0.2; shown when **Test or interval** is *Margin of error: standard deviation*.
- **Expected proportion**: a number from 0.001 to 0.999, starting at 0.5; shown when **Test or interval** is *Margin of error: proportion*.
- **Expected rate**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 4; shown when **Test or interval** is *Margin of error: rate*.
- **Proportion covered P**: a number from 0.5 to 0.9999, starting at 0.9; shown when **Test or interval** is *Tolerance interval*.
- **Proportion covered P**: a number from 0.5 to 0.9999, starting at 0.95; shown when **Test or interval** is *Tolerance interval, distribution-free*.
- **Confidence**: a number from 0.5 to 0.9999, starting at 0.95; shown when **Test or interval** is *Tolerance interval*.
- **Content limit P′ (\> P)**: a number from 0.5 to 0.99999, starting at 0.97; shown when **Test or interval** is *Tolerance interval*.
- **Interval**: one of Two-sided (the default), One-sided; shown when **Test or interval** is *Tolerance interval* or is *Tolerance interval, distribution-free*.
- **Order statistics outside the interval**: a whole number of at least 1, starting at 2; shown when **Test or interval** is *Tolerance interval, distribution-free*.
- **Factors**: a whole number of at least 2, starting at 4; shown when **Test or interval** is *Two-level factorial*.
- **Fraction 1/2^q, q**: a whole number of at least 0, starting at 0; shown when **Test or interval** is *Two-level factorial*.
- **Runs per replicate (multiple of 4)**: a whole number of at least 4, starting at 12; shown when **Test or interval** is *Screening design*.
- **Factors**: a whole number of at least 1, starting at 7; shown when **Test or interval** is *Screening design*.
- **Center points**: a whole number of at least 0, starting at 0; shown when **Test or interval** is *Two-level factorial* or is *Screening design*.
- **Model**: one of Main effects (the default), Two-factor interactions; shown when **Test or interval** is *Two-level factorial*.
- **Effect to detect (high − low)**: a number from 0 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Test or interval** is *Two-level factorial* or is *Screening design*.
- **Levels of the factor tested**: a whole number of at least 2, starting at 3; shown when **Test or interval** is *General full factorial*.
- **Cells of the other factors**: a whole number of at least 1, starting at 2; shown when **Test or interval** is *General full factorial*.
- **Largest difference between level means**: a number from 0 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Test or interval** is *General full factorial*.
- **Standard deviation (of differences if paired)**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Test or interval** is *One-sample or paired t*.
- **Standard deviation**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Test or interval** is *Two-sample t* or is *One-way ANOVA* or is *Equivalence, one sample or paired* or is *Equivalence, two samples* or is *Margin of error: standard deviation* or is *Two-level factorial* or is *Screening design* or is *General full factorial*.
- **Standard deviation**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 2; shown when **Test or interval** is *Margin of error: mean*.
- **Known standard deviation**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Test or interval** is *One-sample z*.
- **Standard deviation (each condition)**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Test or interval** is *Paired t*.
- **Correlation between the pairs**: a number from -0.99 to 0.99, starting at 0.5; shown when **Test or interval** is *Paired t*.
- **Exposure per unit**: a number from 0.000000001 to 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000, starting at 1; shown when **Test or interval** is *One Poisson rate* or is *Two Poisson rates* or is *Margin of error: rate*.
- **Allocation n₂/n₁**: a number from 0.05 to 20, starting at 1; shown when **Test or interval** is *Two-sample t* or is *Two proportions* or is *Two variances* or is *Equivalence, two samples* or is *Two Poisson rates*.
- **Significance level α**: a number from 0.001 to 0.2, starting at 0.05; shown when **Test or interval** is *Two-sample t* or is *One-sample or paired t* or is *One-way ANOVA* or is *One proportion* or is *Two proportions* or is *One standard deviation* or is *Two variances* or is *Equivalence, one sample or paired* or is *Equivalence, two samples* or is *One-sample z* or is *Paired t* or is *One Poisson rate* or is *Two Poisson rates* or is *Two-level factorial* or is *Screening design* or is *General full factorial*.
- **α (1 − confidence level)**: a number from 0.001 to 0.5, starting at 0.05; shown when **Test or interval** is *Margin of error: mean* or is *Margin of error: proportion* or is *Margin of error: standard deviation* or is *Margin of error: rate*.
- **Alternative**: one of ≠ two-sided (the default), \< less, \> greater; shown when **Test or interval** is *Two-sample t* or is *One-sample or paired t* or is *One proportion* or is *Two proportions* or is *One standard deviation* or is *Two variances* or is *One-sample z* or is *Paired t* or is *One Poisson rate* or is *Two Poisson rates*.
- **Solve for**: one of Sample size (the default), Power, Detectable effect.
- **Sample size per group (replicates for factorials)**: a whole number of at least 1, starting at 30; shown when **Solve for** is *Power* or is *Detectable effect*.
- **Target power (or probability)**: a number from 0.06 to 0.999, starting at 0.8; shown when **Solve for** is *Sample size* or is *Detectable effect*.
