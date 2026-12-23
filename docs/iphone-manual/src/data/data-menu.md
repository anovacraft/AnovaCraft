# The Data menu

The sliders button under the grid opens the Data menu over the lower half
of the grid; the grid above it can still be scrolled and selected, and the
sheet pulls up to full height. **Done** closes it.

## At the top

- A table made by an operation shows what it was **Made from**. When a
  source has changed since, it says **Changed since** and which, and
  **Update from sources** makes it again (rows from one source row keep
  its exclusion, hiding and colour).
- A table read from the web or a database has **Refresh from source**.
- **Rename table**.

## Row states

**Select all rows**, **Clear selection**, **Invert selection**, **Select
rows where** (conditions on columns, or a formula such as `Height > 10 &&
Group == "A"`, to **Replace**, **Add to** or **Take from** the selection),
**Exclude selected rows from analyses**, **Include selected rows in
analyses**, **Include all rows in analyses**, **Select excluded rows**,
**Hide selected rows in plots**, **Show selected rows in plots**, **Show
all rows in plots**, and **Colour and marker by column** (one colour and
marker per level, or a colour ramp for a numeric column, with its key;
**Clear row colours and markers** removes them). The footer counts the
rows, selected, excluded and hidden.

*Excluded* rows are left out of every analysis, and every report
recomputes. *Hidden* rows are left out of plots but still analysed.
The same row commands are in the grid's ⋯ and under **Rows** in
every report and plot menu.

## Row subsets

**Save selection as subset** names the selected rows. **Analyses use**
picks *All rows* or one subset, and every report recomputes on it. For
the active subset: **Select the subset's rows**, **Replace with the
selection**, **Rename subset** and **Delete subset**.

## Operations

| Group | Items |
|---|---|
| Rows | **Sort**, **Remove duplicates**, **Subset and sample**, **Use row as column names** (select that one row first) |
| Reshape | **Stack columns**, **Unstack by label**, **Transpose**, **Distance matrix** |
| Merge | **Combine rows**, **Join** |
| More | **Summarize by group**, **Recode values**, **Value labels**, **Impute missing values**, **New random column**, **New rank column** |

Each operation's form has the desktop dialog's settings and defaults (see
[Data operations](operations.md) for every field), and **Preview** shows
the first rows of the result before it is made. A new table opens beside
its source in the same project.

**Join** pairs key columns (**Add a key pair**), chooses which rows to
**Keep** (*Matched rows only*, every row of either table, or of both) and
can **Check that keys are** *Many to one* or *One to one*. **Combine
rows** appends the rows of any other open tables, matching columns by
name.

**Recode values** lists each distinct value of a column with its count
and a **New value**: values given the same new value are merged, and a
blank one makes them missing. **Change all new values** can trim spaces
or change case for all. **Replace the values in place**, or give a **New
column name**.

**Value labels** gives each value of a column a label (shown in reports
and the grid in place of the value); **Save labels** keeps them and
**Remove all labels** removes them.

**Impute missing values** opens the imputation analysis's form.
