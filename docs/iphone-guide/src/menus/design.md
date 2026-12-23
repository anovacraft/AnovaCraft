# Design

Planning an experiment and analysing its results.

## Making a design

Tap **New design** on the Projects tab. The designs are grouped:

- **Factorial**: every combination of each factor's levels, or a fraction
  of them.
- **Screening**: many factors in few runs, to find the few that matter
  (Plackett–Burman, definitive screening, and screening with categorical
  factors).
- **Response surface**: central composite and Box–Behnken designs, for
  finding the best settings once you know which factors matter.
- **Optimal**: designs built for your model (D-optimal, I-optimal, and
  split-plot designs when some factors are hard to change).
- **Space filling**: runs spread evenly through the region, for computer
  experiments.
- **Mixture**: blends whose parts add up to 100%.
- **Robust design** and **Gauge study worksheet**.

Type the factors (a name, low and high settings), choose the options,
and the preview under the form says how many runs the design has and what
it can estimate. **Create** opens the design as a new table with a run
order and an empty response column. *Try it:* **Central composite** with
three factors.

![Making a design](../images/iphone-design.png)

A table holding a design lists two more tools on its page: **Augment
design** adds runs to it (fold-over, centre, axial or optimal runs), and
**Simulate responses** fills the response with made-up values so you can
try the analysis before running the experiment.

## Analysing the results

Type the results into the response column, then **New analysis ▸
Design**:

- **Factorial analysis** finds which effects of a two-level experiment
  matter, with normal and interaction plots. *Try it:* sample *Filtration
  rate*.
- **Response surface** fits a curved model, finds the best settings and
  draws the surface. *Try it:* sample *Reaction yield*.
- **Mixture model** fits blends and draws the triangle plot. *Try it:*
  sample *Yarn elongation*.
- **Declare table as design** marks a table you made yourself as a design.
- **Evaluate design** shows a design's power, prediction variance and
  aliasing before you run it. *Try it:* sample *Design comparison*.
- **Screen many responses** fits the same model to many responses.
  *Try it:* sample *Transcript counts*.
- **Signal-to-noise analysis** analyses a robust design.
- **Propose next runs** suggests the next batch of runs toward your goals
  from the runs so far. *Try it:* sample *Reaction yield (simulated)*.
