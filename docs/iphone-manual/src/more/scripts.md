# Scripts, notebooks and formula columns

The **Scripts** tab holds everything the desktop's Scripts menu does.
Scripts are written in [Rhai](https://rhai.rs/book/), a small language
with JavaScript-like syntax (`let`, `fn`, `if`, `for … in`, closures
`|x| x + 1`, arrays `[1, 2]`, object maps `#{ a: 1 }`, template strings).
A script calls the app's own operations: an analysis run from a script is
the same request a form makes and gives the same report. Scripts written
on the phone run on the desktop and the other way round. Every function
is listed in [Scripting functions](../reference/scripting.md).

```rhai
let t = current_table();
let r = t.analyze("linear_model", #{
    response: "Height",
    predictors: ["Fertilizer", "Light hours"],
});
print(`R² = ${r.value("Fit Statistics", "R²")}`);
```

## Recording

**Record actions** follows everything done on the phone (opening files
and samples, analyses, data and row-state changes, closing and saving);
the tab shows ● while recording. **Stop recording** opens the script that
repeats it in the editor.

## The script editor

**New script** (or **Run script** on a table's page, which runs on that
table) opens the editor: Rhai with highlighting, line numbers and the
bracket matching the one at the cursor tinted.

- A bar above the keyboard completes script functions (with their
  signatures) and, inside quotes, the current table's column names; with
  nothing to complete it offers brackets, quotes and `#{`.
- Tap ⊟ beside a line that opens a `{ … }` block to fold it (it shows as
  `{…}`) and ⊞ to unfold it; ⋯ ▸ **Fold** has **Fold all blocks** and
  **Unfold all**.
- ⋯ ▸ **Find and replace** searches with **Match case**, **Whole names**,
  **Replace** and **All**.
- The play button runs the script; touch and hold it for **Run
  selection** (only the selected lines, keeping their line numbers). The
  square stops a run.
- **Runs on** under the title names the table `current_table()` returns;
  tap it to pick another open table.
- The output under the editor shows printed lines, what the run changed
  and how long it took; an error names its line, marks it in the margin
  and goes there when tapped. ⋯ ▸ **Show output**, **Hide output** and
  **Clear output**.

The script runs in the background on the open tables. Its data edits
merge as one change, its reports and row states are applied, and tables
it shows open as documents of their own. A table edited while the script
ran keeps its edits and the script's version opens as a new table.

## Saving and keeping scripts

- ⋯ ▸ **Save** and **Save as…** write the script to the scripts folder
  (*On My iPhone ▸ AnovaCraft ▸ Scripts* in Files). Text not saved yet is
  kept as a draft and is there again when the script is opened next;
  leaving an unsaved script asks **Save**, **Don't save** or **Cancel**.
- **Open from Files** copies a `.rhai` file into the folder, and ⋯ ▸
  **Share…** sends the file.
- ⋯ ▸ **Keep in project…** stores the script in an open project file,
  optionally **Offer to run when the project opens**: opening such a
  project asks **Run**, **Show in Scripts** or **Don't run**. Keeping one
  under the name of another asks before it replaces it.

The tab lists the scripts folder and, under **Kept in** each project, its
scripts. Touch and hold a script to **Run** it, keep it in a project or
switch its offer to run on open; swipe left to delete or remove it.

## Running over a folder

**Run script over a folder** runs a script from the scripts folder once
for each data file in a folder picked in Files (optionally only **Files
matching** a pattern such as `*.csv`), shows what each run prints as it
comes, can **Stop after this file**, and opens what the runs returned as
a table, *Batch results*.

## Notebooks

**Notebooks** lists the notebooks of the open projects; **New notebook**
adds one to a chosen project. A notebook has text cells and code cells.

- Code cells run with their ▶ (or ⋯ ▸ **Run and go to next**), or all of
  them with ▶ in the bar; they share variables and functions until ⋯ ▸
  **Restart**.
- Each code cell shows its run number and outputs: printed lines, errors
  (tap to go to the line), its value (a table as its first 50 rows, rows
  of maps as a table, a map as names and values), the reports it added
  (tap to open) and what it changed.
- Text cells show lines starting with `#` as headings; **Edit** changes
  them.
- A cell's ⋯ has **Run**, **Run and go to next**, **Change to text** or
  **Change to code**, **Add code cell below**, **Add text cell below**,
  **Move up**, **Move down** and **Delete cell**.
- The notebook's ⋯ has **Restart**, **Clear outputs**, **Copy as one
  script**, **Open as script**, **Rename…** and **Delete notebook**.

A project file's notebooks are saved back into it as they change; a
notebook of a data file that is not a project lasts while it is open.

## Formula columns

A formula column computes its values from other columns, one row at a
time, and recomputes whenever the data change. **New formula column**
(the Scripts tab, the grid's **+**, or a column's **Insert formula
column**) opens the formula editor:

- the column's **Name** and the **Formula**;
- **Columns** and **Functions** browsers that insert at the cursor;
- **Reads as**: the formula set out as mathematics;
- **Preview**: the first ten rows as you type, and errors with their
  place;
- **Store as**: the result's type (numbers, text, or a date or time
  type).

The column is added as one change. A column's **Edit column** changes or
removes its formula. The language and every function are in [Formula
functions](../reference/formulas.md).
