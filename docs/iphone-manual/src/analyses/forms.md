# Running an analysis

## The list of analyses

**New analysis** on a table's page, **+** under the data grid, and a
table in the **Analyze** tab all open the list of analyses for that
table. It lists the groups (**Describe**, **Compare**, **Model**,
**Multivariate**, **Design**, **Quality**, **Reliability**, **Series and
Signals**, **Visualize**) with the number of analyses in each; a group
lists its analyses under its section headings, each with a line saying
what it does. **Search analyses** matches names and descriptions across
all groups. **Cancel** closes the list.

The pages after this one list every analysis of each group with every
field of its form.

![The list of analyses](../images/iphone-analyses.png)

## The form

Every analysis the engine runs has a form, described by the engine
itself, with the same settings and defaults as the desktop app's dialog.
Fields come in groups: the first holds the columns and main choices;
groups such as *Options* or *More* follow under their headings. A field
that matters only for some choices appears only when they are made.
Optional fields say *(optional)*.

| Field | How it is set |
|---|---|
| A column | Tap to pick from the columns of the levels the role accepts (a measurement role lists continuous columns, a grouping role categorical ones) |
| Several columns | Tap to pick; each is numbered in the order tapped, and the order matters where the analysis uses it |
| A number, text or a list of numbers | Typed in place |
| A choice | A menu of the choices |
| Several choices | A list to tick |
| A choice or a typed value | A menu whose last entry lets you type the value |
| Words, pairs, rows of numbers, a grid | Typed in a box, entries separated by commas (rows by lines) |
| Per column, a value per column, an order, a matrix | A page listing the columns chosen in the field it depends on |
| Levels | The levels of the chosen column, to pick one or several |
| A switch | On or off; some switches show a group of settings below them |
| A list of rows | A page of rows (**Add** adds one, swipe to remove), each a small form, such as a design's factors |
| Effects | See below |

**Run analysis** (⌘↩) is enabled once every required field is filled.
The engine checks each column against its role and says what is wrong
under the form if a value does not fit. The report opens when the
analysis has run, and is added to the table's reports, marked **New**
until the project is saved.

### Effects

Model forms have an **Effects** field built from the predictors. Left
alone, the model has each predictor's main effect. Its page lists the
effects (swipe one away to remove it) and has **Add every two-way
interaction**, **Add squares** and **Main effects only**; under **Cross
columns**, tick two or more columns and tap **Add A × B** to add their
interaction. The analysis keeps the hierarchy principle: an interaction
or a power brings in its lower-order effects, and reports note any that
are missing.

### Starting from the selection

Columns selected in the data grid fill the form's main roles in the
order they were selected (a model's response takes the first continuous
one and its predictors the rest), and selected rows start a row choice
such as **Subset and sample**'s.

## The form's ⋯ menu

- **Copy script** copies the analysis as a script line with the form's
  settings, to run it from a script or notebook.
- **Show in report…** sets the report's *Show in report* switches (extra
  tables, plots and tests) before it runs; **Reset** returns them to the
  defaults.
- **Recode values…** opens the Data menu's recode without leaving the
  form.

## Curve templates

**Model ▸ Nonlinear regression** starts with **Curve templates**: assay,
growth, binding and kinetics templates, each with its equation, its
**Columns** (with the **Dilution factor** and **Standard preparation**
where an assay needs them), **Constants**, **Parameters** (start values
and bounds, each optionally **Shared across data sets**), the **Fit**
(**Weights**: *Equal*, *1 / Y²*, *1 / Y* or *From a column*;
**Confidence** 90%, 95% or 99%; **Profile likelihood intervals**) and the
**Acceptance of the standards**. **Fit curve** adds the template's report.

## Bootstrap

A report table's ⋯ has **Bootstrap…**: choose its **Columns** and
**Rows**, the number of replicates, the **Confidence level** and the
seed, and **Run** adds a bootstrap report (bias, standard error,
percentile and BCa intervals for every number of the table), shown at
once.
