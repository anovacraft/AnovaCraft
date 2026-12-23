# Designing experiments

## New design

**New design** on the Projects tab lists every design the desktop's
Design menu creates, in the same groups:

- **Factorial**: two-level, three-level, fractional and mixed-level
  factorials.
- **Screening**: Plackett–Burman, definitive screening and screening with
  categorical factors.
- **Response surface**: central composite and Box–Behnken.
- **Optimal**: D-optimal, I-optimal and split-plot designs.
- **Space filling**: Latin hypercube, maximin, minimax and uniform
  designs.
- **Mixture**: simplex lattice, simplex centroid and extreme vertices.
- **Robust design (orthogonal arrays)** and **Gauge study worksheet**.

![A design](../images/iphone-design.png)

Each design's screen has its dialog's settings and starting values:

- **Factors** as a list of rows: a name, the low and high settings, and
  the levels, type or how hard to change where the design needs them. Tap
  a factor to edit it, **Add** for another, swipe one away to remove it.
- The design's own options (resolution, centre points, axial distance,
  the model for an optimal design, runs and seed for a space-filling
  design, and so on).
- Under *More*: run order (randomized, with its seed), units and the
  response column's name.

Below the settings, the design is previewed as they change: its
description and run count and the notes the desktop's preview gives
(resolution and aliasing, efficiencies, the Scheffé models a mixture
supports, and for a definitive screening design the *Compare run sizes*
table). **Create** opens the design as a new table, the same table the
desktop dialog makes with the same settings (a split-plot design with its
declared plots and mixed-model script, an optimal design built within
constraints with its evaluation).

[Designs](design-list.md) lists every design with every field.

## Working on a design

A table holding a design lists, under **Design** on its page:

- **Augment design**: fold-over, centre, axial or D-optimal runs, or new
  whole plots, as a new table.
- **Simulate responses**: made-up responses from random coefficients, to
  try the analysis before running the experiment. It adds the simulated
  columns to the table and opens their true coefficients as a new table.

## Analysing the experiment

Type the results into the response column, then use the
[Design](design.md) analyses: factorial analysis, response surface,
mixture model, design evaluation, screening of many responses,
signal-to-noise analysis and **Propose next runs**, or a
[linear model](model.md).
