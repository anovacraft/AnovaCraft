# Data

Tap **Data** on a table's page to see its rows and columns as a grid. It
scrolls both ways and keeps the column names on top. Each column name has
an icon for its kind: a ruler for measurements, a tag for categories, a
numbered list for ordered categories.

![The data grid](../images/iphone-data.png)

## Typing values

Tap a cell. A bar above the keyboard shows the column, the row and the
value; type and tap Return to store it and move down a row. **Whole text**
shows a long value in full. A value that does not fit the column (letters
in a number column) is refused with a message. A cell of a formula column
shows its formula instead.

The toolbar at the top has **Undo** and **Redo** (the last 500 changes,
including the Data menu's) and **+**: **Add row**, **Add rows…**, **Add
column**, **Add columns…** and **Add formula column**.

## Columns and rows

Touch and hold a column name for **Edit column** (name, kind, how dates
show, a formula, value labels), inserting columns before or after it,
inserting formula columns, and **Delete column**. A column that a report
uses cannot be deleted until the report is removed.

Touch and hold a row number to insert rows above or below it or delete
it.

## Selecting

Tap a row number to select that row, or a column name to select that
column. **Select** in the bar at the bottom turns on Select mode, where
each tap adds a row or column to the selection or takes it away; **Done**
ends it. The bar shows what is selected; tap that to select all rows or
columns or clear them.

- **Selected rows** are highlighted, and every plot of the table rings
  them. Selecting points in a plot selects the same rows here.
- **Selected columns** fill the main fields of the next analysis form you
  open, so selecting *Height* and *Weight* and tapping **+** starts an
  analysis with them.

Touch and hold a cell to select a block of cells from it, or to cut, copy,
paste, clear or fill down.

## The bottom bar

From left to right: **Select**, what is selected, the **Edit** menu (cut,
copy with or without column names, paste, clear, fill down, delete the
selected rows or columns, and **Column charts**), **Find and replace**
(the magnifying glass), **New analysis** (+) and the **Data** menu (the
sliders).

**Column charts** draws a small histogram or bar chart above each column
name; tapping a bar selects its rows.

## Row states

The **⋯** at the top right holds what can be done to the selected rows:

- **Exclude selected rows**: analyses leave them out (every report
  recomputes). The row number shows a mark. **Include all rows** brings
  them back.
- **Hide selected rows**: plots leave them out; analyses still use them.
  **Show all rows** brings them back.
- **Clear selection** and **Invert selection**.

The same items are in every report's and plot's **⋯** menu.

## The Data menu

The sliders button opens the Data menu as a sheet over the grid:

- **Rename table**.
- **Row states**: the rows counted as selected, excluded and hidden, with
  **Select rows where** (choose rows by conditions or a formula) and
  **Colour and marker by column** (colour points in every plot by a
  column).
- **Row subsets**: save the selection as a named subset, and choose which
  subset analyses use.
- **Rows**: **Sort**, **Remove duplicates**, **Subset and sample**, and
  **Use row as column names** (for a file whose names sat in a later row).
- **Reshape**: **Stack columns** (wide to long), **Unstack by label**
  (long to wide), **Transpose** and **Distance matrix**.
- **Merge**: **Combine rows** (append another table's rows) and **Join**
  (match rows of another table by key columns).
- **Summarize by group**, **Recode values** (rename, merge or tidy a
  column's values), **Value labels** (show "Male" for 1),
  **Impute missing values**, **New random column** and **New rank
  column**.

Operations that make a new table show a preview first. The new table
remembers where it came from: when the source changes, its Data menu
offers **Update from sources**. A table read from the web or a database
offers **Refresh from source**.
