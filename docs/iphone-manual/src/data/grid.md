# The data grid

**Data** on a table's page opens its rows in a grid that scrolls both
ways, loading a page of rows at a time, with the column names kept on top.
Each column's measurement level shows as an icon beside its name: a ruler
for continuous, a tag for nominal, a numbered list for ordinal. Excluded
rows are marked ⊘ and dimmed; selected rows are highlighted.

![The data grid](../images/iphone-data.png)

## Column charts

Above each column's name a small chart shows its values over the rows
analyses use: a histogram for a continuous column, level counts for a
categorical one, the values in row order for a date or time column. Tap a
bar to select its rows. **Column charts** in the Edit menu turns them off
or on.

## Editing cells

Tap a cell to open it in the edit bar above the keyboard (a number pad
with punctuation for numeric columns). **Return** stores the value and
moves down a row, the check button stores it and stays, and tapping
another cell stores it and moves there. Values are checked as on the
desktop: a numeric column refuses text, and in a column with value labels
typing a label stores the value it names. A formula column's cells cannot
be typed into; the bar shows the formula. **Whole text**, in the edit bar
or a held cell's menu, opens the value in a larger editor for long text
such as comments.

## Selecting rows and columns

Tap a row number to select that row (tap it again to clear it), or a
column name to select that column. **Select** in the bar under the grid
starts selecting several: each tap on a row number, a column name or a
cell adds its row or column to the selection or takes it away, until
**Done**. The bar counts what is selected; tap the count for **Select all
rows**, **Select all columns**, **Clear row selection** and **Clear column
selection**.

Selected rows are highlighted here and ringed in every plot of the table.
Forms opened next, for an analysis or a Data menu operation, start with
the selected columns in their main roles, in the order they were selected
(a model's response takes the first continuous one, its predictors the
rest; Sort sorts by them), and **Subset and sample** starts with the
selected rows.

## Rows and columns

Touch and hold a column's name for:

- **Edit column**: the name; the **Data type** (number, text, date, date
  and time, time of day, duration); the **Measurement level**; for a date
  or time column, **Display** (decimal places of seconds and the offset
  from UTC the values are shown at; values are stored in UTC) and **Swap
  day and month** (rereads dates written day first but read month first);
  the **Formula** (with the **Formula editor**, or **Keep values, remove
  formula**); **Value labels** (value → label; swipe one away to remove
  it); and **Delete column**. A column a report uses cannot be deleted
  until the report is removed; the editor lists those reports. A type
  change that leaves values it cannot convert says how many became
  missing and offers **Undo**.
- **Insert column before**, **Insert column after**, **Insert columns…**,
  **Insert formula column before** and **after**.
- **Delete column**, and **Delete selected columns** when several are
  selected.

Touch and hold a row number for the row commands, **Insert row above**,
**Insert row below**, **Insert rows…**, **Delete row** and, when several
rows are selected, **Delete selected rows**.

**+** in the toolbar adds at the end: **Add row**, **Add rows…**, **Add
column**, **Add columns…** and **Add formula column**. The "…" items ask
how many; for columns also a name (several are numbered from it: Rep 1,
Rep 2, …) and the data type.

Reports follow their columns when columns are inserted, deleted or
renamed, and formula columns recompute after every edit.

## Clipboard and blocks of cells

The Edit menu in the bar under the grid has **Cut**, **Copy**, **Copy with
column names**, **Paste**, **Clear**, **Fill down**, **Select all cells**,
**Clear cell selection**, **Delete selected rows**, **Delete selected
columns** and **Column charts**. They act on the block of cells; else on
the selected rows in the selected columns (every column when none is
selected); else on every row of the selected columns; else on the cell
being edited.

Touch and hold a cell for the same clipboard commands on that cell (or on
the block or selected rows it lies in), **Select cells to here** (the
block from the cell being edited to this one; hold another cell to move
its far corner) and **Whole text**.

Copy writes tab-separated text, which spreadsheets and Notes read as
cells. Paste reads tab- or comma-separated text with the top-left value at
the block's corner, the edited cell or the first selected row, adds rows
and columns at the end as needed, skips a first line that repeats the
column names, and refuses the whole paste when a value does not fit its
column. **Fill down** copies the top row of the cells into the rest.
Formula columns are left alone. Each of these is one step for Undo.

## Find and replace

The magnifying glass opens the find bar. Type the text and tap Search or
the down arrow to step to the next cell that contains it (across each
row, then down, wrapping round); **Aa** matches letter case. It searches
the selected columns, or every column when none is selected, and counts
the rows with a match; **Select rows** selects them. **Replace** changes
the found cell and moves on; **All** replaces every match at once (one
step for Undo) and says how many cells changed and how many could not
take the new text (letters in a numeric column, formula columns).

## Undo and redo

**Undo** and **Redo** in the toolbar (⌘Z, ⇧⌘Z) take back and repeat
changes, one list for the whole app in the order they were made; the
buttons name the step for VoiceOver. A table with changes not yet saved
shows as changed until it is saved.

## The bar under the grid

| Button | Opens |
|---|---|
| **Select** / **Done** | Select mode |
| The selection count | Select or clear all rows or columns |
| Edit (clipboard) | The Edit menu |
| Magnifying glass | Find and replace |
| **+** | New analysis, starting from the selection |
| Sliders | [The Data menu](data-menu.md) |
