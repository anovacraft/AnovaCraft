# Designs

Every design **New design** makes, and the two that work on a design in an open table (**Augment design** and **Simulate responses**, listed on the table's page under *Design*). See [Designing experiments](designs.md) for how the design screen works.

Each entry gives the design's fields in the order its screen shows them; fields under *More* sit in a group of their own. A list of factors takes a row per factor.

## Factorial

### Full factorial (2 levels)

Every combination of low and high settings.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Center points**: a whole number from 0 to 50, starting at 0.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### Full factorial (3 levels)

Every combination of three levels.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### Fractional factorial

A fraction of the two-level factorial, with its resolution.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Fraction**: one of 1/2 (the default), 1/4, 1/8, 1/16, 1/32, 1/64.
- **Center points**: a whole number from 0 to 50, starting at 0.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### Full factorial (mixed levels)

Every combination of each factor's levels.

- **Factors**: a list of rows, each with Name, Lowest, Highest, Levels.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

## Screening

### Plackett–Burman

Two-level screening in a multiple of 4 runs.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Center points**: a whole number from 0 to 50, starting at 0.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### Definitive screening

Three-level screening with main effects clear of interactions and curvature.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Extra runs**: a whole number from 0 to 40, starting at 0.
- **Center runs**: a whole number from 0 to 50, starting at 1.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### Screening with categorical factors

Two-level continuous and categorical factors, chosen by coordinate exchange.

- **Factors**: a list of rows, each with Name, Type, Levels, Low (−1), High (+1).
- **Model**: one of Main effects (the default), Main effects and two-factor interactions.
- **Runs**: one of Default (the default), or *Number* with a whole number from 1 to 500, starting at 12 typed.

*More:*

- **Random starts**: a whole number from 1 to 500, starting at 20.
- **Search seed**: a whole number of at least 0, starting at 1.
- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

## Response surface

### Central composite

Factorial, axial and center points for a quadratic surface.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Axial distance α**: one of Rotatable (the default), Spherical (√k), Face-centered (1), or *Custom* with a number from 0.1 to 10, starting at 1.5 typed.
- **Inscribed (axial points within the limits)**: a switch, off at the start; shown when **Axial distance α** is *Rotatable* or is *Spherical (√k)* or is typed.
- **Center points**: one of Default (the default), or *Number* with a whole number from 0 to 50, starting at 0 typed.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### Box–Behnken

Three-level response surface that avoids the corners.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Center points**: one of Default (the default), or *Number* with a whole number from 0 to 50, starting at 0 typed.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

## Optimal

### D-optimal (coordinate exchange)

Most precise coefficients for your model.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Model**: one of Main effects and interactions (the default), Main effects, Quadratic, or *Formula* with text typed.
- **Runs**: a whole number from 1 to 500, starting at 12.
- **Constraints (one per line)**: words, separated by commas.

*More:*

- **Random starts**: a whole number from 1 to 500, starting at 20.
- **Search seed**: a whole number of at least 0, starting at 1.
- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### I-optimal (coordinate exchange)

Most precise predictions for your model.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Model**: one of Main effects and interactions (the default), Main effects, Quadratic, or *Formula* with text typed.
- **Runs**: a whole number from 1 to 500, starting at 12.
- **Constraints (one per line)**: words, separated by commas.

*More:*

- **Random starts**: a whole number from 1 to 500, starting at 20.
- **Search seed**: a whole number of at least 0, starting at 1.
- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### Split-plot (hard-to-change factors)

D-optimal design with hard-to-change factors fixed within whole plots.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1), Changes.
- **Model**: one of Main effects and interactions (the default), Main effects, Quadratic, or *Formula* with text typed.
- **Runs**: a whole number from 1 to 500, starting at 16.
- **Whole plots**: a whole number from 1 to 500, starting at 4.
- **Subplots (with very hard factors)**: a whole number from 1 to 500, starting at 8.
- **Variance ratio η (whole plot ÷ run)**: a number from 0 to 100, starting at 1.
- **Variance ratio (subplot ÷ run)**: a number from 0 to 100, starting at 1.

*More:*

- **Random starts**: a whole number from 1 to 500, starting at 20.
- **Search seed**: a whole number of at least 0, starting at 1.
- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

## Space filling

### Latin hypercube (maximin)

Each factor once in each slice of its range, spread apart.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Runs**: a whole number from 2 to 1000, starting at 30.
- **Search seed**: a whole number of at least 0, starting at 1.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### Maximin distance

Runs as far apart as possible.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Runs**: a whole number from 2 to 1000, starting at 30.
- **Search seed**: a whole number of at least 0, starting at 1.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### Minimax distance

No part of the region far from a run.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Runs**: a whole number from 2 to 1000, starting at 30.
- **Search seed**: a whole number of at least 0, starting at 1.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

### Uniform (centered L2 discrepancy)

A lattice spread as evenly as possible.

- **Factors**: a list of rows, each with Name, Low (−1), High (+1).
- **Runs**: a whole number from 2 to 1000, starting at 30.
- **Search seed**: a whole number of at least 0, starting at 1.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Factor columns in**: one of Actual units (the default), Coded units (−1 … +1).
- **Response column**: text, starting as “Y”.

## Mixture

### Simplex lattice

Blends in steps of 1/m, for the Scheffé model of degree m.

- **Components**: a list of rows, each with Name.
- **Lattice degree m**: a whole number from 1 to 6, starting at 2.
- **Add the overall centroid**: a switch, off at the start.
- **Axial check blends**: a switch, off at the start.
- **Replicates**: a whole number from 1 to 10, starting at 1.
- **Components in**: one of Proportions (sum 1) (the default), Percentages (sum 100), Amounts.
- **Amounts sum to**: a number from 0.000000001 to 1000000000000, starting at 1000; shown when **Components in** is *Amounts*.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Response column**: text, starting as “Y”.

### Simplex centroid

Equal parts of every subset of components.

- **Components**: a list of rows, each with Name.
- **Axial check blends**: a switch, off at the start.
- **Replicates**: a whole number from 1 to 10, starting at 1.
- **Components in**: one of Proportions (sum 1) (the default), Percentages (sum 100), Amounts.
- **Amounts sum to**: a number from 0.000000001 to 1000000000000, starting at 1000; shown when **Components in** is *Amounts*.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Response column**: text, starting as “Y”.

### Extreme vertices

Corners of a region with lower and upper bounds per component.

- **Components**: a list of rows, each with Name, Lower bound, Upper bound (empty: the total).
- **Add centroids of**: one of Edges (the default), None, Edges and faces.
- **Add the overall centroid**: a switch, on at the start.
- **Axial check blends**: a switch, off at the start.
- **Replicates**: a whole number from 1 to 10, starting at 1.
- **Components in**: one of Proportions (sum 1) (the default), Percentages (sum 100), Amounts.
- **Amounts sum to**: a number from 0.000000001 to 1000000000000, starting at 1000; shown when **Components in** is *Amounts*.

*More:*

- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.
- **Response column**: text, starting as “Y”.

## Robust design (orthogonal arrays)

Control factors in an inner array crossed with noise factors in an outer array.

- **Inner array**: one of L8 (2⁷), 8 runs (the default), L4 (2³), 4 runs, L9 (3⁴), 9 runs, L12 (2¹¹), 12 runs, L16 (2¹⁵), 16 runs, L18 (2¹ × 3⁷), 18 runs, L27 (3¹³), 27 runs.
- **Control factors**: a list of rows, each with Name, Levels.
- **Outer array of noise factors**: a switch, on at the start.
- **Outer array**: one of L4 (2³), 4 runs (the default), L8 (2⁷), 8 runs, L9 (3⁴), 9 runs, L12 (2¹¹), 12 runs, L16 (2¹⁵), 16 runs, L18 (2¹ × 3⁷), 18 runs, L27 (3¹³), 27 runs; shown when **Outer array of noise factors** is on.
- **Noise factors**: a list of rows, each with Name, Levels; shown when **Outer array of noise factors** is on.
- **Response columns**: a whole number from 1 to 50, starting at 3; shown when **Outer array of noise factors** is off.

*More:*

- **Response name**: text, starting as “Y”.
- **Randomize run order**: a switch, off at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.

## Gauge study worksheet

Randomized runs for a crossed or nested gauge study.

- **Layout**: one of Crossed (every operator, every part) (the default), Nested (own parts).
- **Parts**: a whole number from 2 to 500, starting at 10.
- **Operators**: words, separated by commas.
- **Measurements per part and operator**: a whole number from 1 to 20, starting at 3.
- **Measurement column**: text, starting as “Measurement”.

*More:*

- **Run order**: one of Random within each replicate (the default), Completely random, Standard order.
- **Seed**: a whole number of at least 0, starting at 1; shown when **Run order** is *Random within each replicate* or is *Completely random*.

## This table

### Augment design

Add fold-over, center, axial, D-optimal runs or whole plots, as a new table.

- **Factors**: a list of rows, each with Column, Low (−1), High (+1).
- **Responses**: one or more columns (continuous).
- **Add**: one of Fold over (the default), Center runs, Axial runs, D-optimal runs, New whole plots.
- **Fold on (empty: every factor)**: a column (any); shown when **Add** is *Fold over*.
- **Center runs**: a whole number from 1 to 50, starting at 3; shown when **Add** is *Center runs*.
- **Axial distance α**: a number from 0.1 to 10, starting at 1; shown when **Add** is *Axial runs*.
- **Center runs**: a whole number from 0 to 50, starting at 2; shown when **Add** is *Axial runs*.
- **Model**: one of Main effects and interactions (the default), Main effects, Quadratic, or *Formula* with text typed; shown when **Add** is *D-optimal runs* or is *New whole plots*.
- **Runs to add**: a whole number from 1 to 500, starting at 4; shown when **Add** is *D-optimal runs*.
- **Constraints (one per line)**: words, separated by commas; shown when **Add** is *D-optimal runs*.
- **Whole plot column**: a column (any), required; shown when **Add** is *New whole plots*.
- **Whole plots to add**: a whole number from 1 to 100, starting at 2; shown when **Add** is *New whole plots*.
- **Runs in each**: a whole number from 1 to 100, starting at 4; shown when **Add** is *New whole plots*.
- **Variance ratio η**: a number from 0 to 100, starting at 1; shown when **Add** is *New whole plots*.

*More:*

- **Random starts**: a whole number from 1 to 500, starting at 20; shown when **Add** is *D-optimal runs* or is *New whole plots*.
- **Search seed**: a whole number of at least 0, starting at 1; shown when **Add** is *D-optimal runs* or is *New whole plots*.
- **Randomize run order**: a switch, on at the start.
- **Run order seed**: a whole number of at least 0, starting at 1; shown when **Randomize run order** is on.

### Simulate responses

Made-up responses from random coefficients, to try the analysis first.

- **Factors**: a list of rows, each with Column, Low (−1), High (+1).
- **Model**: one of Main effects and interactions (the default), Main effects, Quadratic, or *Formula* with text typed.
- **Responses**: a whole number from 1 to 1000, starting at 1.
- **Column name**: text, starting as “Simulated Y”.
- **Interactions active**: one of More often with active parents (the default), Only when every parent is active, Whatever the parents.

*More:*

- **Seed**: a whole number of at least 0, starting at 1.
- **Main effect active (probability)**: a number from 0 to 1, starting at 0.25.
- **SD of an active coefficient**: a number from 0 to 1000000, starting at 2.
- **SD of an inactive coefficient**: a number from 0 to 1000000, starting at 0.
- **Noise SD**: a number from 0 to 1000000, starting at 1.
- **Intercept**: a number, starting at 0.
