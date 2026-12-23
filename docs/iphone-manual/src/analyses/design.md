# Design

Analyses of designed experiments. The designs themselves are made from **New design** on the Projects tab (see [Designing experiments](designs.md)).

Each entry gives what the analysis does, samples that come with a report of it (in **Sample data**), and its form's fields in the order the form shows them. Fields under a heading such as *Options* sit in a group of their own further down the form; a field shown only for some choices says when it appears. Anything the form leaves out takes the same default as the desktop app's dialog.

## Factorial analysis

Analyze a two-level factorial or screening design: effects, half-normal plot.

*In the samples:* Filtration rate (Montgomery), Coating thickness (simulated).

- **Response**: a column (any), required.
- **Response type**: one of Continuous (the default), Binary, Count.
- **Factors**: a list of rows, each with Column, Low (−1), High (+1).
- **Model terms**: one of Every estimable interaction (the default), Up to two-factor interactions, Up to three-factor interactions, Main effects, or *Formula* with text typed.

*More:*

- **Significance level α**: a number from 0.001 to 0.4, starting at 0.05.
- **Plots show**: one of Data means (the default), Model predictions.
- **Cube plot factors**: one or more columns (any).

## Response surface

Second-order response surface with canonical analysis and stationary point.

*In the samples:* Reaction yield.

- **Response**: a column (continuous), required.
- **Factors**: one or more columns (continuous), required.

## Mixture model

Scheffé mixture models with trace and ternary plots.

*In the samples:* Yarn elongation.

- **Response**: a column (continuous), required.
- **Components**: 2 or more columns (continuous), required.
- **Scheffé model**: one of Quadratic (the default), Linear, Special cubic.

## Declare table as design

Declare a table as a designed experiment (factors, responses, plots).

*In the samples:* Moulding shrinkage (simulated), Furnace coatings (simulated).

- **Factors**: a list of rows, each with Column, Low (−1), High (+1).
- **Responses**: one or more columns (continuous).

*Split plot:*

- **Whole plots**: a column (any).
- **Subplots**: a column (any); shown when **Whole plots** is filled in.
- **Model**: text; shown when **Whole plots** is filled in.

## Evaluate design

Evaluate a design: power, prediction variance, aliasing, correlations.

*In the samples:* Design comparison (planned).

- **Factors**: a list of rows, each with Column, Low (−1), High (+1).
- **Model**: one of Two-factor interactions (the default), Main effects, Quadratic, or *Formula* with text typed.
- **Compare designs by**: a column (any).
- **Anticipated coefficients (σ)**: numbers, separated by commas or spaces.
- **Significance level α**: a number from 0.001 to 0.5, starting at 0.05.

*More:*

- **Region constraints**: text.
- **Alias terms**: text.

## Screen many responses

Screen many responses against factors with false discovery rate control.

*In the samples:* Transcript counts (simulated).

- **Responses**: one or more columns (continuous), required.
- **Factors**: one or more columns (any), required.
- **Screen each level of**: a column (any).
- **Model**: one of Linear model (the default), Poisson regression, Negative binomial regression, Kruskal–Wallis.
- **False discovery rate**: one of Benjamini–Hochberg (the default), Benjamini–Yekutieli, Storey q-values.
- **Significance level α**: a number from 0.0001 to 0.5, starting at 0.05.
- **Order tables by**: one of Smallest p-value (the default), Largest effect, Column order.

## Signal-to-noise analysis

Orthogonal-array signal-to-noise ratios.

*In the samples:* Moulding shrinkage (simulated).

- **Control factors**: one or more columns (any), required.
- **Responses**: one or more columns (continuous), required.
- **Ratio**: one of Smaller the better (the default), Larger the better, Nominal the best (mean²/variance), Nominal the best (variance only).

## Propose next runs

Propose next runs from a Gaussian-process model toward a goal.

*In the samples:* Reaction yield (simulated).

- **Responses**: one or more columns (continuous), required.
- **Factors**: one or more columns (any), required.
- **Goals**: a list of rows, each with Goal, Target, Desirability low, Desirability high, Importance.
- **Round**: a column (continuous).
- **Constraints**: text.

*Next runs:*

- **Runs to propose**: a whole number from 1 to 24, starting at 4.
- **Criterion**: one of Expected improvement (the default), Upper confidence bound.
- **Standard errors**: a number from 0 to 10, starting at 2; shown when **Criterion** is *Upper confidence bound*.

*Stop rule:*

- **Stop when the best reaches**: a number, left empty at the start.
- **Stop when improvement is below (fraction)**: a number from 0 to 0.5, starting at 0.01.

*More:*

- **Search ranges**: pairs of numbers (Low, High).
- **Kernel**: one of Matérn 5/2 (the default), Squared exponential.
- **Nugget**: a number from 0 to 10, left empty at the start.
- **Starts**: a whole number from 1 to 50, starting at 5.
- **Candidates**: a whole number from 100 to 100000, starting at 2000.
- **Seed**: a whole number of at least 0, starting at 1.
