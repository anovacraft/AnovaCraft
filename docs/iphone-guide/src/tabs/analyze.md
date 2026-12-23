# Analyze

The second tab is a short way to start an analysis. It lists every table
you have open; tap one and the list of analyses slides up. (The same list
opens from **New analysis** on a table's page and from **+** in the data
grid.)

## Choosing an analysis

![The list of analyses](../images/iphone-analyses.png)

The analyses are grouped as **Describe**, **Compare**, **Model**,
**Multivariate**, **Design**, **Quality**, **Reliability**, **Series and
Signals** and **Visualize**, with how many each holds. Tap a group to see
its analyses, each with a line saying what it does. **Search analyses**
at the top finds one by name or by what it does: try "forecast" or
"outlier".

The **Analyses** chapter of this guide has a page per group.

## The form

Each analysis opens a short form:

- **Columns.** Tap a column field to pick a column. Each column shows its
  kind with an icon: a ruler for measurements (continuous), a tag for
  categories (nominal), a numbered list for ordered categories (ordinal).
  Fields that take several columns number them in the order you tap.
- **Choices, numbers and switches** for the analysis's options. Options
  most people leave alone are in their own group lower down.
- **Effects** (in model forms): the terms of the model. Picking predictors
  adds their main effects; **Add every two-way interaction**, **Add
  squares** and **Cross columns** build more.
- **Run analysis** at the bottom. It is greyed until every required field
  is filled.

If you selected columns or rows in the data before opening the form, the
form starts with them filled in.

The form's **⋯** has **Copy script** (the lines that run this analysis
from a script), **Show in report…** (choose the report's optional parts
before it runs) and **Recode values…** (tidy a column's values without
leaving the form).

The report opens when the analysis has run and is added to the table's
reports. Every analysis runs exactly as the desktop app runs it, with the
same defaults for anything the form leaves out. See
[Reports](reports.md).
