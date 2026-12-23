# Quality

Control charts, process capability, measurement systems, acceptance sampling and problem-solving tools.

Each entry gives what the analysis does, samples that come with a report of it (in **Sample data**), and its form's fields in the order the form shows them. Fields under a heading such as *Options* sit in a group of their own further down the form; a field shown only for some choices says when it appears. Anything the form leaves out takes the same default as the desktop app's dialog.

## Control charts

### Control chart

Shewhart charts for variables (individuals, X̄–R, X̄–S) with run rules.

*In the samples:* Fill weights (simulated), Beam deflection (NIST).

- **Measurement**: a column (continuous), required.
- **Chart**: one of Individuals and moving range (the default), X̄ and R, X̄ and S, Moving average, Three-way (R), Three-way (S), Zone, Short-run Z and moving range.
- **Subgroup ID**: a column (any); shown when **Chart** is *X̄ and R* or is *X̄ and S* or is *Three-way (R)* or is *Three-way (S)* or is *Moving average* or is *Zone*.
- **Subgroup size**: a whole number of at least 2, starting at 5; shown when **Chart** is *X̄ and R* or is *X̄ and S* or is *Three-way (R)* or is *Three-way (S)*.
- **Subgroup size**: a whole number of at least 1, starting at 5; shown when **Chart** is *Moving average* or is *Zone*.
- **Part number**: a column (any), required; shown when **Chart** is *Short-run Z and moving range*.
- **Phase**: a column (any).
- **Point label**: a column (any).

*Limits:*

- **Moving-average span**: a whole number of at least 2, starting at 5; shown when **Chart** is *Moving average*.
- **Limits at σ**: a number from 0.5 to 6, starting at 3; shown when **Chart** is *Individuals and moving range* or is *X̄ and R* or is *X̄ and S*.
- **Values per moving range**: a whole number of at least 2, starting at 2; shown when **Chart** is *Individuals and moving range*.
- **Standard center**: a number, left empty at the start; shown when **Chart** is *Individuals and moving range* or is *X̄ and R* or is *X̄ and S*.
- **Standard σ**: a number, left empty at the start; shown when **Chart** is *Individuals and moving range* or is *X̄ and R* or is *X̄ and S*.
- **Show last subgroups**: a whole number of at least 2, left empty at the start.
- **Limits from**: one of All subgroups (the default), Subgroups shown; shown when **Show last subgroups** is filled in.

### Count and rare-event chart

p, np, c, u, Laney and rare-event charts.

*In the samples:* Daily inspection (simulated).

- **Chart**: one of p (fraction nonconforming) (the default), np (number nonconforming), c (nonconformities), u (nonconformities per unit), Laney p′, Laney u′, g (units between events), t (time between events).
- **Count**: a column (continuous), required.
- **Units inspected**: one of From a column (the default), Same for every row; shown when **Chart** is *p (fraction nonconforming)* or is *np (number nonconforming)* or is *u (nonconformities per unit)* or is *Laney p′* or is *Laney u′*.
- **Units column**: a column (continuous), required; shown when **Units inspected** is *From a column*.
- **Units per subgroup**: a number from 1 to 1000000000, starting at 50; shown when **Units inspected** is *Same for every row*.
- **Phase**: a column (any).
- **Run rules**: one of Outside the limits only (the default), All rules.

### EWMA chart

Exponentially weighted moving-average chart.

*In the samples:* Fill weights (simulated).

- **Measurement**: a column (continuous), required.
- **Weight λ**: a number from 0.01 to 1, starting at 0.2.
- **Limit width L**: a number from 0.5 to 5, starting at 3.

*Known target:*

- **Target mean**: a number, left empty at the start.
- **Target σ**: a number of at least 0.000000001, left empty at the start.

### CUSUM chart

Cumulative sum chart.

*In the samples:* Fill weights (simulated).

- **Measurement**: a column (continuous), required.
- **Reference k (σ)**: a number from 0 to 3, starting at 0.5.
- **Decision h (σ)**: a number from 0.5 to 20, starting at 5.

*Known target:*

- **Target mean**: a number, left empty at the start.
- **Target σ**: a number of at least 0.000000001, left empty at the start.

### Multivariate control chart

Hotelling T², generalized variance and MEWMA charts.

*In the samples:* Bottle filling (simulated).

- **Chart**: one of Hotelling T² (the default), Generalized variance |S|, MEWMA.
- **Measurements**: 2 or more columns (continuous), required.
- **Subgroup ID**: a column (any); shown when **Chart** is *Hotelling T²* or is *Generalized variance |S|*.
- **Subgroup size**: a whole number of at least 1, starting at 1; shown when **Subgroup ID** is left empty.
- **Point label**: a column (any).

*Limits:*

- **Reference points**: a whole number of at least 3, left empty at the start.
- **False-alarm α**: a number from 0.000001 to 0.2, starting at 0.0027; shown when **Chart** is *Hotelling T²*.
- **Weight λ**: a number from 0.01 to 1, starting at 0.1; shown when **Chart** is *MEWMA*.
- **Limit from**: one of Run length (the default), Value H; shown when **Chart** is *MEWMA*.
- **In-control run length**: a number from 10 to 2000, starting at 200; shown when **Limit from** is *Run length*.
- **Upper limit H**: a number from 0.01 to 1000000, starting at 10; shown when **Limit from** is *Value H*.

### Principal-components control chart

Principal-component monitoring chart.

*In the samples:* Reactor sensors (simulated).

- **Measurements**: 2 or more columns (continuous), required.
- **Point label**: a column (any).
- **Reference rows**: a whole number of at least 3, left empty at the start.

*Model:*

- **Standardize**: a switch, on at the start.
- **Components**: one of By cross-validation (the default), or *Number* with a whole number of at least 1, starting at 2 typed.
- **Folds**: a whole number of at least 2, starting at 7.
- **False-alarm α**: a number from 0.000001 to 0.2, starting at 0.0027.
- **SPE limit**: one of Jackson–Mudholkar (the default), Scaled χ² (Box).

### Monitoring alert and action limits

Control limits from a reference period for monitoring.

*In the samples:* Clean-room monitoring (simulated).

- **Readings**: one of Counts (the default), Positives out of samples, Continuous.
- **Reading**: a column (continuous), required.
- **Samples taken**: one of From a column (the default), Same for every row; shown when **Readings** is *Positives out of samples*.
- **Samples column**: a column (continuous), required; shown when **Samples taken** is *From a column*.
- **Samples per reading**: a number from 1 to 1000000, starting at 5; shown when **Samples taken** is *Same for every row*.
- **Location**: a column (any).
- **Time order**: a column (continuous).
- **Levels for**: one of All locations (the default), Each location, or *Each level of* with a column (any) typed.

*Levels:*

- **Levels from**: one of Fitted quantiles (the default), Mean + k SD, Typed in, Columns.
- **Alert probability**: a number from 0.5 to 0.9999, starting at 0.975; shown when **Levels from** is *Fitted quantiles*.
- **Action probability**: a number from 0.5 to 0.99999, starting at 0.9985; shown when **Levels from** is *Fitted quantiles*.
- **Alert k**: a number from 0.5 to 10, starting at 2; shown when **Levels from** is *Mean + k SD*.
- **Action k**: a number from 0.5 to 10, starting at 3; shown when **Levels from** is *Mean + k SD*.
- **Alert column**: a column (continuous), required; shown when **Levels from** is *Columns*.
- **Action column**: a column (continuous), required; shown when **Levels from** is *Columns*.
- **Levels by group**: a list of rows, each with Group, Alert, Action; shown when **Levels from** is *Typed in*.
- **Distribution**: one of Best by AIC (the default), Poisson, Negative binomial, Zero-inflated Poisson, Zero-inflated negative binomial; shown when **Readings** is *Counts*.
- **Distribution**: one of Best by AIC (the default), Binomial, Beta-binomial; shown when **Readings** is *Positives out of samples*.
- **Distribution**: one of Best by AIC (the default), Normal, Lognormal, Lognormal with threshold, Exponential, Exponential with threshold, Weibull, Weibull with threshold, Gamma, Gamma with threshold, Logistic, Log-logistic, Log-logistic with threshold, Smallest extreme value, Largest extreme value; shown when **Readings** is *Continuous*.

*Warnings:*

- **Alerts in window**: one of 2 in 5 readings (the default), Off, or *n, m* with numbers, separated by commas or spaces typed.
- **Rising run**: one of 3 increases (the default), Off, or *Increases* with a whole number from 2 to 20, starting at 3 typed.
- **Only locations with a signal**: a switch, off at the start.

## Process capability

### Process capability

Capability indices (normal and non-normal) with intervals.

*In the samples:* Fill weights (simulated), Seal strength (simulated), Coating batches (simulated).

- **Measurement**: a column (continuous), required.
- **By group**: a column (any).
- **Lower limit**: a number, left empty at the start.
- **Target**: a number, left empty at the start.
- **Upper limit**: a number, left empty at the start.
- **Within σ from**: one of Moving ranges (the default), Average range, Pooled SD.
- **Subgroup size**: a whole number of at least 2, starting at 5; shown when **Within σ from** is *Average range* or is *Pooled SD*.
- **Distribution**: one of Normal (the default), Best fit by AIC, Johnson transformation, Nonparametric, Lognormal, Lognormal with threshold, Exponential, Exponential with threshold, Weibull, Weibull with threshold, Gamma, Gamma with threshold, Logistic, Log-logistic, Log-logistic with threshold, Smallest extreme value, Largest extreme value, Folded normal.
- **Box–Cox λ**: a number from -5 to 5, left empty at the start; shown when **Distribution** is *Normal*.
- **Layout**: one of Standard (the default), Summary page.

*More:*

- **Probability plot**: a switch, off at the start; shown when **Layout** is *Standard*.
- **Ppk chart order**: one of By group label (the default), Smallest Ppk first, Largest Ppk first; shown when **By group** is filled in.
- **Bootstrap resamples**: a whole number of at least 20, left empty at the start; shown when **Distribution** is *Best fit by AIC* or is *Johnson transformation* or is *Nonparametric* or is *Lognormal* or is *Lognormal with threshold* or is *Exponential* or is *Exponential with threshold* or is *Weibull* or is *Weibull with threshold* or is *Gamma* or is *Gamma with threshold* or is *Logistic* or is *Log-logistic* or is *Log-logistic with threshold* or is *Smallest extreme value* or is *Largest extreme value* or is *Folded normal*.
- **Bootstrap seed**: a whole number of at least 0, starting at 1; shown when **Bootstrap resamples** is filled in.

### Between/within capability

Capability of batches or streams with between and within variation.

*In the samples:* Coating batches (simulated).

- **Measurement**: a column (continuous), required.
- **Subgroup**: a column (any).
- **Subgroup size**: a whole number of at least 2, starting at 5; shown when **Subgroup** is left empty.
- **Lower limit**: a number, left empty at the start.
- **Target**: a number, left empty at the start.
- **Upper limit**: a number, left empty at the start.
- **Between σ from**: one of Moving range of means (the default), Variance components.
- **Within σ from**: one of Pooled SD (the default), Average range; shown when **Between σ from** is *Moving range of means*.

### Attribute capability

Capability of defectives or defects.

*In the samples:* Supplier lots (simulated).

- **Model**: one of Defectives (binomial) (the default), Defects (Poisson).
- **Count**: a column (continuous), required.
- **Units inspected**: one of From a column (the default), Same for every row.
- **Units column**: a column (continuous), required; shown when **Units inspected** is *From a column*.
- **Units per sample**: a number from 1 to 1000000000, starting at 100; shown when **Units inspected** is *Same for every row*.
- **Confidence**: a number from 0.5 to 0.999, starting at 0.95.

## Measurement systems

### Gauge R&R

Gauge repeatability and reproducibility (ANOVA).

*In the samples:* Gauge study (simulated), Weld pull test (simulated), Bore gauges (simulated).

- **Study**: one of Crossed (the default), Nested (destructive), Expanded.
- **Part**: a column (any), required.
- **Operator**: a column (any), required.
- **Measurement**: a column (continuous), required.
- **Run order**: a column (continuous).
- **Parts within operators**: a switch, off at the start; shown when **Study** is *Expanded*.
- **Two-factor interactions**: a switch, on at the start; shown when **Study** is *Expanded*.
- **Extra factors**: a list of rows, each with Column, Random, Nesting; shown when **Study** is *Expanded*.

*More:*

- **Tolerance**: a number of at least 0.000000000001, left empty at the start.
- **Study variation (× σ)**: a number from 1 to 10, starting at 6.
- **Pool interaction**: a switch, off at the start; shown when **Study** is *Crossed*.

### Bias and linearity

Gauge bias and linearity.

*In the samples:* Gauge linearity (simulated).

- **Reference value**: a column (continuous), required.
- **Measurement**: a column (continuous), required.
- **Confidence**: a number from 0.5 to 0.999, starting at 0.95.
- **Process variation (6σ)**: a number of at least 0.000000000001, left empty at the start.

### Gauge repeatability (Cg, Cgk)

Gauge repeatability (Cg, Cgk).

*In the samples:* Gauge repeatability (simulated).

- **Measurement**: a column (continuous), required.
- **Reference value**: a number, starting at 0.
- **Tolerance**: a number of at least 0.000000000001, starting at 1.
- **Direction**: a column (any).
- **Time or order**: a column (continuous).

*More:*

- **Share of tolerance K (%)**: a number from 1 to 100, starting at 20.
- **Spread L (σ)**: a number from 1 to 12, starting at 6.
- **Confidence**: a number from 0.5 to 0.999, starting at 0.95.
- **Drift**: a switch, on at the start.
- **Summary statistics**: any of N, Mean, Standard deviation, Standard error, Minimum, Median, Maximum, Range, 6 × SD, CV (%) (N, Mean, Standard deviation, Minimum, Maximum, Range at the start).

### Intraclass correlation

Intraclass correlation coefficients.

*In the samples:* Gauge study (simulated).

- **Part**: a column (any), required.
- **Operator**: a column (any), required.
- **Measurement**: a column (continuous), required.
- **Confidence**: a number from 0.5 to 0.999, starting at 0.95.
- **Increment**: a number of at least 0.000000000001, left empty at the start.

### Attribute agreement

Agreement of appraisers on categorical ratings (kappa).

*In the samples:* Visual inspection (simulated).

- **Part**: a column (any), required.
- **Appraiser**: a column (any), required.
- **Rating**: a column (any), required.
- **Trial**: a column (any).
- **Standard**: a column (any).
- **Categories**: one of By column type (the default), Ordered, Unordered.
- **Order (lowest first)**: levels of **Rating**; shown when **Categories** is *By column type* or is on.
- **Confidence**: a number from 0.5 to 0.999, starting at 0.95.

### Attribute gauge bias and repeatability

Attribute gauge study.

*In the samples:* Go/no-go gauge (simulated).

- **Rows**: one of Counts per part (the default), One per check.
- **Reference value**: a column (continuous), required.
- **Times accepted**: a column (continuous), required; shown when **Rows** is *Counts per part*.
- **Times checked**: a column (continuous), required; shown when **Rows** is *Counts per part*.
- **Result**: a column (any), required; shown when **Rows** is *One per check*.
- **Accepted result**: a level of **Times accepted**; shown when **Rows** is *One per check*.
- **Specification limit**: a number, starting at 0.

## Acceptance sampling plan

Acceptance sampling plans with OC, AOQ, ATI and ASN.

*In the samples:* Supplier lots (simulated).

- **Design**: one of Single (n, c) (the default), Double (n₁, c₁, n₂, c₂), Variables (k-method), None: compare plans.
- **σ**: one of Known (the default), Unknown; shown when **Design** is *Variables (k-method)*.
- **Second ÷ first sample**: a whole number from 1 to 5, starting at 2; shown when **Design** is *Double (n₁, c₁, n₂, c₂)*.
- **AQL p₁**: a number from 0.0001 to 0.9, starting at 0.01.
- **Producer's risk α**: a number from 0.001 to 0.49, starting at 0.05.
- **LTPD p₂**: a number from 0.0002 to 0.95, starting at 0.06.
- **Consumer's risk β**: a number from 0.001 to 0.49, starting at 0.1.
- **Lot size**: a whole number of at least 2, starting at 2000.
- **Model**: one of Binomial (the default), Hypergeometric, Poisson.
- **Plans to compare**: a list of rows, each with Type, n, c, n₁, c₁, n₂, c₂, k, σ.

## Problem-solving tools

### Analysis of means

Analysis of means for means, proportions and rates.

*In the samples:* Heat treatment (simulated).

- **Data**: one of Means (the default), Proportions, Rates.
- **Response**: a column (continuous), required.
- **Trials or exposure**: one of From a column (the default), Same for every row; shown when **Data** is *Proportions* or is *Rates*.
- **Size column**: a column (continuous), required; shown when **Trials or exposure** is *From a column*.
- **Size per row**: a number from 0.000000001 to 1000000000, starting at 50; shown when **Trials or exposure** is *Same for every row*.
- **Groups**: a column (any), required; shown when **Data** is *Means*.
- **Groups**: a column (any); shown when **Data** is *Proportions* or is *Rates*.
- **Second factor**: a column (any); shown when **Data** is *Means*.
- **Significance α**: a number from 0.0001 to 0.5, starting at 0.05.

### Pareto chart

Pareto chart of causes with an Other pool.

*In the samples:* Solder defects (simulated).

- **Category**: a column (any), required.
- **Frequency**: a column (continuous).
- **Chart by**: a column (any).

### Cause-and-effect diagram

Cause-and-effect (fishbone) diagram.

*In the samples:* Solder defects (simulated).

- **Effect**: text.
- **Branches, causes, sub-causes**: one or more columns (any), required.

### Multi-vari chart

Multi-vari chart of nested or crossed factors.

*In the samples:* Shaft diameters (simulated).

- **Response**: a column (continuous), required.
- **Factors (outermost first)**: one or more columns (any), required.
