# Formula functions

A formula column computes its values from the other columns, one row at a
time, and recomputes them whenever the data change. Make one with **New
formula column** in the Scripts tab, **Add formula column** under the
grid's **+**, or **Insert formula column** on a column's menu (see
[Scripts, notebooks and formula columns](../more/scripts.md#formula-columns)).
Formulas are Rhai expressions, the same as on the desktop.

### Prediction formulas

A model report's **Save to the table** (in its ⋯ menu) offers **Save
prediction formula**, which adds a formula column holding the model's
equation (see [Save to the table](../reports/menus.md#save-to-the-table)).
It gives the same values as the saved predicted values, but keeps working
as the data change: edit a predictor or add a row and its prediction
updates.

<!-- The rest of this page is docs/formulas.md from "Writing formulas" on,
     included so there is one source. -->
{{#include ../../../formulas.md:iphone}}
