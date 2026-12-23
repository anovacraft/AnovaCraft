# Menus and features

> From the AnovaCraft knowledge pack, generated from the repository by `scripts/build-knowledge-pack.py`. AnovaCraft is an open-source statistics application written in Rust. Answer from this text: it does not depend on any other file. Paths such as `crates/...` or `docs/...` say where something lives in the repository; those files are not included and are not needed. Prefer this text to general knowledge about other statistics packages: AnovaCraft uses its own menu names and report titles.

This file has two parts: the Quick Guide (every menu item in plain language) and the full feature list by menu (FEATURES.md).

## Part 1: Quick Guide

### Start here

AnovaCraft is a free program for looking at data and answering questions
with it: what is typical, whether groups differ, what drives a result, how
to plan an experiment, and whether a process is behaving.

This Quick Guide is the short version. It explains, in plain words, what
every menu item does and when you would use it. When you want the details
(every option, the method behind a result, how to script it), each entry
links to the **Reference Manual**.

#### How the app works, in one minute

1. **Open some data.** A table of rows and columns, like a spreadsheet. Each
   row is one thing you measured (a person, a part, a day) and each column
   is one measurement. File ▸ Open sample data has dozens of ready-made
   tables to practise on.
2. **Pick an analysis from a menu.** The menus are named for the question
   you are asking: Describe, Compare, Model and so on. A dialog asks which
   columns to use.
3. **Read the report.** Results appear as a stack of sections you can fold
   and unfold. Tables give the numbers; plots show the picture.
4. **Click on points.** Selecting points in one plot highlights the same
   rows in every other plot and in the table, so you can see where an odd
   value came from.

(Picture: The main window with a table open)

#### Where to go next

- Your first five minutes walks you through a whole
  analysis on a sample table.
- Finding your way around names the parts of the window.
- Which analysis do I need? starts from your question
  and points you to the right menu item.
- The **Menus** chapter has a page per menu, describing every item.
- The Glossary explains the statistical words you will meet
  in reports.

### Your first five minutes

This walk-through uses a sample table of plant heights, so you do not need
any data of your own.

1. **Open the sample.** Choose **File ▸ Open sample data ▸ Models ▸ Plant
   growth**. The table opens, with its columns listed on the left. Like
   most samples it comes with a few reports already made; you will make
   your own.

   (Picture: The Plant growth sample open in the data grid)

2. **Ask a question.** Do the fertilizers grow plants of different
   heights? That is a comparison of groups, so choose **Compare ▸ Two or
   more groups…**.
3. **Fill in the dialog.** Choose `Height` as the data column and
   `Fertilizer` as the group column. The grey line near the bottom of the
   dialog says what will run, or what is still missing. Click **Run**.

   (Picture: The Compare groups dialog, filled in)

4. **Read the report.** The report appears at the top of the results,
   beside the table (the **Results** tab above shows the reports alone). The
   *Summary by Group* table gives each fertilizer's average height. The
   *Tests of Equal Centers* table asks whether those averages differ by
   more than chance: a small *p-value* (below 0.05, marked with \*) says they
   do. Further down, *All Pairs* says which fertilizers differ from which,
   and a plot shows every plant's height by group. See the
   Glossary for the words in the report.

   (Picture: A comparison report)

5. **Explore.** Scroll down to the plot and drag a box around the tallest
   plants. The same rows are highlighted in the table beside the report.
6. **Keep it.** Choose **File ▸ Save project as…**. A project file keeps
   the data, your reports and what you selected, and reopens exactly as you
   left it.

That is the pattern for every analysis: open data, choose a menu item,
fill in the dialog, read the report.

### Finding your way around

When nothing is open, the window shows the **start page**: buttons to make
a new table, open a file, import data (text, a spreadsheet, a Parquet,
Stata or SAS file, a database or a web page) or paste it; your recent projects with
their notes; six cards for common tasks ("What do you want to do?"; with
no table open, a card first asks you to open a file, start an empty table
or pick a sample, then opens its dialog); and
links to the sample data and the manuals, with a tip of the day.

(Picture: The parts of the main window)

- **Menu bar** (top). Every command lives here, grouped by what you want to
  do: File, Edit, Data, Analyze, Design, Visualize, Scripts and Help, in a
  row under the window's title bar. **Analyze** holds the analysis menus
  (Describe, Compare, Model, Multivariate, Quality, Reliability, Series and
  Signals), each opening when you rest the pointer on it; this guide gives
  each its own page. The Menus chapter goes through them
  one by one. Drag the title bar above the menus to move the window. (On a
  Mac, Settings can put the menus in the menu bar at the top of the screen
  instead, where each analysis menu is a menu of its own.) In every menu
  the item under the pointer turns blue, a tick (✓) marks the choice that
  is on, and › means the item opens another menu.
- **Sidebar** (left, in light grey). Your open tables, the one you are
  looking at filled in blue, each with its reports and graphs
  listed under it (click one to go to it), then the columns of the current
  table. To tidy a project, right-click its name ▸ **New folder** and drag
  tables, reports or dashboards onto the folder; click a folder to bring
  its windows to the front. The small icon beside each column says what kind of values it
  holds: a ruler for measurements, a tag for categories, a numbered list for
  ordered categories. At the bottom of the sidebar, the row counts say how many rows
  there are and how many are selected or left out of analyses. Below them,
  **Notes** (click it to open) is a free-text box saved with the project, for
  reminders about where the data came from or what you found; drag the bar
  at the top of the box up or down to make it taller or shorter. Drag the
  sidebar's right edge to make it narrower or wider; long names are then
  shortened with "…", and AnovaCraft remembers the width next time.
- **Toolbar** (above the middle). The table's name at the left, and a
  three-part switch in the middle: **Data** shows the table, **Results**
  shows the reports, and **Side by side** shows both. **Open in window** at the
  right moves the table or the reports into a window of their own.
- **Workspace** (middle). The table or the reports. Each report starts with
  a small blue label saying what kind of analysis it is, over its title.
- **Table tabs** (very bottom). One tab per open table. Click to switch, × to
  close.
- **Status bar** (just above the table tabs). What just happened, and a reminder of how
  to select rows in plots.

#### A few habits that help

- **Hover over things.** Most buttons and menu items explain themselves in
  a tooltip.
- **Move dialogs aside.** Each dialog is a window of its own: drag its
  title bar to move it next to the app, or onto a second screen, so you can
  see your data while you fill it in.
- **Right-click things.** Columns, report sections and plots all have menus
  of their own: rename a column, save a plot as a picture, copy a table.
- **Put a plot in a document or slide.** Right-click the plot and choose
  **Copy plot**, then paste: it arrives as a sharp picture (on a Mac, as a
  vector PDF). **Save plot as…** lets you set its size on paper (for
  example 89 mm, one journal column), a serif font, bigger text or a clear
  background; the plot remembers those choices.
- **Fold what you are not reading.** Click any report heading (or the
  chevron before it) to fold it away; **Collapse all** folds everything.
- **Undo.** ⌘Z (Ctrl+Z on Windows and Linux) undoes edits to the table.
- **Resize plots.** Drag the strip under a plot to make it taller, the
  strip on its right edge to make it wider, or the corner for both.
  Double-click the strip to go back to the usual size.
- **Change how a plot's axes look.** **Plot settings ▾** above each plot
  sets ranges, ticks, grid lines and titles. Its **Ticks** group turns tick
  marks inward or outward and lets you write your own tick labels (type
  `\pi` for π); **Spine** moves an axis line away from the data. You can
  also double-click a number on an axis to rename it, or right-click the
  axis ▸ **Edit tick label…**. On scatter plots, **Axis breaks** ▸ **Leave
  out** cuts a stretch out of an axis, so a few far-off values don't squash
  the rest; **Add a break** cuts another, and **Segments and marks** puts a
  piece on a log scale or gives it a fixed share of the axis.
- **Give plots the same look.** Right-click a plot you have formatted and
  choose **Copy plot style**, then right-click another plot ▸ **Paste plot
  style**: tick what goes across (ranges, ticks and grid, font and size,
  colours and markers, reference lines, key) and paste onto that plot,
  every plot in the report, or every plot in the project.
- **The ⋯ Options button** on each report adds or removes extra tables
  and plots without running the analysis again: each one is a switch
  under **Show in report** (on when the knob sits at the right, in blue).
  **Save to the table** adds the report's columns to your data, and
  **Duplicate on another table…** puts the same report, with its look, on
  another open table. **Remove report**, in red, is at the bottom.
- **Drop a column on an axis.** Drag a column from the variables list onto
  the axis of a report's plot that shows the analysed column, and the
  report re-runs on the new column.
- **Filter one report.** ⋯ Options ▸ Filter rows… narrows a report to
  chosen rows; its **Filter panel** can **Step through** a column one level
  at a time, or play the levels like a slide show.
- **Look for ▾ at the bottom of a list.** It means the list goes on:
  scroll to see more choices. A scroll bar beside a list, report or table
  also means there is more to see.

On a Mac, shortcuts use ⌘; on Windows and Linux they use Ctrl.
**Help ▸ Keyboard shortcuts** lists them all.

### Which analysis do I need?

Start from your question. Each answer names the menu item to use; the
Menus pages say more about each one.

#### "What do my numbers look like?"

- One column of measurements: **Describe ▸ Distribution…** (average,
  spread, a histogram, and whether it looks bell-shaped).
- Two columns against each other: **Describe ▸ Bivariate…** (a scatter
  plot and the correlation).
- Counts of categories: **Describe ▸ Multi-way table…**.
- Any picture you like: **Visualize ▸ Graph canvas…**.

#### "Is there a difference?"

- One group against a target value: **Compare ▸ One sample vs a value…**.
- Two or more groups (for example, three suppliers): **Compare ▸ Two or
  more groups…**.
- The same things measured twice (before and after): **Compare ▸ Paired or
  repeated measures…**.
- Percentages (pass rates, yes/no answers): **Compare ▸ Proportions…**.
- How many people or samples you need: **Compare ▸ Power and sample
  size…**.
- How likely a difference is, as a probability rather than a p-value, or
  evidence that there is *no* difference: the **Bayesian** submenu under
  **Compare**.

#### "What drives the result?"

- A measurement explained by one or more other columns: **Model ▸ Linear models ▸ Linear
  model…**.
- A yes/no outcome, or a count: **Model ▸ Generalized, nonlinear and mixed ▸ Generalized linear model…**.
- Many possible predictors and you want the useful ones: **Model ▸ Linear models ▸
  Stepwise selection…** or **Model ▸ Penalized regression…**.
- Prediction is what matters, not explanation: the decision tree, forest
  and boosting items under **Model**. To see afterwards what such a model
  learned, turn on partial dependence or Shapley values in its report's
  **⋯ Options** menu.
- A curve that bends or levels off (growth, decay, a dose–response curve):
  **Model ▸ Generalized, nonlinear and mixed ▸ Nonlinear regression…**, or **Model ▸ Generalized, nonlinear and mixed ▸ Curve templates…** for a
  laboratory assay such as an immunoassay standard curve or enzyme
  kinetics.

#### "Some of my values are missing"

- Fill the gaps with estimates, or make several filled-in copies so that
  later results allow for the uncertainty: **Data ▸ Impute missing
  values…**.

#### "How do many columns relate?"

- Which columns move together: **Multivariate ▸ Relationships ▸ Correlations…**.
- Boil many columns down to a few: **Multivariate ▸ Reduce dimensions ▸ Principal
  components…**.
- Find natural groups of rows: the clustering items under **Multivariate**.

#### "What are people saying?"

- The words and themes in a column of comments: **Multivariate ▸ Text ▸ Text
  exploration…** or **Multivariate ▸ Text ▸ Topic model…**.
- Whether the comments are positive or negative: **Multivariate ▸ Text ▸
  Sentiment scores…**.

#### "How should I run my experiment?"

Use the **Design** menu. It makes a new table listing the runs to do. You
do not need any data to start. After the experiment, fill in the results
and analyse them, usually with **Model ▸ Linear models ▸ Linear model…** or **Model ▸ Linear models ▸
Response surface (second-order model)…**.

#### "Is my process stable and capable?"

- Watch a process over time: **Quality ▸ Control charts ▸ Control chart…**.
- Does it meet its specification limits: **Quality ▸ Process capability ▸ Process
  capability…**.
- Can we trust our measuring device: the gauge study items under
  **Quality**.

#### "How long until it fails?"

- Time until an event, with some units still running: **Reliability ▸ Life data ▸
  Survival curves…**.
- Fit a life distribution (such as Weibull): **Reliability ▸ Life data ▸ Life
  distributions…**.

#### "What happens next month?"

Use the **Series and Signals** menu: describe the series, then forecast it.

### File

Opening, saving and sharing your work.

(Picture: The File menu)

#### Opening data

**Open…** opens a data file or a saved project. It reads comma- and
tab-separated text, JSON, and spreadsheet workbooks (Excel and
OpenDocument; each sheet becomes its own table). You can also drag files
onto the window. Text files and workbooks first show a preview of their
cells, where you click the cell where the table starts (its first column
name) if it does not start in the top-left corner, choose the sheets to
open, and press **Open**. Pictures (PNG, JPEG, TIFF, BMP) open as a table
with one row per pixel: its position `x` and `y` and its brightness, or
red, green and blue. A large picture asks whether to shrink it, cut out a
part, or keep every pixel. Data files from other statistics programs open
straight away as a table: Parquet (`.parquet`), Stata (`.dta`) and SAS
transport (`.xpt`) files. Stata's value labels come along, so a column coded
1, 2, 3 shows its levels as "Control", "Low dose" and so on. New data opens showing just the table; no
analysis runs until you pick one from a menu. Saved projects and sample
data open with their reports, as they were saved.

**Open recent** lists the files you opened lately.

**New data table** starts an empty table to type into, like a fresh
spreadsheet.

**New table from clipboard** makes a table from cells you copied in a
spreadsheet. The same preview shows first; if the first copied line holds
names, they become the column names.

**Add to this project** puts a new table into the project you are working
in instead of starting a project of its own: an **Empty table**, a
**Table from clipboard**, or a **Data file…**. The data file preview also has
a box, *Add to the open project*, that does the same for any file you open.

**New project from template…** builds a template's reports, graphs and
dashboards on new data: an open table, a data file, or every data file in a
folder (each becomes a table of one new project). Columns with the same
names match by themselves; for the others you choose which column stands in.

**Import from database…** reads the result of a database query (SQLite
files, PostgreSQL, MySQL or MariaDB servers). Passwords are never saved.

**Import from the web…** downloads JSON or CSV data, or a table on a web
page, from a web address.

**Open sample data** has dozens of small example tables, grouped by topic.
Each one is chosen to show off a kind of analysis and most open with a
report already made, so they are the quickest way to learn.

More detail: Documents, files and projects,
The Open Data dialog,
Data from databases and the web,
Sample data.

#### Saving and sharing

**Save project** and **Save project as…** save everything in one
`.acraft` project file: the tables, your reports and their settings, and
which rows are selected or excluded. Reopening the project rebuilds every
report exactly.

**Save project as template…** saves the project's reports, graphs,
dashboards, scripts and plot styles without the data, as a `.acrafttemplate`
file, so you can build the same reports on next month's data with **New
project from template…**.

**Export data as** saves just the table, without reports, for other
programs: **Comma-separated (.csv)** or **Tab-separated (.tsv)** text,
**JSON rows (.json)**, or an **Excel workbook (.xlsx)**. Tick **Write
value labels** to write names (Female, Male) instead of the codes behind
them. **Image (PNG or 16-bit TIFF)…** turns a column back into a grey
picture, placing each row by its x and y columns.

**Export reports…** saves reports as a document to read or send: PDF, Word,
PowerPoint, a web page, Markdown or an Excel workbook. **Export all…** at
the top of the results does the same.

**Close** closes the current table (you are asked first if it has unsaved
changes). In a project of several tables it reads *Remove table from
project*, beside *Close project*.

More detail: Saving plots and results.

#### Dashboards

**New dashboard** makes a page of report tiles and notes from the
project's tables, with filters that every tile follows. Good for a summary
you look at again and again.

**Export dashboard as HTML…** saves a dashboard as a web page anyone can
open in a browser.

Removing a dashboard asks first, and **Edit ▸ Undo** brings it back.

More detail: Dashboards.

#### The app itself

**Settings…** changes the colour scheme (light, dark, or follow the system), the text size,
how long the pointer rests on something before its explanation pops up, how numbers and p-values are shown in reports, whether the
getting-started tips appear, whether simple files open without the
preview, and (on a Mac) whether the menus sit in the window or in the menu
bar at the top of the screen. Its **AI agents…** button lets an AI assistant
such as Claude open data, run analyses and read the results in this window
(off until you turn it on). On the iPad, Settings offers, in place of AI agents, **How to use AI with AnovaCraft…**, which
explains the Shortcuts and Siri actions.

**Quit AnovaCraft** closes the app, asking first about unsaved work.

More detail: Settings,
AI agents and Shortcuts.

### Edit

Changing the values in the table, much as you would in a spreadsheet.
Click a cell and start typing, or double-click it, to change it. A value
too long for its cell opens in a larger box so you can see all of it.

(Picture: The Edit menu)

#### Undo and the clipboard

**Undo** and **Redo** step back and forward through your edits (the last
500 are kept).

**Cut**, **Copy** and **Paste** move cells to and from other programs,
such as a spreadsheet. **Copy selected rows with column names** copies
whole selected rows with a header line, ready to paste elsewhere.

**Clear cells** empties the selected cells, leaving them missing.

**Fill down** copies the top cell of a selection into the cells below it.

**Select all cells** selects the whole table.

**Find…** searches the table for a value.

More detail: Editing the data grid,
Copying and pasting.

#### Rows and columns

**Add rows** adds empty rows at the end: set **How many**, then click
**Add row at the end** (it says "Add 5 rows at the end" when you ask for
five). The grid's **+ Row** button opens the same choice, and can also
insert the rows above or below the rows you selected (or the cell you
clicked). In the grid, pressing Enter on the last row also adds a row.

**Delete selected rows** removes the selected rows (the number in brackets
says how many). **Delete selected columns** does the same for the columns
whose headings you clicked. You can undo either.

**Add column** adds a new column holding **Numbers**, **Text** or
**Dates**. Change **How many** at the top to add several at once, and type
a **Name** if you like (several columns are numbered: Rep 1, Rep 2, …).
One undo removes everything you added. The grid's **+ Column** button
offers the same, and can also insert the columns to the left or right of
the columns you selected (or the cell you clicked), including a formula
column. A **Formula…** column is worked out from other columns (for
example, weight divided by height squared) and updates itself when the
data change. Under the formula, **Reads as** shows it written as maths,
with fraction bars, powers and square-root signs, so you can check it. **Random values…** opens the same dialog as **Data ▸ New
random column…**.

More detail: Formula columns,
Dates and times.

### Data

Reshaping, tidying and choosing which rows to use.

(Picture: The Data menu)

**Refresh from source** reloads a table that came from a database or the
web, so it shows the latest data.

#### Row states

A row can be *selected* (highlighted everywhere), *excluded* (left out of
analyses but kept in the table) or *hidden* (left out of plots). Use these
to set aside a suspect value without deleting it.

**Select all rows**, **Clear selection** and **Invert selection** change
which rows are selected.

**Exclude selected rows from analyses** leaves the selected rows out of
every report, which updates at once. **Include selected rows in analyses**
and **Include all rows in analyses** bring them back. **Select excluded
rows** shows you which rows are excluded.

**Hide selected rows in plots**, **Show selected rows in plots** and
**Show all rows in plots** do the same for plots only.

**Colour and marker by column…** gives every row a colour, and a marker
shape, from its value in a column you pick, such as one colour and shape
per treatment group. Plots that are not already grouped then draw the rows
that way and name the groups in their key. **Clear row colours and
markers** takes them off again.

More detail: Row states: select, exclude, hide.

#### Row subsets

A *row subset* is a named set of rows you can switch to, such as "Men",
"Batch 3" or "After the change". While one is active, every report and
plot uses only its rows; switch back to **All rows** to use them all.

**Save selection as subset…** names the selected rows. The menu then lists
**All rows** and each saved subset with its row count; pick one to make it
active. With a subset active you can also **Select the subset's rows**,
**Replace with the selection**, **Rename subset…** or **Delete subset**.
The same menu opens from the *Subset* line under the row counts in the
sidebar.

More detail: Row subsets.

#### Rows

**Sort…** puts the rows in order of one or more columns.

**Remove duplicates…** keeps the first of each set of repeated rows (you
can undo it, or make a new table instead).

**Subset and sample…** makes a new table of some of the rows: the selected
ones, the ones matching a condition, or a random sample.

**Use row as column names** turns the row you clicked into the column
names, for a table whose names ended up as its first row of values. Undo
puts the row back.

#### Reshape

**Stack columns…** turns several side-by-side columns (say, a column per
month) into one long column with a label saying where each value came
from. **Unstack by label…** does the reverse. **Transpose…** swaps rows
and columns.

**Distance matrix…** makes a new table of how different every pair of rows
is, by a measure you choose (Gower handles a mix of numbers and
categories). Use it for **Principal coordinates…**, **Dimension
reduction…** or **Clustering…**.

#### Merge

**Combine rows…** puts tables with the same columns one under the other.
**Join…** matches rows of two tables on a shared key column (such as a
customer number) and puts their columns side by side.

#### Other tools

**Summarize by group…** makes a new table of statistics (counts, means
and so on) for each group, such as the average height per fertilizer.

**Recode values…** changes values or merges categories, for example
turning "NY", "N.Y." and "New York" into one spelling.

**Value labels…** gives names to codes, such as 1 = Female and 2 = Male.
The table keeps the numbers, but the grid, reports and plots show the
names. The **Stored values** button above the grid shows the numbers again.

**Impute missing values…** fills gaps in the data with sensible estimates,
so methods that need complete rows can use more of them. Its *multiple
imputation* methods make several filled-in copies instead, stacked in a new
table; analyses of that table combine the copies, so their results allow
for not knowing the missing values.

**New random column…** adds a column of random numbers from a chosen
distribution, for simulations or random assignment.

**New rank column…** adds a column numbering the values of a column from
smallest (1) to largest, optionally within each group, with a choice of
how equal values are numbered (shared average, lowest, highest, no gaps,
or in row order).

More detail: Table operations,
Rank columns,
Missing values and imputation,
Multiple imputation.

### Describe

*In the window's menu bar, find this menu under **Analyze**.*

Getting to know your data before testing anything: what is typical, how
spread out it is, what shape it has.

(Picture: The Describe menu)

**Distribution…** describes one column at a time. For measurements you
get the average, spread and percentiles, a histogram, a box plot and a
check of whether the values follow a bell curve. For categories you get
counts and percentages. This is usually the first thing to run on new
data. *Try it:* sample *Michelson light speed*.
More detail

If some values are only known to be below a limit (lab results reported as
"< 2", called non-detects) or above one, choose how they are marked under
*Censored values* in the same dialog. The report then estimates the
distribution and its percentiles without pretending those values are exact.
*Try it:* sample *Well water arsenic*.
More detail

**Identify distribution…** tries fourteen common distribution shapes
(normal, lognormal, Weibull and others) on one column and ranks how well
each fits. Useful when you need to know the shape, for example before
working out how often a part will fall out of specification. *Try it:*
sample *Seal strength*.
More detail

**Bivariate…** looks at two columns together: a scatter plot and the
correlation for two measurements (for a fitted line, use **Model ▸ Linear models ▸ Linear
model…**), a
side-by-side comparison for a measurement and a category, or a table of
counts for two categories. *Try it:* sample *Norris calibration*.
More detail

**Multi-way table…** counts rows by several categories at once (for
example, outcome by treatment within each clinic), with percentages,
subtotals and averages. *Try it:* sample *Multi-centre trial*.
More detail

**Multiple response…** counts the answers to a "tick all that apply"
question, such as "How did you hear about us?". The answers can be in one
column as lists (Email; Phone) or in one yes/no column per choice. You see
how many people ticked each choice, and, with a group column such as age
group, whether the groups tick choices differently. *Try it:* sample
*Visitor survey*.
More detail

**Summarize by group…** makes a table of counts, means and other
statistics for each group; it is the same command as **Data ▸ Summarize
by group…**.

**Area under a curve…** measures the area under measurements taken over
time (or dose, or wavelength), such as a drug's concentration in the blood
after a dose. It joins the average at each time with straight lines, gives
the area above a baseline with its margin of error, and finds the peaks.
It can also save the measurements rescaled to 0–100% or as a share of the
total. *Try it:* sample *Plasma concentration*.
More detail

**Pharmacokinetic parameters…** summarises how a drug's concentration in
the blood rises and falls after a dose, for each subject: the peak and when
it happens, the area under the curve, the half-life, and (given the dose)
clearance and volume, then averages them by treatment. *Try it:* sample
*PK profiles*.
More detail

**Distribution calculator…** works out probabilities from a named
distribution, using no data from the table, such as "what share of a normal
distribution lies above 2?". It draws the curve and shades the area.
More detail

### Compare

*In the window's menu bar, find this menu under **Analyze**.*

Testing whether there is a real difference: between a group and a target,
between groups, or before and after. Each report gives the size of the
difference with a confidence interval and a p-value (see the
Glossary).

(Picture: The Compare menu)

**One sample vs a value…** asks whether a column's average (or median, or
spread) differs from a target, such as "do our bags weigh 500 g on
average?". It can also show that a value is *close enough* to a target
(equivalence). *Try it:* sample *Michelson light speed*.
More detail

**Two or more groups…** compares a measurement across groups, such as
three suppliers or two teaching methods. It runs the usual tests (t test,
analysis of variance) and versions that do not assume a bell curve, checks
whether the groups are equally spread, and says which pairs of groups
differ. *Try it:* sample *Silicon resistivity* or *Plant growth*.
More detail

**Two groups, many variables…** runs the same two-group test on many
columns at once, such as thirty genes measured in treated and untreated
samples. With many tests some p-values are small by chance, so it also
gives adjusted p-values and a volcano plot (size of difference against
significance) that picks out the columns worth a closer look. *Try it:*
sample *Gene screen*.
More detail

**Paired or repeated measures…** is for the same people or items measured
more than once, such as before and after a treatment. Pairing removes the
differences between individuals, so it finds smaller effects. *Try it:*
sample *Sleep drug trial*.
More detail

**Factorial repeated measures…** is for people or items measured under
every combination of two or three conditions (task and cue, time and
dose), possibly in separate groups such as age groups. It tests each
condition, each group and their combinations, checks the assumption of
equal spread with corrections when it fails, and can test one factor
within each level of another. *Try it:* sample *Reaction times by task and
cue*.
More detail

**Nested comparison…** compares groups when each subject gives several
measurements, such as several cells from each mouse. It counts subjects,
not measurements, so the test is not fooled by many measurements of a few
subjects, and shows how much the subjects differ. *Try it:* sample
*Dendrite lengths per mouse*.
More detail

**Proportions…** compares percentages, such as pass rates or survey "yes"
answers, against a target or between groups. *Try it:* sample *Customer
churn*. More detail

**Event rates…** compares how often events happen per unit of time or
exposure, such as accidents per thousand hours.
More detail

**Goodness of fit for counts…** checks whether counts in categories match
expected proportions (are the dice fair?), or whether counts follow a
Poisson pattern. *Try it:* sample *Horse-kick deaths*.
More detail

**Crossover trial and equivalence…** analyses a study in which each
subject gets both treatments in turn, and checks whether two products are
equivalent (for example, a generic medicine). *Try it:* sample
*Bioequivalence crossover*.
More detail

**Stratified tables and exact tests…** compares yes/no outcomes between
two groups across several strata (such as clinics), and gives exact tests
for small tables of counts. *Try it:* sample *Multi-centre trial*.
More detail

**Permutation test…** compares two groups, or tests a correlation, by
shuffling the data many times instead of assuming a bell curve. A good
choice for small or oddly shaped samples. *Try it:* sample *Repair times*.
More detail

**Adjust and combine p-values…** takes a column of p-values from tests
you have already run (one per row) and adjusts them for the number of
tests, by the usual methods (Bonferroni, Holm, false discovery rate and
others). It also combines them into one overall test: is there any effect
at all? *Try it:* sample *Trial endpoints*.
More detail

The **Bayesian** submenu (also under Model) holds four analyses that
describe what the data say as probabilities, starting from a stated prior
belief, instead of p-values.

**Bayesian estimation…** gives the likely range of a mean, a proportion
or an event rate (or of the difference between two groups) as a
probability distribution, and answers questions such as "how likely is the
new treatment to be better by at least 5 points?". When a group had no
events, the average of a ratio does not exist and shows as —; read the
median and the intervals instead. *Try it:* sample
*Response rates by site*.
More detail

**Bayes factor tests…** weigh the evidence for a difference or a
correlation against the evidence for none. Unlike a p-value, a Bayes factor
can also show that there is probably *no* effect. *Try it:* sample *Stroop
reaction times*.
More detail

**Bayesian linear model or ANOVA…** compares every combination of the
chosen effects and says how likely each effect is to matter.
More detail

**Bayesian regression or hierarchical model…** fits regression models
(including yes/no outcomes and counts) for grouped data, such as patients
within hospitals, by simulation, and checks that the simulation worked.
*Try it:* sample *Eight schools*.
More detail

**Power and sample size…** helps you plan before collecting data: how many
measurements you need to detect a difference of a given size, or how
likely a planned study is to find it. It also tells you how many values a
tolerance interval needs, including one that assumes nothing about the
shape of the data. It uses no data (any open table will do, even a new
empty one).
More detail

### Model

*In the window's menu bar, find this menu under **Analyze**.*

Explaining or predicting one column (the *response*) from others (the
*predictors* or *factors*). A model is an equation; the report says how
well it fits, which predictors matter, and lets you try "what if"
settings.

(Picture: The Model menu)

Each heading below is a submenu of the Model menu: rest the pointer on its
name to see its items.

#### Linear models

**Linear model…** is the workhorse. It explains a measurement from one or
more other columns, which can be measurements or categories, and from
their combinations. The report gives the equation, how much of the
variation it explains (R²), which predictors matter, a plot of the fit, and a
Response Explorer where you drag each factor's setting and watch the
prediction change. Plots of what is left over (residuals) are in the
report's ⋯ Options menu.
Analysis of variance and covariance are linear models too. Under *More
options* a measured predictor can bend (a spline term), and the report's
⋯ Options can compare one factor's levels at each level of another
(comparisons within slices) or each group's slope. *Try it:*
sample *Longley economy*. More detail

**Response surface (second-order model)…** fits a curved model with
squared terms and finds the settings that give the highest or lowest
response, with coloured contour maps of the surface. Used after a designed
experiment. *Try it:* sample *Reaction yield*.
More detail

**Mixture model…** is for blends whose ingredients add up to 100%, such as
a recipe or an alloy, and draws the triangle plot of the blend.
*Try it:* sample *Yarn elongation*.
More detail

**Stepwise selection…** chooses which of many candidate predictors to keep,
adding or dropping one at a time. Tick *Several responses* to run a
separate search for each of several responses and explore them together.
*Try it:* sample *Hald cement*.
More detail

**Best subsets…** fits every combination of the candidate predictors and
lists the best model of each size, so you can weigh simplicity against
fit. *Try it:* sample *Hald cement*.
More detail

**Screen many responses…** fits the same model to many response columns
at once, such as the counts of thousands of genes against a treatment, and
lists which responses the factors affect, with p-values adjusted so that
few of those listed are false alarms. A volcano plot shows each response's
effect against its strength of evidence; any response's full report opens
from ⋯ Options. *Try it:* sample *Transcript counts*.
More detail

**Quantile regression…** fits lines for the median or other quantiles of
the response instead of its mean, such as the 10th and 90th percentiles of
food spending at each income, and shows how each slope changes across the
quantiles. *Try it:* sample *Food spending*.
More detail

**Robust regression…** fits a straight-line or multiple regression that
gives outlying responses little or no weight (Huber or bisquare), shows it
beside ordinary least squares and plots each row's weight, so gross errors
stand out. *Try it:* sample *Sensor calibration*.
More detail

#### Generalized, nonlinear and mixed

**Generalized linear model…** handles responses a linear model cannot:
yes/no outcomes (logistic regression), counts (Poisson regression), and
positive skewed measurements. *Try it:* sample *Customer churn*.
More detail

**Count regression (overdispersed, extra zeros)…** models counts that vary
more than a Poisson model allows (negative binomial) or have more zeros
than it expects, because some units never have an event (zero-inflated) or
one process decides zero or not and another how many (hurdle). *Try it:*
samples *Doctor visits* and *Fishing trips*.
More detail

**Beta regression…** models rates and proportions between 0 and 1, such
as a school's pass rate, where a linear model could predict impossible
values. *Try it:* sample *School pass rates*.
More detail

**Tweedie regression…** models amounts that are often exactly zero and
otherwise positive and skewed, such as insurance claims or daily rainfall.
*Try it:* sample *Storm damage*.
More detail

**Firth logistic regression…** is logistic regression for yes/no outcomes
with few events, or where a predictor separates the outcomes perfectly,
when ordinary estimates are biased or run off to infinity. *Try it:*
sample *Surgical complications*.
More detail

**Ordinal or nominal logistic regression…** predicts a category with more
than two levels: ordered ones, such as a rating from poor to excellent, or
unordered ones, such as the way people travel to work. *Try it:* samples
*Service ratings* and *Commute modes*.
More detail

**Nonlinear regression…** fits a curve whose shape you choose, such as
growth that levels off, a dose–response curve or a peak. It can also fit
several groups at once and test whether they differ, read unknown samples
off a standard curve, set aside outliers, and fit a rate equation
(differential equation). *Try it:* samples *Seedling growth*, *Compound
potency*, *Assay standard curve* and *Substrate depletion*.
More detail

**Curve templates…** fits a ready-made curve for a laboratory assay: an
immunoassay standard curve, receptor binding, enzyme kinetics and
inhibition, a dose–response curve, or growth, decay and survival. Choose
the kind of experiment and the template, then your columns; the starting
values come from your data. Besides the fit, the report gives what the
assay needs, such as Ki, kcat, EC50 or a half-life, a check of the
standards against acceptance limits with unknown samples read off the
curve, or the best-supported inhibition mechanism. *Try it:* samples
*ELISA plate*, *Enzyme inhibition*, *Antagonist shift*, *Potency assay*
and the other curve template samples.
More detail

**Dose–response (probit)…** finds the dose that affects a given share of
subjects, such as the dose that kills half the insects. *Try it:* sample
*Rotenone*. More detail

**Treatment effects (observational data)…** estimates what a treatment
did when it was not given at random, by comparing treated and untreated
rows that were alike before treatment (matching or weighting on each row's
chance of being treated). It shows whether the groups were made alike
(balance), the effect with its interval, and the effect within subgroups.
*Try it:* sample *Cardiac rehabilitation*.
More detail

**Mixed model…** is a linear model for grouped data, such as several
measurements per patient or per batch, where the groups are a sample from
a larger population. It also handles ordered ratings (choose the
*Ordinal* family), rows that stand for several observations (*Frequency*) or
count more than others (*Weight*), groups whose scatter differs (*Residual
variance differs by*) and robust standard errors. *Try it:* sample
*Furnace coatings*, or *Wine bitterness* for ratings.
More detail

The **Bayesian** submenu is also under Compare: **Bayesian estimation…**,
**Bayes factor tests…**, **Bayesian linear model or ANOVA…** (every
combination of effects compared, with how likely each effect is to matter)
and **Bayesian regression or hierarchical model…** (regression for grouped
data, such as patients within hospitals, fitted by simulation; *try it:*
sample *Eight schools*). See Compare and the
Reference Manual.

#### Method comparison and stability

**Method comparison…** checks whether two measuring methods agree, allowing
for error in both. If one method rises while the other falls, the report
notes that the robust (Passing–Bablok) line cannot give a full range for
its slope. *Try it:* sample *Glucose methods*.
More detail

**Shelf life…** estimates how long a product stays within specification
from stability-test data. With only two test times per batch it cannot
check whether batches degrade at different rates, so it assumes they do not
and says so. If your batches are a sample of future production, choose
*Batches are: A random sample of batches* for a shelf life a new batch can be
expected to meet. *Try it:* sample *Tablet stability*, or *Capsule stability*
for random lots.
More detail

#### Predictive models

These aim to predict well rather than to explain. Most hold back part of
the data to check predictions honestly (validation).

**Penalized regression (lasso, ridge)…** is a linear model that shrinks
weak predictors toward zero, which helps when there are many predictors.
The lasso can drop predictors entirely. *Try it:* sample *Longley
economy*. More detail

**Decision tree…** splits the data into groups with simple rules ("income
above 40,000 and fewer than two loans"), drawn as a tree that is easy to
explain. *Try it:* sample *Loan applications*.
More detail

**Random forest…** averages hundreds of trees for better predictions and
ranks the predictors by importance. *Try it:* sample *Loan applications*.
More detail

**Boosted trees…** builds trees one after another, each fixing the
mistakes of the ones before. Often the most accurate of the tree methods.
*Try it:* sample *Loan applications*.
More detail

**Partial least squares…** predicts from very many related columns, such
as the readings of a spectrum, by first combining them into a few
summaries. *Try it:* sample *Fuel spectra*. More detail

**Support vector machine…** separates classes (or predicts a measurement)
with a flexible boundary. *Try it:* sample *Pump sensors*.
More detail

**Adaptive regression splines…** builds a model from straight-line pieces
with bends, finding curves and interactions on its own. *Try it:* sample
*Fuel consumption*. More detail

**Neural network…** learns a flexible prediction from layers of simple
units, which can capture curves and interactions no one specified. It
checks itself on held-back rows to avoid memorizing the data. *Try it:*
sample *Polymer batches (simulated)*.
More detail

**Gaussian process…** fits a smooth surface through a measured response and
says how sure it is everywhere: sure near your runs, less sure between and
beyond them. It suits small experiments and computer simulations. *Try it:*
sample *Reaction yield (simulated)*.
More detail

**Why did the model predict that?** Every predictive model report above
(penalized regression to Gaussian process) can explain itself from its
**⋯ Options** menu. *Partial dependence* plots show how the prediction
changes, on average, as one predictor changes, with a thin line per row
that shows whether the effect is the same for every row. *Shapley values*
split each row's prediction among the predictors: how much each one pushed
that prediction up or down from the average. *Try it:* sample *Home
heating energy (simulated)*.
More detail

**Discriminant analysis…** assigns rows to known groups from their
measurements, such as telling honey's origin from its chemistry. (Also on
the Multivariate menu.) *Try it:* sample *Honey origins*.
More detail

#### Compare and optimize

**Compare models…** puts the predictions of several saved models side by
side, with measures of accuracy, to pick the best. *Try it:* sample *Loan
applications*. More detail

**Model search…** fits every suitable predictive model to one response,
ranks them by how well they predict the held-back rows, and opens the
winner's full report. A quick way to find a good starting model.
*Try it:* sample *Polymer batches (simulated)*.
More detail

**Several responses (desirability, simulation)…** handles several
responses at once (with the same terms for all, or each response's own
terms chosen stepwise), finds settings that balance all your goals, and
simulates how variation in the settings spreads to the results. *Try it:*
sample *Coating formulation*. More detail

### Multivariate

*In the window's menu bar, find this menu under **Analyze**.*

Looking at many columns at once: how they move together, how to sum them
up in a few numbers, and how rows fall into groups.

(Picture: The Multivariate menu)

Each heading below except *Curves* is a submenu of the Multivariate menu:
rest the pointer on its name to see its items. **Functional data…**, the
only item under *Curves*, sits in the menu itself.

#### Relationships

**Correlations…** measures how strongly each pair of columns moves
together, from −1 to +1, as a table and a colour-coded map. *Try it:*
sample *Flower measurements*.
More detail

**Scatterplot matrix…** draws a scatter plot for every pair of columns in
one grid, so patterns and odd rows stand out.
More detail

**Outlier distances…** finds rows that are unusual in their combination
of values, even when no single value looks odd.
More detail

**Item analysis…** checks whether the questions of a questionnaire or test
measure the same thing consistently (Cronbach's alpha). *Try it:* sample
*Course evaluation*. More detail

#### Reduce dimensions

**Principal components…** combines many related columns into a few new
ones that keep most of the information, and plots rows and columns on
them. *Try it:* sample *Flower measurements*.
More detail

**Factor analysis…** looks for a few hidden traits behind many observed
scores, such as verbal and numerical ability behind a set of tests.
*Try it:* sample *Ability tests*.
More detail

**Correspondence analysis…** draws a map of a table of counts, placing
categories that go together close to each other. *Try it:* sample
*Customer survey*. More detail

**Dimension reduction (MDS, t-SNE, UMAP)…** draws a two-dimensional map in
which similar rows sit close together, from many columns or from a table
of distances. *Try it:* samples *Expression profiles* and *Town
distances*. More detail

**Principal coordinates…** draws a map of the rows from any measure of how
different they are, including one for a mix of numbers and categories
(Gower), or from a table of distances, and shows how much of the
differences each axis captures. *Try it:* samples *Shrub traits* and *Town
distances*.
More detail

#### Clusters

**Clustering…** sorts rows into groups of similar rows, either a chosen
number of groups (k-means) or a family tree of groups (hierarchical).
Not sure how many groups? k-means can compare several numbers of groups
and suggest one. If you already have a guess at the group centers, type
them in (or read them from a table) and k-means starts from there. The
family tree can also use other distances, such as Gower for columns that
mix numbers and categories, or a table of distances.
More detail

**Gaussian mixture clustering…** finds groups that may overlap and have
different shapes, and gives each row a probability of belonging to each.
*Try it:* sample *Cell populations*.
More detail

**Latent class analysis…** finds hidden groups from yes/no or category
answers, such as types of patients from a symptom checklist. *Try it:*
sample *Symptom checklist*.
More detail

#### Groups

**Multivariate analysis of variance…** compares groups on several
measurements at once. *Try it:* sample *Plastic film*.
More detail

**Discriminant analysis…** learns how known groups differ and assigns new
rows to a group. *Try it:* sample *Honey origins*.
More detail

#### Curves

**Functional data…** treats each row group's readings over time (or
another scale) as one smooth curve, such as a temperature profile per
batch. It smooths the curves, can line up their peaks, finds the main ways
they differ from each other, and can relate those to factors such as
settings in an experiment. *Try it:* sample *Exotherm profiles*.
More detail

#### Text

**Text exploration…** breaks a column of free text (comments, reviews,
notes) into words and short phrases, counts how often each appears, and
shows the most common terms in a table and a word cloud. It can also find
the main themes behind the wording and save them as columns for other
analyses. *Try it:* sample *Espresso machine reviews*.
More detail

**Topic model…** finds a chosen number of topics, each a set of words that
tend to appear together, and says how much of each document belongs to
each topic. *Try it:* sample *Espresso machine reviews*.
More detail

**Sentiment scores…** scores each document from negative to positive using
a word list that also handles "not" and "very", and compares the scores
across groups. *Try it:* sample *Espresso machine reviews*.
More detail

### Design

Planning an experiment: which combinations of settings to run so that a
small number of runs tells you as much as possible. Each design item makes
a new table listing the runs in a random order, with an empty column for
each result. You need no data to start. Run the experiment, type in the
results, then analyse them with **Model ▸ Linear models ▸ Linear model…**, **Response
surface**, **Mixture model** or **Several responses** (a split-plot design
fills in **Model ▸ Generalized, nonlinear and mixed ▸ Mixed model…** for you). The items under *This table*
work on a table you already have.

Each group of designs (Factorial, Screening, Response surface, Optimal,
Space filling, Mixture) is a submenu: rest the pointer on its name to see
its designs.

(Picture: The Design menu)

More detail on everything here: Design in the Reference
Manual.

#### Factorial

**Full factorial (2 levels)…** tries every combination of a low and a high
setting of each factor. Clear and simple for up to about five factors.

**Full factorial (3 levels)…** does the same with low, middle and high
settings, which shows curvature.

**Fractional factorial…** runs a well-chosen fraction of the full set (say
16 runs instead of 64), giving up some information on interactions.

**Full factorial (mixed levels)…** allows a different number of settings
per factor (for example, 3 machines × 2 temperatures × 4 materials).

#### Screening

**Plackett–Burman…** and **Definitive screening…** check many factors in
very few runs, to find the handful that matter. Definitive screening also
spots curvature; you can add a few extra runs or center runs, and compare
the choices, for a more reliable answer.

**Screening with categorical factors…** does the same when some factors
are categories, such as three suppliers or two machines, mixed with
numeric ones.

#### Response surface

**Central composite…** and **Box–Behnken…** are designs for fitting a
curved model and finding the best settings, once you know which factors
matter. Analyse them with **Model ▸ Linear models ▸ Response surface (second-order
model)…**.

#### Optimal

**D-optimal (coordinate exchange)…** and **I-optimal (coordinate
exchange)…** build a design for exactly the model, number of runs and
restrictions you have, when no standard design fits. D-optimal is best for
estimating effects, I-optimal for predicting.

**Split-plot (hard-to-change factors)…** is for experiments where one
factor, such as an oven temperature, is slow to change, so runs are
grouped by it.

#### Space filling

For computer simulations and other experiments with no random error, these
spread the runs evenly through the region: **Latin hypercube
(maximin)…**, **Maximin distance…**, **Minimax distance…** and **Uniform
(centered L2 discrepancy)…**. *Try it:* sample *Borehole water flow*.

#### Mixture

For recipes whose ingredients add up to 100%: **Simplex lattice…** and
**Simplex centroid…** cover the whole range of blends, and **Extreme
vertices…** handles lower and upper limits on each ingredient. Analyse
them with **Model ▸ Linear models ▸ Mixture model…**.

#### Robust design and measurement

These two sit in the Design menu itself, below the submenus.

**Robust design (orthogonal arrays)…** plans an experiment to find
settings that work well despite noise you cannot control, such as
humidity. **Signal-to-noise analysis…** analyses it. *Try it:* sample
*Moulding shrinkage*.

**Gauge study worksheet…** makes the run sheet for a measurement-system
study: which operator measures which part, and when. (Also on the Quality
menu.)

#### This table

**Declare table as design…** tells the app that a table you already have
is an experiment, so it can check it and analyse it like one.

**Augment design…** adds runs to an existing design, for example to
untangle effects that were mixed up or to add a curved term. For a
split-plot design it can add new whole plots.

**Simulate responses…** makes up results for a design from random
effects, a few of them large, so you can practise the analysis and see
whether the design finds them before you run the experiment.

**Evaluate design…** shows how good a design is before you run it: how
precisely it estimates each effect and which effects are mixed up.
*Try it:* sample *Design comparison*.

**Factorial analysis…** analyses a two-level experiment, including one
with no repeated runs, and shows which effects stand out from the noise.
*Try it:* sample *Filtration rate*.

**Propose next runs…** looks at the runs you have made so far and suggests
the next few to try, where the best result is most likely to be found. Add
them to the table, run them, type in the results and ask again, round after
round. *Try it:* sample *Reaction yield (simulated)*.
More detail

### Quality

*In the window's menu bar, find this menu under **Analyze**.*

Keeping a process stable, checking it meets its specifications, and making
sure your measurements can be trusted.

(Picture: The Quality menu)

Each heading below except *Acceptance sampling* is a submenu of the
Quality menu: rest the pointer on its name to see its items. **Acceptance
sampling plan…**, the only item under *Acceptance sampling*, sits at the
end of the menu itself.

#### Control charts

A control chart plots a measurement in time order with limits showing how
far a stable process normally wanders. Points outside the limits, or
unusual runs of points, are flagged for a look.

**Control chart…** is the standard chart for measurements: individual
values, or averages and ranges of small samples. It can show different
limits for each phase of a process (before and after a change), draw the
limits at another number of σ, show only the latest points, or use limits
saved from an earlier period. *Try it:* sample *Fill weights*. More detail

**Count and rare-event chart (p, np, c, u, p′, u′, g, t)…** charts counts
instead of measurements: the share of defective items, the number of
defects, or the time between rare events. For defects per area or length
(u charts) the size can be a fraction, such as 2.5 m² of panel. *Try it:*
sample *Daily inspection*. More detail

**EWMA chart…** and **CUSUM chart…** catch small, lasting shifts sooner
than a standard chart, by building up evidence over several points.
More detail

**Multivariate control chart…** watches several related measurements in
one chart. *Try it:* sample *Bottle filling*.
More detail

**Principal-components control chart…** watches many related
measurements, such as a machine's sensors, through a few summary patterns
learnt from a period of normal running. One chart shows rows that go
unusually far along those patterns; a second shows rows that break them.
*Try it:* sample *Reactor sensors*.
More detail

**Monitoring alert and action limits…** sets alert and action levels for
environmental monitoring (colony counts, positive plates or particle
counts) from your own data, and charts each location against them with
early warnings. *Try it:* sample *Clean-room monitoring*.
More detail

#### Process capability

**Process capability…** compares the process spread with its
specification limits and reports indices such as Cpk and the expected
share out of specification. It can also compare groups such as machines
or shifts side by side, and add a column saying whether each value is in
specification. *Try it:* sample *Fill weights*.
More detail

**Capability summary page…** puts capability, control charts and plots for
one measurement on a single page. *Try it:* sample *Tablet hardness*.
More detail

**Between/within capability…** is capability for processes made in
batches, separating the variation between batches from the variation
within them. *Try it:* sample *Coating batches*.
More detail

**Attribute capability…** is capability for pass/fail or defect-count
data. *Try it:* sample *Supplier lots*.
More detail

#### Measurement systems

Before trusting a measurement, check the gauge that takes it.

**Gauge R&R…** splits measurement variation into repeatability (the same
person measuring again) and reproducibility (different people), and
compares it with the part-to-part variation. *Try it:* sample *Gauge
study*. More detail

**Gauge study worksheet…** makes the run sheet for such a study. (Also on
the Design menu.)

**Bias and linearity…** checks whether a gauge reads too high or too low,
and whether that changes across its range. *Try it:* sample *Gauge
linearity*. More detail

**Gauge repeatability (Cg, Cgk)…** checks a gauge by measuring one master
part many times. It can also check whether readings depend on the side
the gauge approaches from (hysteresis) and whether they creep over time
(drift). *Try it:* sample *Gauge repeatability*.
More detail

**Intraclass correlation…** measures how consistently different raters or
instruments score the same items.
More detail

**Attribute agreement…** checks how well inspectors agree with each other,
with themselves and with the right answer when they grade items by eye.
*Try it:* sample *Visual inspection*.
More detail

**Attribute gauge bias and repeatability…** checks a go/no-go gauge.
*Try it:* sample *Go/no-go gauge*.
More detail

#### Acceptance sampling

**Acceptance sampling plan…** works out how many items to inspect from a
lot, and how many failures to allow, to accept good lots and reject bad
ones. *Try it:* sample *Supplier lots*.
More detail

#### Problem-solving tools

**Analysis of means…** compares each group's average with the overall
average on a chart, flagging groups that stand out. *Try it:* sample
*Heat treatment*. More detail

**Pareto chart…** ranks problem types from most to least common, so you
can tackle the big few first. *Try it:* sample *Solder defects*.
More detail

**Cause-and-effect diagram…** draws a fishbone diagram of possible causes.
More detail

**Multi-vari chart…** shows at a glance where variation comes from: within
a part, between parts or over time. *Try it:* sample *Shaft diameters*.
More detail

### Reliability

*In the window's menu bar, find this menu under **Analyze**.*

How long things last, and when they fail. Life data are special because
some units are often still working when the study ends (*censored*): we
know they lasted at least that long. These methods use those rows too.

(Picture: The Reliability menu)

Each heading below except *Planning* is a submenu of the Reliability menu:
rest the pointer on its name to see its items. **Test plans…**, the only
item under *Planning*, sits at the end of the menu itself.

#### Life data

**Survival curves…** draws the share of units (or patients) still
surviving over time, and tests whether groups survive differently (or
get steadily better or worse across ordered groups), with the number
still at risk listed under the plot.
*Try it:* sample *Leukemia remission*.
More detail

**Life distributions…** fits a life distribution, such as Weibull or
lognormal, to failure times, and estimates things like the time by which
10% will have failed. *Try it:* sample *Bearing life test*.
More detail

**Competing risks…** handles units that can fail in more than one way,
estimating the chance of each kind of failure. *Try it:* sample *Pump
failure modes*. More detail

#### Life data with predictors

**Proportional hazards…** and **Parametric survival regression…** relate
survival to other columns (treatment, age, temperature): which ones
shorten or lengthen life, and by how much. *Try it:* samples *Leukemia
with covariates* and *Capacitor life test*.
More detail

**Life–stress models…** uses tests run at high stress (heat, voltage) to
predict life at normal use. *Try it:* sample *Device-A accelerated life
test*. More detail

**Fatigue (stress–life) curves…** fits the curve of cycles to failure
against stress from fatigue tests, counting specimens that never broke
(run-outs), and gives the stress a part can take for a given number of
cycles. *Try it:* sample *Steel fatigue*.
More detail

**Degradation…** predicts failure times from measurements that wear down
over time, before anything has actually failed. *Try it:* sample *Laser
degradation*. More detail

#### Field and repair data

**Warranty returns…** forecasts future returns from the sales and returns
recorded so far. *Try it:* sample *Monthly warranty returns*.
More detail

**Repairable systems…** analyses machines that are repaired and put back
into service: are repairs becoming more or less frequent? *Try it:* sample
*Pump repairs*. More detail

**Reliability growth…** tracks whether a product under development is
failing less often as fixes go in. *Try it:* sample *Prototype failures*.
More detail

#### Planning

**Test plans…** works out how many units to test, and for how long, to
demonstrate a reliability target. It uses no data (any open table will do,
even a new empty one).
More detail

### Series and Signals

*In the window's menu bar, find this menu under **Analyze**.*

Data recorded in order: series over time (daily sales, monthly demand),
signals sampled along an axis (spectra, vibration traces) and images.
Describe the pattern, forecast what comes next, filter out noise and find
the frequencies hidden in the data. The rows must be in time (or x)
order.

(Picture: The Series and Signals menu)

Each heading below is a submenu of the Series and Signals menu: rest the
pointer on its name to see its items.

#### Explore

**Series description…** plots the series and shows how each value relates
to earlier ones (autocorrelation), which reveals trends and seasonal
cycles. *Try it:* sample *Monthly electricity demand*.
More detail

**Decomposition…** splits a series into trend, seasonal pattern and what
is left over. *Try it:* sample *Monthly electricity demand*.
More detail

**Trend models…** fits a straight line or curve through time, such as an
S-shaped adoption curve, and extends it. *Try it:* sample *Product
adoption*. More detail

**Cross-correlation…** finds whether one series leads another, such as
advertising spend leading sales by two weeks. *Try it:* sample
*Advertising and sales*.
More detail

#### Forecasting models

**Exponential smoothing…** forecasts by weighting recent values most, with
trend and seasonal parts if needed. It can pick the best form for you.
*Try it:* sample *Hotel occupancy*.
More detail

**ARIMA…** is a flexible family of forecasting models built from a
series' own past values and past errors; it can also search for the best
model automatically. It can also use another column that drives the
series, such as fuel feed driving a kiln's temperature, and forecast from
planned values of it. *Try it:* samples *Reactor temperature* and *Kiln
fuel feed*.
More detail

#### Signals and spectra

**Smoothing…** irons out the noise in a signal measured point by point,
such as a sensor trace, and draws the raw and smoothed signals together.
*Try it:* sample *Machine vibration*.
More detail

**Derivatives and integrals…** gives the rate of change and the running
total (area under the curve) of y against x, and can resample the curve at
evenly spaced x. *Try it:* sample *Machine vibration*, where integrating
acceleration gives velocity.
More detail

**Baseline correction…** removes the slowly varying background under a
spectrum or chromatogram so the peaks sit on zero. *Try it:* sample
*Raman bands*.
More detail

**Peak finding…** lists the peaks that stand out from the noise, with
their positions, heights, widths and areas. *Try it:* sample *ECG-like
signal*, where the peaks are the heartbeats.
More detail

**Peak fitting…** separates peaks that overlap by fitting a peak shape to
each, gives their centres, heights, widths and areas with standard errors,
and says how many peaks the data support. With many curves it fits them all
and makes one table. *Try it:* sample *Raman bands*.
More detail

For signals recorded many times a second (sound, vibration, sensors). Give
an x (time) column or the number of samples per second, and a group column
if several runs are stacked in one column.

**Fourier spectrum…** shows which frequencies a signal is made of, such as
a 50 Hz hum, lists the strongest ones, and can draw a spectrogram of how
they change over time. *Try it:* sample *Test bench signals*.
More detail

**Digital filter…** keeps or removes a range of frequencies: smooth away
fast noise, take out slow drift, or cut one interfering frequency, and
save the result as a column. *Try it:* sample *Test bench signals*.
More detail

**Convolution and correlation…** finds the delay at which two signals
match best, finds repeating patterns in one signal, smooths or un-blurs a
signal with a kernel column, or traces its envelope. *Try it:* sample *Test
bench signals*.
More detail

**Wavelets…** splits a signal into detail at each scale, removes noise
while keeping sharp steps, and draws a scalogram of which frequencies are
present at each moment. *Try it:* sample *Test bench signals*.
More detail

#### Images

For pictures opened as data (one row per pixel, with x and y columns):
microscope and camera images, surface scans, scanned prints.

**Image spectrum…** shows the repeating patterns in an image as bright
spots in its 2-D spectrum, lists the strongest with their spacing and
direction, and shows how detail falls off from coarse to fine. Radial
profiles cut the spectrum along the directions you type (across and up
the image by default), so a pattern that runs one way shows as peaks in one
profile and not the other. *Try it:*
sample *Machined surface scan*.
More detail

**Image frequency filter…** smooths or sharpens an image, removes slow
shading, or notches out a regular pattern such as tool marks, and saves the
filtered image as a column. *Try it:* sample *Machined surface scan*, where
removing the tool marks reveals a pit.
More detail

**Image registration and deblurring…** sharpens an image blurred by a
known amount, finds how far a second image is shifted and lines it up, or
shows the image's 2-D autocorrelation. *Try it:* sample *Blurred and
shifted scene*.
More detail

### Visualize

Building your own graphs. (Every analysis draws its own plots too; this
menu is for pictures you design yourself.)

(Picture: The Visualize menu)

**Graph canvas…** opens a blank graph: an empty plot area waiting for
data. Drag a column from the Variables list and drop it on the plot: on the
strip at its left for the vertical axis, on the strip below or anywhere
else for the horizontal axis, and the graph appears. Or press **Choose
variables…**, pick the columns from lists and press **Draw**. You can also
drag columns onto the boxes along the top: X axis, Y axis, Color and
Facets (small panels, one per group); **More encodings** shows the rest,
such as marker size and shape. Then add layers with the buttons in the
**Layers** row (points, smoother, fit line, box plot, violin, bars,
histogram, contours; **More…** has the rest). Each layer that is on gets a
chip whose ⚙ holds its settings. Points you select are highlighted everywhere, as in reports.
You can also drop a column straight onto the graph: while you drag, the
edges and centre light up (bottom for the horizontal axis, left for the
vertical axis, top and right to split into panels, centre for colour).
To take a column off again, drag its chip on the shelf (or its axis title
on the graph) away from the graph and let go; drag it onto another shelf or
edge to move it instead. Graphs with several columns up the side stack
their panels with the plot areas lined up on the left.
The **Filter** in the row under the layers can step through a column one level at a time, with a
**▶ Play** button, to watch the graph change level by level.
The canvas's **Chart** list also offers pie and donut charts, radar,
polar and ternary charts, wind roses, waterfall charts, ridgeline plots and
vector fields; a lollipop chart is a choice in the bars layer's settings.
*Try it:* samples *Harbour weather*, *Household budget* and *Soil texture*.

Put a column on the **Right axis** shelf to draw it against a second scale
on the right. **Plot settings** can leave gaps in an axis (axis breaks,
each piece with its own scale and share of the axis if you like) and takes
titles with simple math, such as `x_1`, `x^2`, `\alpha` or
`\frac{a}{b}`. **Reference lines…** (in Plot settings, the plot's
right-click menu, or at the end of the canvas's Chart row) draws lines
across a plot at a value you type or at the mean, median, a percentile,
mean ± some SDs or control-chart limits, which move when the data change.
It also shades bands, such as a specification range, behind the data.
More detail

On the canvas, the **Chart** list also offers ready-made pictures: a
*clustered heat map* (a grid of colored cells with similar rows and columns
put together), an *estimation plot* (how far each group's average is from a
reference group, with a range of plausible values), and *Sankey*, *chord*
and *network* diagrams of flows between categories. The *Brackets* layer
marks which groups differ, with p-values or stars (its ⚙ settings pick
which pairs to show, the star cut-offs and an "ns" label); the *Hulls* layer draws
an outline around each group of points. *Scatter with margin histograms*
adds a histogram of each axis's column beside a scatter plot. Under one
column, the *ECDF* layer shows the share of rows at or below each value,
and the *Line* layer's ⚙ settings can shade under the lines or stack the
groups as a stacked area chart. *Try them:* samples *Reading trial*,
*Parcel flows*, *Regional climate* and *Energy mix*.

Right-click a graph to **add text, an arrow, a line or a rectangle**; drag
it to move it, double-click to edit it, or click it and nudge it with the
arrow keys. The *Summary* layer's ⚙ settings can write numbers beside each
group's point (mean, standard deviation, standard error, confidence
interval, median, n and others); summary points are drawn on top of the
data. **Drawing order** (in the ⋯ at the end of the layers) puts one layer in
front of another, and **Edit key…** renames, hides or reorders the entries
of the key.

**Graph from pipeline file…** rebuilds a graph you saved earlier, on the
current table, as long as it has columns of the same names. Handy for
making the same chart every month.

**Scatterplot matrix…** draws a scatter plot for every pair of the
columns you choose; it is the same command as in the Multivariate menu.

**3-D scatter plot…** places rows in a box by three columns; drag to turn
it. *Try it:* sample *Hillside survey*.
More detail

**Contour and surface plot…** draws a map of one column over two others,
as a coloured contour map or a 3-D surface. The plot's **Plot settings**
choose the colours (or plain lines). *Try it:* sample *Hillside survey*.
More detail

**Image plot…** shows a column as a picture, one coloured square per row
placed by its x and y columns: the way to look at a table opened from an
image file. Drag a box over part of the picture to select those rows.
More detail

**Figure page…** puts several plots on one page for a paper or poster,
lettered A, B, C. Right-click a plot and choose **Add to figure page** to
add it, then set the page size (in millimetres or inches) and the number of
columns, and save the page as one picture or PDF. *Try it:* sample
*Longley*, with its quantile plot and scree plot.
More detail

### Scripts

Repeating work automatically. Scripts are written in Rhai, a small
programming language. You do not need to write one to use the app;
recording is the easy way in.

(Picture: The Scripts menu)

**Script window** opens an editor where you can write and run scripts
that work on your open tables.

The editor helps as you type: it suggests function and column names
(press Tab to accept), highlights the matching bracket, folds long blocks
away (the ⊟ marks in the margin) and finds and replaces text (**Find…**).

**Open script…** loads a script file into the Script window.

**New notebook** starts a notebook in the current table's project: a page
of notes and small pieces of script, each run on its own with its results
shown right under it. It is a good way to keep a worked analysis with your
notes. Notebooks are saved with the project.

**Notebooks** lists the project's notebooks so you can open one again (it
appears once a project has a notebook).

**Run script over a folder…** runs one script on every data file in a
folder and collects the results in a table, for example to analyse each
month's file the same way.

**Record actions** writes down what you do from now on (opening tables,
edits, analyses and their options) as a script that repeats it. To stop,
choose **Stop recording**, which takes its place in the menu; the script
appears in the Script window.

More detail: Scripting and recording.

### Help

(Picture: The Help menu)

**Ask the manual…** (F1) answers a question typed in your own words,
such as *how do I compare two groups?* or *bell curve*. It lists the five
sections of this guide and the Reference Manual that fit best, with the
matching sentence, and shows the one you click in full. Everyday words
work: *average* also finds *mean*, and small spelling slips are fixed. When
a section describes a menu item, a button opens that item's dialog straight
away. It works offline and uses no AI: the answers are the manuals' own
words. More detail

**Quick guide** opens this guide as a PDF in your computer's PDF viewer
(Preview on a Mac, your default PDF app on Windows or Linux). The guide is
built into AnovaCraft, so it needs no internet connection and always matches
the version you have.

**Reference manual** opens the
Reference Manual the same way: a PDF that
describes every option, report section and method in detail. Its contents
page and bookmarks link to every chapter.

**Validation study** opens a paper, also as a PDF, that reports how the
accuracy of AnovaCraft's results was checked: every analysis compared with
certified or independently computed reference values, how many digits agree,
and the problems the checks found and fixed. It describes the version you
have. More detail

**Keyboard shortcuts** lists every shortcut key.

**Show crash reports** opens the folder where AnovaCraft writes a short
report each time it stops on an internal error. If you report a problem,
attach the newest file there.

If AnovaCraft ever closes unexpectedly, your work is not lost: a couple of
seconds after each change (and at once when you switch to another app) it
keeps a copy of each project with unsaved changes and of unsaved text in the
Script window, and the next time it starts it offers **Restore unsaved
work**. Click **Restore** to open
the copies (save them to keep the changes), **Discard** to delete them, or
**Decide later** to be asked again next time.

**About AnovaCraft** shows the version number and AnovaCraft's licence
(Apache 2.0 or MIT, whichever you prefer), with links to both manuals and to
their pages online, and a note that it is an independent project. Its **Open-source licences** button lists the fonts,
icons, data and software libraries AnovaCraft is built with, with each one's
copyright notice and licence.

### Glossary

Words you will meet in reports, in plain language. The
Reference Manual
gives the formulas.

**Column, row.** A row is one thing measured; a column is one measurement
taken on each of them.

**Continuous, nominal, ordinal.** The kinds of column. *Continuous*
columns hold measurements you can average (weight, time). *Nominal* columns
hold categories with no order (supplier, colour). *Ordinal* columns hold
categories with an order (small, medium, large). The icon beside each
column in the sidebar shows which it is, and you can change it by
right-clicking the column.

**Mean, median.** Two kinds of average. The *mean* adds everything up and
divides by how many there are. The *median* is the middle value when they
are sorted, so a few extreme values do not pull it around.

**Standard deviation.** How spread out the values are: roughly, the typical
distance of a value from the mean.

**Distribution.** The overall shape of a column's values: where they
cluster, how widely they spread, whether they are lopsided.

**Normal distribution.** The symmetric bell-shaped curve. Many methods
assume data look roughly like this.

**Outlier.** A value far from the others. Check it before you trust or
discard it.

**Hypothesis test.** A way of asking whether a pattern in the data could
easily be due to chance alone.

**p-value.** How surprising the data would be if there were really no
effect. Small p-values (by convention, below 0.05) suggest a real effect.
The app marks them with stars: \* below 0.05, \*\* below 0.01 and
\*\*\* below 0.001. A p-value is not the size or importance of an
effect.

**Confidence interval.** A range of plausible values for something
estimated from the data, such as a mean. A 95% interval is built by a
method that captures the true value 95 times out of 100.

**Response, factor, predictor.** The *response* is what you are trying to
explain or predict. *Factors* and *predictors* are the columns you think
affect it.

**Model.** An equation that describes how the response depends on the
predictors.

**R² (R-squared).** The share of the response's variation that a model
explains, from 0 (nothing) to 1 (everything).

**Residual.** The gap between an actual value and the model's prediction.
Patterns in residuals hint that the model is missing something.

**Interaction.** When the effect of one factor depends on the level of
another (for example, a fertilizer that only helps in sunny beds).

**ANOVA.** Analysis of variance: a family of tests that compare means by
splitting the variation in the data into parts.

**Design of experiments (DOE).** Planning which combinations of settings to
try so that a few runs tell you as much as possible.

**Control limits.** Lines on a control chart showing how far a stable
process normally wanders. Points beyond them call for a look.

**Specification limits.** The limits a product must meet, set by the
customer or engineer. Not the same as control limits.

**Capability (Cpk).** How comfortably a process fits inside its
specification limits. Higher is better; 1.33 is a common target.

**Censored.** A unit that had not failed when observation stopped. We only
know it lasted *at least* that long. Reliability methods use these rows
too.

**Selected, excluded, hidden.** Row states. *Selected* rows are highlighted
everywhere. *Excluded* rows are left out of analyses but stay in the table.
*Hidden* rows are left out of plots.

**Missing value, imputation.** A *missing value* is an empty cell.
*Imputation* fills it with an estimate; *multiple imputation* makes several
filled-in copies, so results show how much the unknown values matter.

**Prior, posterior.** Words from Bayesian analysis. The *prior* is what
you believed before seeing the data; the *posterior* is the updated belief
after seeing them, given as probabilities.

**Bayes factor.** How many times more likely the data are under one
explanation than another (for example "a difference" against "no
difference"). The report labels its size: from 3 upwards (or 1/3
downwards) it calls the evidence at least moderate.

## Part 2: Feature list by menu

What the application does today, organized by menu. Each analysis opens a
report of collapsible sections; the sections listed as *options* are added or
removed in place from the report's **⋯ Options** menu, where each on/off option is a
switch (label at the left, switch at the right; the knob sits at the right
end when on) under a **Show in report** heading, followed by **Save to the
table ›** (the columns the report can add), the report's actions (Edit
analysis…, Open in window, Add to dashboard, Duplicate on another table…,
Filter rows…, Export report…, Copy as script, Bootstrap a table), Collapse /
Expand all sections, Reset all plot views and, in red at the foot, Remove
report; options that fit only some models (the one-way options of a linear
model) are listed only for them. Every plot takes part in
linked brushing: selecting rows anywhere highlights them everywhere.
Right-clicking any plot (or its section heading) saves it as a PNG picture
(drawn from the plot itself at 300 ppi, not a screenshot) or as an SVG, PDF or
EPS figure, at the plot's on-screen proportions and current axis ranges
(titled with the section; groups keep their colour and marker shape; excluded
rows drawn hollow and gray, with a key entry). The same menu on a Response
Explorer panel saves every panel at its current settings, and on the 3-D
Response Surface saves the surface at its current angle and settings. It also
copies the plot (**Copy plot**: PDF, PNG and SVG on the clipboard at once) and
opens **Save plot as…** for a size on paper, resolution, background, font
and text size (see Plots (everywhere) ▸ Figure output).
Right-clicking a report table (or its heading) copies it as tab-separated text
for a spreadsheet or document, or saves it as a data table in the current
project or in a new tab, or
bootstraps it (**Bootstrap this table…**, also under ⋯ Options ▸ Bootstrap a
table; see Compare ▸ Bootstrap of any report table); numeric
columns in report tables are right-aligned with their decimal points lined
up (Settings can turn that off and add thousands separators; copies keep the
plain numbers); a table's rules run under all of its columns, and contents
cut off at the pane's edge fade there with a ▸. Collapse all and Expand all,
buttons on a bar above the reports (a rule under it), close every report to
its title or open everything; a folded report is one line, its kind in
semibold before its title; a report's
⋯ Options menu (with Export… and ×, on a row of their own above an open
report's title, so the title has the whole width) collapses or expands its
sections, and the **Export…** button beside it (also ⋯ Options ▸ Export report…) saves the report as a document
(see Reports as documents under Data and documents), and the × beside it removes
the report (not shown on a dashboard tile or in a report's own window, where
Remove report stays in ⋯ Options) (Undo remove, in a note floating just above the status bar, puts it back for 30 seconds). A
faint note beside each report says how many rows are excluded; clicking it
selects them. With two to four reports, a Go to line lists their titles and
scrolls to the one clicked; with more, a Go to ▾ list holds them. Long
titles there and long table and report names in the sidebar are shortened so
that they stay told apart: where two share their start, the kind is kept with
the words where they differ ("Linear Model: …Time + Pressure"), otherwise
the end is cut; numbers are never cut in two. The line
on how to work plots shows only while the getting-started tips are on.
The results scroll up and down only: reports keep to the width of their
window. Long section titles wrap onto more lines, rows of controls (plot
settings, graph canvas shelves and choices) wrap where they run out of
room, and anything that cannot shrink (a table of many columns, a diagram
sized by its text) scrolls sideways inside its own section.
**Report row filter:** ⋯ Options ▸ Filter rows… gives any analysis report
its own filter (ticked levels of categorical columns, intervals of
continuous ones, shown as editable chips under the title); the report
recomputes from the matching rows and notes how many it filtered out, while
the table's row states, its grid and other reports are untouched. Saved with
the report in projects and scripts (`row_filter`). **Filter panel** (on the
Row filter line) shows the conditions as a form: a level list with all /
none per categorical column, from / to sliders per continuous one, and
**Step through** one level at a time (a continuous column as a moving
window of fixed width) with Previous, Next, Play / Pause and seconds per
step; each step recomputes the report. **Dropping a column on an axis:**
dragging a column from the variables list onto a report plot's axis that
shows the report's own column (a model's response, a distribution's or a
chart's column) outlines the axis and says what will happen; letting go
re-runs the report on the new column, as the column picker does (columns
of another kind, or used in another role, are refused with a note).
**Column picker:**
reports built on one response or measured column (linear, generalized
linear, penalized and stepwise models, distributions, control charts,
capability, bivariate Y, multi-vari, analysis of means) step through other
columns of the same kind with Previous / Next or a list, keeping every other
setting; capability studies keep specification limits per column, edited in
place beside the picker.
P-values below 0.05 are marked with stars after the value (*** p < 0.001,
** p < 0.01, * p < 0.05, as in the Effect Pareto) in strong text, with a key
under the table (Settings can turn this off); where a table also has adjusted
p-values the stars mark the adjusted ones (key "Adjusted p: *** < 0.001, …"),
and a table of several adjustments side by side marks none.

Every dialog works the same way: it opens centred but can be moved and
resized (and reopens where it was left); column roles are chosen from lists
with measurement-level icons, a filter box, All / None, Shift-click ranges
and drops from the sidebar's variables, starting from the columns selected in
the grid; a list with more entries than it shows fades out under a ▾ (▴ once
scrolled) and scroll bars are always drawn wherever there is more to see; the foot says what is missing (⚠, also on the button's hover) or
what will run on how many rows (excluded rows counted); **Run** for analyses,
**Create** for designs and tables, Cancel and Reset; Enter runs
(⌘/Ctrl+Enter in a text field, or presses Cancel or Reset when it has focus) and Escape cancels; settings most people leave
alone sit under a closed **More options**; and each dialog remembers its last
settings per document while the app runs, including a dialog left open when
switching to another document. Analysis dialogs have a **Script** toggle
showing the Rhai call their settings make, live, with Copy script. The dialog
in front dims the workspace behind it (clicks and drops still reach it).
Random seeds are entered up to 2⁵³ − 1 (and
clamped there when read from a file or script), so every seed saves exactly, and a seed gives the same draws (and the same sample data) on macOS, Windows and Linux. **Edit analysis…** in a report's
⋯ Options menu reopens its dialog filled from the report: **Update**
replaces it in place, keeping its display options and plot sizes, **Run as
new** keeps both.

Keep this file current: any change a user can see updates it, and the user
manual (`docs/manual`), in the same commit (see CLAUDE.md). Methods follow published definitions, cited in the source;
"Verified" notes the independent reference each area is tested against.

---

### Platforms

- Desktop app for macOS, Windows and Linux.
- Read-only web dashboard viewer (Publish as web app…).
- **iPhone app** (on the App Store in the same app as the iPad version, or
  built from `ios/AnovaCraft.xcodeproj`, see `docs/developer/iphone-build.md`;
  the manual's "The iPhone app" page): a
  companion built with native iPhone controls on the same engine. Projects
  (every table) and data files open from Files and iCloud Drive and reopen
  from Recent; New project and New design head the Projects tab, the
  sample datasets are grouped by topic and open with their reports, and a
  tip of the day (Next tip; off from its ✕ or Settings) tops the tab. Open documents autosave a few seconds
  after each change and when the app leaves the screen, and reopen with their
  unsaved work after a force close or crash (a copy that cannot be read goes to
  the Recovered folder in the Files app). Reports show as
  collapsible cards: tables with aligned numbers and wrapped row labels
  (wide ones shrink, then scroll sideways), the Effect Pareto as labelled
  bars with the p = 0.05 rule, and every plot drawn natively (scatter and
  fit plots, control charts, bars, box plots, survival curves, Pareto charts,
  heat maps, word clouds, images, decision trees, cause-and-effect diagrams)
  with the desktop's gestures: draggable axis rulers, box, lasso and tap selection
  linked through the row states to every plot and the data grid, double-tap
  or Reset view, and full screen. Tapping a point shows its row, its values
  and the columns chosen for tapped points (the desktop's Show on hover in
  plots). Each plot card's ⋯ menu has Copy plot (PNG and PDF), Save plot
  as… (PNG, SVG, PDF or EPS at a size on paper with journal column widths,
  resolution, font, text size and transparent background, with a preview),
  Add to figure page, Plot settings… (titles, axis ranges, tick spacing,
  grid lines, minor ticks, tick marks, number format, key, equal scale,
  reference lines and bands at typed values or statistics) and Copy and
  Paste plot style (onto the plot, its report or every plot of the
  project), also in the full-screen plot's menu, all kept in the report's
  plot styles so the desktop shows the same; axis breaks and typed tick
  labels from the desktop are drawn on the phone. Each card's ⋯ menu (and the toolbar's)
  holds, in submenus, the report's "Save to the table" columns (predicted values, residuals,
  prediction formulas, scores, …), its "Show in report" switches, Settings… (the
  report's choices, numbers and lists edited in place: pairwise, Dunnett and Hsu
  comparisons, chart type and run rules, tolerance and outlier tests, a
  comparison's level and alternative, …), Edit analysis… (the report's form
  filled from its settings: Update or Run as new), the row commands
  (exclude, include, hide, invert) and the rest of the desktop report menu:
  open listed models as reports, add proposed runs, save forecasts/limits/stacked/report tables as data
  tables, collapse or expand all, add to dashboard, duplicate on another table, copy as script, export
  as each report format and remove the report (also by swiping it on the table page); Refresh from
  source in the Data menu; sample projects under Sample data; the Response Explorer has a draggable
  setting line and a slider or level picker per factor, typed values, Reset
  settings and Save as figure (PNG, SVG, PDF, EPS); the 3-D surface
  profiler turns under one finger after a touch and hold (with a haptic tap; a swipe scrolls the page), pinches to zoom and follows the explorer's settings, with
  observed rows tappable to select them, typed factor settings, grid
  divisions, contour levels, contours on the surface and floor, grid lines
  and Save as figure; predictive model reports have the desktop's model
  explanations (partial dependence with ICE curves, Shapley values for the
  selected row, Save Shapley values); several-responses reports have the
  linked Response Explorer, goals, constraints, Find best settings, the
  simulation setup with its specification region, Find robust settings and
  Save simulated runs as a new table;
  3-D scatter reports and the 3-D
  Surface of Contour and surface plot reports turn under a finger the same
  way (angle saved, tap to select), and contour plots have *Contour look…*
  (filled or lines, colours, reverse, centre, levels, fixed range, opacity); a table's ⋯ menu offers
  Bootstrap; double-tapping a
  tree node hides its branches. Share makes a PDF. A table's rows scroll in
  an editable grid with level icons, excluded rows marked and selected rows
  highlighted: cells edit in a bar above the keyboard (Return moves down),
  tapping row numbers and column headings selects rows and columns (Select
  mode for several), and the selected columns start the next analysis or
  Data operation form in its main roles; pressing column names and row
  numbers opens insert and delete menus (one or several rows or columns, formula
  columns before or after, delete the selected rows or columns), a column editor sets name, data type, measurement level,
  formula, value labels and a date column's display (decimals of seconds, offset
  from UTC, swap day and month), Rename table in the Data menu, an Edit menu and held-cell menu cut, copy (with or
  without column names), paste, clear and fill down blocks of cells, a find bar finds,
  replaces and selects matching rows, column charts above the names select a bar's
  rows, a Whole text editor shows long cells, and Undo/Redo
  cover every change made on the phone. Every analysis has a phone
  form with its dialog's settings and defaults (listed by menu, searchable).
  The Data menu opens as a half-height sheet over the grid and has the
  desktop's: row states (select all, select
  rows where by conditions or a formula, exclude and include, select
  excluded, hide and show, colour and marker by column with its key), row
  subsets, sort, remove duplicates, subset and sample, use row as column
  names, stack, unstack, transpose, distance matrix, combine rows, join,
  summarize by group, recode values, impute, new random and rank columns,
  each with a preview; tables made by an operation open beside their
  source, say when a source changed, and update from it. New design makes every design
  the Design menu creates (factorial, screening, response-surface, optimal
  and split-plot, space-filling, mixture, robust-design arrays, gauge
  worksheets) from a form with its dialog's settings, previewed as they
  change, and opens it as a new table; a table also offers Augment design
  and Simulate responses.
  The Scripts tab has the script editor (Rhai highlighting,
  line numbers, error lines marked and tapped to from the output log,
  matching brackets, ⊟/⊞ block folding with Fold all and Unfold all,
  completion of script functions and column names above the keyboard, find
  and replace, unsaved text kept as a draft), runs a script or its selection on the open tables in the
  background with Stop (the table `current_table()` returns shown as
  Runs on: under the title and picked there, named with its project;
  Run script on a table's screen starts one on that table), keeps the edits as one undoable change (a table
  edited meanwhile keeps its edits and gets the script's version as a new
  table), the scripts folder (Files) and scripts kept in projects (offered
  to run when the project opens), notebooks (cells sharing variables until
  Restart, outputs as text, tables and links to new reports, saved in the
  project file), Record actions (opens the recorded script in the editor)
  and formula columns with function and column browsers, a live preview,
  the formula set out as mathematics and the stored type.
  A new graph opens on a page laid out like its finished report, with a
  blank plot taking dropped columns (left strip Y, bottom strip or plot X)
  or Choose variables…. The graph builder puts columns on shelves by drag and drop (or by
  tapping), with every chart form, layer and layer setting, scales, titles,
  key (rename, hide, reorder) and row filter (stepped with ◀ ▶ and Play),
  axis settings (range, ticks, grid, axis break), reference lines and bands,
  notes (text, arrow, line, rectangle), column pickers, Tap/Box/Lasso row
  selection on the picture and graph files (save and open pipeline JSON);
  graphs save as reports, export as PNG, SVG, PDF or
  EPS and join the figure page (panels, page size, letters, PNG/SVG/PDF/EPS
  with CMYK and transparency). New dashboard opens a setup page (name, reports to pick, text tiles,
  order, Create dashboard). Dashboards show their tiles in reading order (report tiles live,
  with plot gestures, Response Explorer and 3-D surface)
  with shared filters and column switchers, add and arrange report, graph
  and text tiles (graph canvas tiles edited in the graph builder), undo and
  redo their changes, export as a web page and publish as a web app. Reports take a
  row filter, a column switcher and (capability) specification limits from
  their ⋯ menu, shown as chips under the title. Forms have Copy script,
  Show in report… switches set before running and Recode values…;
  Nonlinear regression offers the curve templates. Open also takes
  pictures (grey or colour, shrink, cut out or keep all), Parquet, Stata,
  SAS transport, .xlsm and .xlsb; projects keep folders (Folders page:
  new, rename, nest, move, remove); Scripts runs a script over a folder of
  files into a Batch results table; Help lists crash reports and has the
  AI and Shortcuts page; a hardware keyboard has ⌘1–4, ⌘O, ⌘S, ⌘Z/⇧⌘Z and
  ⌘↩. File: new tables (empty, from
  the clipboard, from a template), import from the web and databases,
  choosing where a table starts when opening, Save and Save as of the whole
  project (data, row states, reports, dashboards, notes), templates, adding
  and removing tables, export of data, image columns and all reports, and
  project notes. Settings for appearance, text size, report numbers,
  opening data and report export. The Manual tab has the iPhone app's own
  Quick Guide (a first analysis, the four tabs, every analysis menu in plain
  language) and Reference Manual (every screen, menu and gesture, and every
  analysis form's fields), searched offline and opened as PDFs with the
  Validation Study, plus About and the open-source licences.
- **iPad app** (on the App Store, one purchase with the iPhone and Mac App
  Store versions; or built from source with
  `scripts/build-ios-app.sh` or `ios/AnovaCraft.xcodeproj`, installed with
  Xcode on one's own iPad or run in the iPad Simulator, or archived and
  uploaded to TestFlight with `scripts/archive-ios-app.sh`, see
  `docs/developer/ipad-build.md`; the manual's "The iPad app" page). The whole app runs, drawn with Metal, as a scene-based iPad
  app. On the iPad, File ▸ Open and the import items show the system's
  document picker (On My iPad, iCloud Drive and other storage), and files
  open where they are, so Save writes back to them; saving under a new name
  writes to On My iPad ▸ AnovaCraft (numbered rather than replacing a file),
  and the picker then offers a copy anywhere else; Help ▸ Quick guide and
  Reference manual open in the system's document preview; reports and grids
  opened in a window of their own float inside the app's one window; Open
  script, templates and graph pipelines use the same picker. AnovaCraft
  projects open from the Files app (Open in AnovaCraft), as do data files;
  the window follows Split View and Stage Manager sizes, with a compact
  layout below 700 points wide (the sidebar shown on request over the
  workspace, menus scrolling sideways) and the screen's safe area kept
  clear; after iPadOS ends the app in the background, the next launch
  reopens the projects that were open and restores unsaved changes without
  asking. Copy plot,
  reading other apps' clipboard text, choosing a folder and Publish as web
  app… are not available there yet. The iPad version has the same design
  as the desktop app in a touch layout (two-finger scrolling on a trackpad
  or Magic Keyboard and mouse wheels scroll lists, reports and the grid;
  Settings ▸ AI and Shortcuts explains the Shortcuts and Siri actions):
  slightly larger text (Large matches the iPad's own body text), controls
  and menu rows at least 38 points tall, 12-point small print, larger check boxes,
  rounder corners, always-shown scroll bars, a wider sidebar, dialogs that
  open as wider sheets in the middle of the window, the data grid's extra
  commands under "⋯ More", report commands under the title in a narrow
  pane, and tables opening on Results rather than Side by side in portrait;
  the analysis menus folded under one Analyze menu (File, Edit, Data,
  Analyze, Design, Visualize, Scripts, Help), and menus that still do not
  fit scroll sideways behind a ▸ cue. A view opened in a new window fills
  the workspace under a "‹ Back" header instead of floating; sheets have
  a finger-sized close button and keep Reset, Cancel and Run in view.

### Data and documents

- **Window layout and look:** a grey source-list sidebar (the shown table
  filled in the accent blue, its reports and graphs listed under it with
  chevrons to fold them, then the variables; at its foot one line of row
  counts, the row subset and the project's Notes, folded unless the project
  has notes; drag its right edge to make it as narrow as 100 points, long
  table and report names then shortened in the middle with "…" so their
  start and end both stay readable (the whole name on hover), and the width
  is kept for the next start);
  a toolbar over the center area with the table's name, its row
  and report counts, a segmented Data / Results / Side by side switch in the
  middle and Open in window (a window glyph and its label, grey under the
  pointer) at the right; reports laid out as document pages
  with side margins, each headed by its kind in small blue capitals over a
  large title (click it or its chevron to fold), sections with chevrons and
  space between them, and tables ruled with hairlines under a semibold grey
  heading row; document tabs and the status line on a quiet grey strip;
  plots on a softly tinted canvas with rounded corners and the Effect Pareto
  on a card of the same tint, its bars thick with rounded corners.
  Type is Inter at 13 pt with Inter SemiBold for headings. Dialogs put Reset
  and Script at the left and Cancel then the main button (filled in the
  accent blue) at the right.
- **Dialogs in windows of their own:** on macOS, Windows and Linux every
  dialog and tool window (analysis and design dialogs, Settings, About, the
  Script and Notebook windows, Save plot, Figure page, the key and note
  editors) opens as a window of its own with the system's title bar, so it
  can be moved anywhere on the screen, outside the app's window or onto
  another display. It opens centred over the app's window (or where it was
  left earlier in the session), sizes itself to its contents and follows
  them as they grow or shrink (drag its edges to make it larger), and closes
  with its close button, ⌘/Ctrl+W or Escape (dialogs with Cancel). On macOS
  it floats in front of the app's other windows and hides while another app
  is active, as utility panels do. Columns dragged from the sidebar drop
  into its lists. Questions answered by their own buttons (unsaved changes,
  restore unsaved work) stay inside the main window, as do dialogs asked for
  from a view in a window of its own (they open in that window). Where a
  dialog is drawn inside a window (and on the iPad and the web) it has a
  plain title bar in the window's own colour, the title centred in 14 pt
  Inter SemiBold and a small grey × that gets a round grey fill under the
  pointer, a hairline edge and wider margins.
- **Menus and title bar by system:** on every system (as on the iPad) the
  menus are in a row under the title bar, with the analysis menus folded
  under one Analyze menu: File, Edit, Data, Analyze, Design, Visualize,
  Scripts, Help. Moving the pointer quickly between submenus lights only
  one row at a time. On macOS the app draws the window's title in the
  transparent title bar, right of the close, minimise and zoom buttons;
  dragging the title bar moves the window, a double click zooms it, and in
  full screen the menu row moves to the top. The system menu bar keeps an
  AnovaCraft menu (About, Settings… ⌘, and Quit ⌘Q) and a Window menu.
  Settings ▸ "Show the menus in the Mac menu bar" puts the app's menus
  there instead (each analysis menu a menu of its own), with their
  shortcuts and check marks and a Window menu before Help, kept up to date
  as items are enabled, checked or renamed; a shortcut picked there reaches
  the window in front as its key press, so it acts on that window. The
  window's content then runs under the title bar: the close, minimise and
  zoom buttons sit at the top of the sidebar, and dragging the toolbar's
  empty part (or the strip at the top of the start page) moves the window,
  a double click zooms it. On Windows the app draws the title bar: its mark
  and the window's title at the left, Minimize, Maximize (or Restore) and
  Close at the right; dragging the empty part moves the window, a double
  click maximizes it, and the window's edges resize it. On Linux the
  system's title bar stays. Below the menu row the window is the same
  everywhere.
- **Menus inside the window:** the drawn menus, ⋯ Options, right-click
  menus and drop-down lists open on one raised panel (its own colour, large
  rounded corners, a hairline edge, a soft shadow) with 24-point rows; the
  row under the pointer is filled in the accent blue with white text,
  shortcuts sit at the right end of their row, and submenus end in a
  chevron (›). On/off items of the menu bar, choices among several and
  lists to pick from show a tick before the entries that are on; a report's
  on/off options are switches that turn white on the highlighted row.
  Remove report is red, and red under the pointer.
- **Grouped menus:** Model, Multivariate, Design, Quality, Reliability and
  Series and Signals show each group of items as a submenu (Model ▸ Linear
  models ▸ Linear model…), so no menu is longer than about 15 rows; a
  group of a single item stays in the menu itself, and Design's *This
  table* items stay at its top level. **Menus taller than the window**
  (any menu, submenu or right-click menu) fit inside it and scroll with no
  scroll bar: the cut-off edge fades with ▾ (▴), and resting the pointer
  there scrolls steadily; menu bar menus never cover the bar.
- **Documents and projects:** several projects open at once, each holding one
  or more tables, as tabs along the bottom edge and in the left sidebar
  (right-click a table: save its project, export, close; right-click a
  project's name: save or close the project). A one-table project shows as a
  single entry; a project of several tables shows as a foldable tree, with
  tables made from another indented under it, and its tabs framed as a
  group under a header with the project's name (click folds the group's tabs
  away, keeping the one on screen; right-click saves or closes the project). A project with unsaved changes shows a • on its tab and
  sidebar entry, and "(edited)" in the window title (checked by revision
  numbers, not by writing the project out, so it costs nothing on large
  tables; selecting rows is not a change, and undoing back to the saved state
  clears the mark). Asks once before closing
  a project with unsaved changes; closing one table of a project removes it
  from the project, asking first if other tables were made from it. File ▸ Open recent lists
  the last 10 files opened or saved (files with the same name are shown with
  their folders). Tables and projects are renamed in place
  (double-click the name in the sidebar or on a tab, or right-click ▸
  Rename…; Enter keeps, Escape drops): a table's new name is an undoable
  edit, a project's is saved in its file (`name`) and offered by Save project
  as…. File ▸ Add to this project (Empty table, Table from clipboard, Data
  file…) and the Open Data dialog's "Add to the open project" box put new
  tables in the active project instead of a new one.
- **Duplicate on another table…** (a report's or graph canvas's ⋯
  Options): the same report, with its display options, row filter, column
  picker and plot styles, on another open table. Columns of the same name
  match at once, names differing only in case, spaces, underscores or dots
  are offered, and a list per column asks for the rest (with a note when a
  chosen column holds another kind of values).
- **Project templates:** File ▸ Save project as template… writes a
  `.acrafttemplate` file (the project's reports, graph canvases, dashboards,
  scripts, notes and plot styles, and per table the columns they read and
  the formula columns they use, without data, row states, layout or derived
  tables). File ▸ New project from template… (or opening a template file
  from the Finder, Explorer or a drop) builds it on an open table or a
  data file per template table, or for a one-table template on each data
  file in a folder (one project, a table per file), with the same column
  mapping; formula columns are recomputed and renamed columns followed in
  formulas, reports and dashboard filters (with several tables, only when
  every table gives the column the same name; a note otherwise). Sample project: Tensile tests
  (invented).
- **Project tree and folders:** each table in the sidebar lists its reports
  and graph canvases under it (click one to show it, scrolled into view or
  its window brought forward; the chevron before the table folds them away), and a
  project's notebooks are listed with its dashboards. Folders group a
  project's tables, reports, canvases, dashboards and notebooks: right-click
  the project's name ▸ New folder, or any item ▸ Move to folder ▸ New folder
  (named in place), drag items or folders onto a folder (onto the project's
  name to take them out again) or use Move to folder; folders nest, rename
  in place and fold. Clicking a folder brings the windows of what it holds
  to the front (or shows its first table); right-click ▸ Open each in a
  window, New folder inside, Delete folder (what it held moves up a level).
  Folders are saved with the project (`folders`; optional, older projects
  open unchanged).
- **Start page:** shown at startup and whenever nothing is open (every menu
  stays in the menu bar). Start: New data table, Open a file or project,
  Import (text, spreadsheet workbook, Parquet/Stata/SAS file, database, web page), Paste from
  clipboard. Recent projects, most recent first, each with when it was last
  opened or saved ("Today, 14:32"), its tables and the first line of its
  notes; data files show rows and columns; Show all recent lists the rest.
  "What do you want to do?": six task cards naming their menu items
  (Distribution, Two or more groups, Linear model, Control chart, a design
  from the Design menu with no data needed, Exponential smoothing); with no
  table open a data task shows an "Open data for …" box in front (Choose a
  file…, Start an empty table, or a sample; Cancel or Escape) and opens its
  dialog on the table that opens; cards in a row share one height at any
  window width and the badge never wraps. Learn: Sample data (every sample by topic), Quick guide, Reference manual, and a
  rotating tip with Next (on its own line when the window is narrow). Icons are Lucide's, in light and dark.
  On first opening, the window grows just enough to show the whole page
  (whose height changes with the tip and the recent projects), up to the
  screen's height; it is not resized again after that.
- **Project notes:** free-text notes at the foot of the sidebar below the row
  counts (folded under their heading unless the project has notes), in a
  box 240 points tall that the grip at its top edge drags taller or
  shorter (the height is remembered),
  saved in the project file (version 3 form), following the project of the
  table you work in; they can move into a window of their own, which follows
  the project too.
- **Views in windows of their own:** a dataset's data grid (Open in window at the
  toolbar's right end, with Data shown), its results (New
  window with Results or Side by side shown) or a single report (Open in new
  window in its ⋯ Options and title right-click menus) opens in a native
  window titled "dataset · view · AnovaCraft", with Back to main window. The
  main window shows a panel in its place (Show window, Bring back here; in
  Side by side the other view fills the width under a one-line note); the
  dataset keeps its tab and list entry, marked with a window symbol (tooltip
  names the views). Closing such a window (close button, ⌘/Ctrl+W, Back to
  main window) puts the view back; closing the dataset closes its windows.
  Menus, dialogs and the sidebar act on the dataset of the window used last
  (the sidebar and status bar name it); shortcuts work in every window on its
  dataset; selections show in every window at once; dialogs open in windows
  of their own (see above). A graph canvas in its own window lists the columns to drag onto its
  shelves. The window layout (table shown, each table's view, windows with
  position and size) is saved in the project; reopening puts windows back,
  moved onto the screen if saved on a monitor that is not there.
- **Dashboards:** a project can hold dashboards: reports and notes from its
  tables arranged on a 12-column grid, listed in the sidebar under the
  project's tables and as tabs after them (right-click: show, open in a new
  window, export as HTML, remove; removing asks first and Edit ▸ Undo
  restores it; closing a table that leaves a dashboard empty asks). File ▸ New dashboard, the project's
  right-click menu, or a report's ⋯ Options ▸ Add to dashboard (to an
  existing dashboard of its project or a new one) make them. A report tile is
  its own copy of a report bound to one table (its display options change
  the tile only); + Add tile adds a copy of any of the project's reports, an
  empty graph canvas, a heading or a note (double-click to edit; text longer
  than its tile scrolls inside it). Tiles move
  by dragging their strip and resize by dragging their corner, on whole grid
  cells (an outline shows where; overlapping places are refused), and are
  removed with their ×; every change (tiles, filters, pickers, text,
  display options, name) is undoable from the toolbar, ⌘/Ctrl+Z or the Edit menu. Filters in a
  strip above the tiles are keyed by column name (levels to keep, or a range
  with sliders) and apply to every tile whose table has that column; a tile
  whose table lacks it says "not filtered by …". Filters never change the
  tables' own row states: tiles run on filtered copies, and their reports
  count the rows left out as "filtered out". Shared column pickers in a
  strip below the filters name a column and the columns to show instead
  (◀, list, ▶, choices…, ×; + Add picker offers the project's columns of
  the same type): every tile that reads the column shows the chosen one in
  its place, tiles whose table lacks it or that already read it are left as
  they are and say "not switched", and the tiles keep their own reports, so
  choosing the picker's own column shows them as before; the HTML export
  lists the switched columns. Selecting points in a tile
  selects those rows in its own table only. A dashboard opens in a window of
  its own (Open in window) and comes back (Back to main window, ⌘/Ctrl+W).
  Export as HTML… writes one self-contained page with the tiles on the same
  grid (CSS grid), each report's open sections in its tile and plots as SVG.
  Dashboards, the one shown and their windows are saved in the project.
  Publish as web app… writes a folder (index.html, the project and the web
  viewer) that any web server can serve: the browser shows the project's
  dashboards read-only, recomputed there, with filters, column pickers,
  selections and display options still working (nothing is saved); tiles
  cannot be added, moved, resized or edited. The viewer is the app built
  for WebAssembly; the Mac and Windows downloads and the Mac App Store
  build carry it (the release scripts build it with
  `scripts/build-web-viewer.sh --copy-to`), and a copy built from source
  offers to build it when it is missing (`--serve` publishes the sample and
  serves it locally); `app-gui --viewer project.acraft` shows the
  same viewer on the desktop.
  Sample: Greenhouse trial (File ▸ Open sample data ▸ Projects).
- **Crash safety:** a panic inside one analysis becomes that report's error
  ("stopped with an internal error"; it computes again when its data or
  settings change) instead of closing the program. When the program does
  stop, a crash report (message, place and backtrace) is written to
  `~/Library/Logs/AnovaCraft` (`%LOCALAPPDATA%\AnovaCraft\Logs` on Windows,
  `~/.local/state/anovacraft/logs` on Linux; the newest 20 are kept), and
  Help ▸ Show crash reports opens that folder. About two seconds after a
  project stops changing (at once on switching apps, leaving the screen on
  iPad or closing; at least every 30 s while changes continue), projects with
  changes since they were opened or saved get a recovery copy, written on a
  background thread, with the window layout kept beside it (no row
  selections). The Script window's unsaved text is kept the same way. Saving
  removes a copy, and a normal exit removes all of them. Each running program
  locks its recovery folder, so a run that ended abnormally (a crash, a forced
  quit, a power cut) is recognised even when the app is started again
  straight away, and the next launch offers
  **Restore unsaved work**: Restore opens the copies as projects with unsaved
  changes (saving writes to the file each came from) and the script text in
  the Script window. The copies are deleted once the restored work has new
  ones, except those with parts that could not be read, which are named, and
  further script texts, which are offered at the next launch. Discard deletes them,
  Decide later asks again next time, and Show crash report opens the report.
- **Getting-started tips** above the workspace on first use (Got it hides
  them; Settings brings them back).
- **Ask the manual** (Help ▸ Ask the manual…, F1, or the start page's
  button): an offline search of both manuals for a question in everyday
  words, with no AI model. Pages are split into heading-sized sections,
  ranked by Okapi BM25 over Porter stems with heading, page-title and
  two-word phrase weights; an everyday-word table widens the question
  (average → mean, bell curve → normal distribution, line of best fit →
  linear regression), the word being typed completes, and spelling slips
  within one or two edits are corrected (both shown under the box). The five
  best sections are listed with their best-matching sentence marked; the
  chosen one is shown in full with links between pages followed in place
  (Back returns), a button for each menu item it names that runs that item
  (greyed out while it cannot be used), and a button opening the book's PDF.
- **Help:** Help ▸ Quick guide (every menu item in plain language) and
  Reference manual (every option and method in detail): both manuals are
  built into the app as PDFs (with linked contents and bookmarks), written to
  the app's data folder and opened in the system's PDF viewer, so they work
  offline and match the installed version; About links to them and to their
  pages online. Help ▸ Validation study opens, the same way, the paper
  reporting how the accuracy of the results was validated (NIST certified
  values, independent references, Wilkinson's quiz, a distribution sweep to
  10⁻³⁰⁰, a random-number battery, report values as shown and at full
  precision) and the accuracy reached on Linux, macOS and Windows, for the
  installed version; its appendices list every routine with its reference
  and test, every black-box case with its reference value, the reference
  software, and the protocol for repeating the study. Keyboard
  shortcuts (a window listing every shortcut), Show crash reports and About. Shortcuts include
  ⌘/Ctrl+N new table, ⌘/Ctrl+Shift+S Save as, ⌘/Ctrl+F Find, and ⌘/Ctrl+1/2/3
  for the Data, Results and side-by-side views.
- **Downloads:** each release on GitHub carries a universal macOS app
  (`AnovaCraft-<version>-macos-universal.zip`, Apple silicon and Intel) and a
  64-bit Windows folder (`AnovaCraft-<version>-windows-x64.zip`), built by
  `scripts/build-macos-app.sh universal` and `scripts/build-windows-exe.sh`.
  Neither is code-signed yet (README.md says how to open them the first
  time). `build-macos-app.sh` can sign the app with a Developer ID
  certificate and notarize and staple it when `ANOVACRAFT_SIGN_IDENTITY` and
  `ANOVACRAFT_NOTARY_PROFILE` are set (ad-hoc signature otherwise).
  `scripts/archive-macos-app.sh` builds the sandboxed Mac App Store version
  (`macos/AnovaCraft.xcodeproj`, bundle ID `com.anovacraft.ipad` shared with
  the iPad app) and exports a signed installer package or uploads it for
  TestFlight.
- **Licences:** AnovaCraft is licensed under Apache-2.0 or MIT, at the
  user's option (`COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT`). About names
  the licence, notes that AnovaCraft is independent of any commercial
  statistics package, and its **Open-source licences** button shows
  `THIRD-PARTY-NOTICES.txt`: the copyright notices and licence texts of the
  bundled fonts (Inter, JetBrains Mono, Liberation, DejaVu, egui's own),
  Lucide icons, the VADER lexicon and every Rust crate in the shipped programs.
  The notices are built into the app and `anovacraft-run` (`--licences`
  prints them), copied into the macOS bundle and the Windows folder, and
  written beside the web viewer into every folder that Publish as web app…
  writes.
  `scripts/build-notices.py` regenerates them; a test fails when Cargo.lock
  changes without them.
- **Knowledge pack for chat assistants** (`knowledge-pack/` in each public release):
  Markdown files with an `llms.txt` index that a user can attach to any web
  chat assistant so it can answer questions about using, designing,
  coding and developing AnovaCraft: the whole pack as one self-contained
  file, a short essentials file for assistants with small limits, or the
  separate parts (optionally zipped). Generated by `scripts/build-knowledge-pack.py`.
- **Variables sidebar:** click a variable to select its column in the grid and
  scroll to it; right-click for the column's menu (rename, sort, type, level,
  formula, insert, delete); a filter box narrows long lists by name.
- **Import:** CSV and other delimited text (delimiter detected, `.csv`
  included), TSV, JSON arrays of row objects, spreadsheet workbooks (`.xlsx`,
  `.xlsm`, `.xlsb`, `.xls`, `.ods`; one project per workbook, one table per
  chosen sheet). UTF-8, UTF-16 and Windows-1252 text. Blank and repeated
  column names are renamed (`Column 3`, `value (2)`) with a note, in every
  format. Missing-value markers such as
  `NA`, `N/A`, `NaN` and `null` (pandas' default list) are missing in number
  and date columns, with an import note; text columns keep them as text.
  A newly opened or imported table opens on the Data tab with no reports;
  nothing runs until the user chooses an analysis (projects and samples
  open with their saved reports).
- **Statistics files** (File ▸ Open, or the start page's Import ▸ Parquet,
  Stata, SAS chip), read-only, each opening as a new table without the Open
  Data dialog: Apache Parquet (`.parquet`, `.parq`; Snappy, Zstandard, gzip
  or uncompressed pages; integers, floats, decimals, booleans as 0/1, dates,
  timestamps including legacy INT96, times of day, strings; struct fields as
  `group.field`; list and map columns left out with a note), Stata (`.dta`
  formats 113–119, Stata 8 onwards, either byte order; long `strL` strings;
  `%td`/`%tc`/`%tw`/`%tm`/`%tq`/`%th`/`%ty` dates; missing and extended
  missing values `.a`–`.z` as missing; value labels kept as the column's
  value labels, so analyses name levels by label while cells keep the codes)
  and SAS transport (`.xpt` XPORT version 5 and 8, IBM floating point, SAS
  date, time and date-time formats; a library with several data sets opens
  as one project with a table per data set). Notes say what was converted
  (variable labels are not kept). Scripts: `open_table(path)`,
  `open_table("lib.xpt", "DATASET")` or `#{ member: … }`, and
  `open_workbook(path)` for every data set. Checked against pandas and
  pyreadstat reading the same files. Example files:
  `examples/data/clinic_study.dta`, `.parquet` and `.xpt`.
- **Open Data dialog** (every text file, workbook, web-page table or web
  text, and File ▸ New table from clipboard): a preview of the raw cells with
  row and column numbers that shades the column names and the values; the
  row of names (or none), rows of names (joined, merged headings carried
  across), first and last rows of values and first and last columns, typed
  or set by clicking the preview (top-left cell, names row, first or last
  row, first or last column); starts from a detected block (title lines,
  side headings and footnotes left out). Text: separator (detected, or
  comma, tab, semicolon, vertical bar, space), decimal point or comma
  (detected), extra missing markers. Workbooks: sheets to open, one setting
  for all or per sheet, stack the chosen sheets into one table with a
  sheet-name column. Settings can skip it for files whose table starts in
  the top-left cell; web tables keep the choices for Refresh from source;
  scripts take them as `open_table(path, #{…})` and recordings write them.
  Data ▸ Rows ▸ Use row as column names (undoable) fixes a table already
  open. Example file: `examples/data/shift_weights_report.xlsx`.
- **Images as tables:** PNG (8- or 16-bit, palette), JPEG, TIFF (8- or 16-bit,
  32-bit float) and BMP files open as long tables, one row per pixel from the
  top row down: `x`, `y` (pixel-centre positions times an optional pixel size,
  y downwards) and `intensity`, or for colour images `red`, `green`, `blue` and
  `luminance` (Rec. 709 weights), in the file's own units. The Open image
  dialog shows a preview; an image larger than 1024 pixels on a side offers
  Reduce (average k × k blocks, k = ⌈side / 1024⌉, coordinates still in
  original pixel units), Crop (a region at full resolution placed by dragging
  in the preview, original coordinates) or Keep full size (up to 4096 × 4096),
  with the table's size and memory. What was done is noted in the status line
  and the project's notes. Plain grey images within 1024 pixels open directly
  when Settings says so; scripts read images with `open_table(path)`.
- **Databases and the web** (File ▸ Import from database… / Import from the
  web…): SQLite files, PostgreSQL and MySQL/MariaDB servers (TLS optional,
  preferred or required) and ODBC data sources (an optional build feature,
  `--features odbc`); list a database's tables, run an SQL query into a new
  table. Web import fetches JSON, delimited text or a table on a web page
  from an address with optional request headers; nested JSON objects become
  dotted column names, and a path picks the rows inside a larger document; a
  page's table is chosen by number, id or the address's `#section` (else the
  largest), with spanned heading and body cells filled in. Requests identify
  themselves as a desktop browser does (a User-Agent header given replaces
  it), and on macOS and Windows a dropped secure connection is retried
  through the system's own TLS; network failures are explained in words. Data ▸ Refresh from
  source reads the query or address again and replaces the rows (one undoable
  edit). Projects remember the source but never a password, secret header or
  key in the address's query (`api_key=`, `token=`…), which are asked for
  again when refreshing after reopening.
- **Dates and times:** a column type with four displays (date, date and time,
  time of day, duration), shown at a chosen UTC offset with up to six
  fractional-second digits. Import recognises ISO 8601 / RFC 3339 text, slash
  and month-name dates, and spreadsheet date cells (1900 and 1904 serial
  systems; `.ods` times of day arrive as durations). Slash dates whose order
  cannot be told apart are read month first, and the import says so; Swap day
  and month in the column's type menu fixes a day-first column. Text and JSON
  export write ISO 8601; `.xlsx` export writes date cells with number formats.
  Date columns convert to and from text and numbers (seconds since 1970) and
  analyse as continuous values. A time of day typed or converted into a
  Date column is dropped, and recoding into a new column keeps the time of
  day of unchanged values.
- **Export:** CSV, TSV, JSON, `.xlsx`; optionally with value labels in place of the stored values.
  Export data as ▸ Image… writes a value column placed by x and y columns as
  a grey 8-bit PNG or 16-bit TIFF between chosen black and white values
  (excluded rows and empty cells black).
- **Reports as documents:** a report's Export… button (or ⋯ Options ▸ Export
  report…), Export all… at the top of the Results pane (works with every
  report collapsed) and File ▸ Export reports… (⌘/Ctrl+Shift+E; also in a
  table's right-click menu) open one dialog, in the window it was asked from: every
  report of the table (the default) or only this report, whether to leave
  out collapsed sections and reports (all sections are exported by
  default), the format, and for PDF and Word the paper size (Letter or A4;
  the format and paper are remembered). Each export starts with a heading
  naming the table, its row counts and the date:
  - **PDF:** paged, plots as vector graphics (untitled under their section
    heading; the Effect Pareto as horizontal bars like the app's, with labelled
    p = .05 and p = .01 guides inside the frame; confidence bands dashed and
    residual zero lines grey, as on screen), bundled fonts embedded (subset),
    bookmarks for every report and section, page numbers; numeric columns
    right-aligned in the monospace font; long tables repeat their header row
    on each page; wide tables are set smaller, then wrap their text columns,
    then split into column groups that each repeat the first column.
  - **Word (`.docx`):** heading styles (navigation pane, table of contents),
    tables with repeating header rows, plots as pictures (PNG with the SVG
    alongside for Word 2016 and later), page numbers.
  - **PowerPoint (`.pptx`):** 16:9 slides: a title slide, a slide per report
    when there are several, then a slide per plot, table or note titled with
    its section; long tables continue over slides and wide ones split into
    column groups.
  - **HTML:** one self-contained page (tables as HTML tables, plots as inline
    SVG, light and dark appearance, the bundled fonts embedded unless the page
    would pass 1.5 MB; nothing is loaded from the web).
  - **Markdown:** GitHub-flavoured tables, plots as PNG files in a
    `<name>_files` folder beside the file.
  - **Excel (`.xlsx`):** a sheet per report; cells showing plain numbers are
    stored as numbers with the decimals shown; plots as pictures.
- **Missing-value imputation** (Data ▸ Impute missing values…): column mean or
  median, multivariate normal by the EM algorithm, or iterative low-rank SVD
  (rank chosen on held-out values or fixed; regularized by default so the
  refitting settles — regularized iterative PCA — or with a soft-impute
  shrinkage). A fit that stops before converging gets a warning at the top
  of the report.
  The report shows missing counts per column, the missing-data patterns as a
  table and a map, EM's mean and covariance or the SVD's singular values,
  convergence, the held-out error by rank, the imputed values and a scatter
  plot marking them; save completed columns and a count of imputed values per
  row. Excluded rows are not used and stay missing. Sample: Air quality
  (simulated).
- **Multiple imputation** (Data ▸ Impute missing values…, the two *Multiple
  imputation* methods): chained equations (predictive mean matching with 5
  donors, Bayesian linear regression, logistic and multinomial models, for
  continuous and categorical columns, with an editable model per column,
  predictor matrix and visit order) or the multivariate normal model by data
  augmentation started from the EM fit; 20 imputations by default, seeded.
  The report adds each column's model, means pooled across the imputations,
  convergence (trace) plots, strip plots of observed and imputed values,
  observed-vs-imputed densities and category shares. **Make stacked table**
  (also a tick in the dialog, on by default) adds a table to the project with
  the original rows (Imputation 0) and every completed copy, linked to its
  source (Update remakes it from the same seed; at most 200 million cells).
- **Pooled analyses across imputations:** linear models, GLMs and logistic
  regression, mixed models, one-sample, two-group and paired comparisons and
  correlations on a stacked imputation table pool across the imputations
  (⋯ ▸ Pool across imputations, on for new reports): Rubin's rules with
  Barnard–Rubin degrees of freedom, within/between variance, relative
  increase in variance, λ and fraction of missing information, D₁ and (linear
  models) D₃ effect tests, pooled R², and estimates by imputation, followed by
  the complete-case analysis. Matches R mice. Scripts:
  `t.multiple_imputation(...)` and `pool_imputations`. Sample project:
  Clinical trial with dropout (simulated).
- **Projects (`.acraft`):** one or more tables, each with its data,
  measurement levels, row states, and every report's request and display
  options, plus the window layout; reopening re-runs each report exactly. A
  one-table project without a saved layout is written in the one-table form
  (version 1, or 2 with date columns); several tables or a layout make
  version 3; older files load. A table made by a table operation also stores
  the operation, its source tables and a fingerprint of their data.
  A report that cannot be restored (a hand-edited file naming a missing
  column) is left out with a note, and formula columns that cannot be
  computed keep their saved values, so the rest of the project opens.
  Saving names any report or dashboard tile it had to leave out (one naming
  a column its table does not have), on desktop, iPad and iPhone; folders
  and report windows keep pointing at the right reports.
  Projects can carry Rhai scripts (Script window ▸ Keep in project), listed
  under Scripts in the table's right-click menu and the File menu; scripts
  set to run when the project opens are run only after asking (Run, Don't
  run, or Show in Script window).
- **Sample data** (File ▸ Open sample data, one submenu per topic: describe
  and compare, models, multivariate, designed experiments, quality,
  measurement systems, reliability, time series, graphs): 60+ datasets, each labelled with
  what it demonstrates — NIST Longley, Norris, Michelson, silicon resistivity
  and beam deflection; Hald cement; leukemia remission; sleep-drug trial; plus
  simulated sets for ANCOVA, factorials, skewed data, surveys, SPC, gauge R&R,
  clustering, GLMs, life testing, response surfaces, mixtures, attribute
  charts, decision trees, assay curve templates, non-detects (Well water
  arsenic), pharmacokinetic profiles (PK profiles), mixed-type traits for
  distances (Shrub traits) and fatigue tests with run-outs (Steel fatigue). A Projects submenu opens sample projects of
  several tables (Greenhouse trial: two tables and a dashboard).
- **Editing (Edit):** spreadsheet-style grid (cell cursor; double-click, Enter
  or typing to edit; a value wider than its cell or with several lines opens
  in a larger box over the cell, Shift+Enter for a new line in text columns;
  typing in the main grid edits the table it shows; Enter/Tab to commit; arrows, ⌘/Ctrl+arrows to the edge,
  Home/End, Page Up/Down), type-checked entry, add/delete rows and columns
  (including date columns; toolbar + Column inserts numbers, text or dates
  left or right of the selected columns or the cell cursor, or at the end, and
  a formula column in the same three places), rename, sort ascending/descending from the column heading, data
  type and measurement level (continuous, nominal, ordinal) changes (an
  ordinal column stays ordinal when converted between text and numbers;
  `NA` and other missing-value markers become missing), date
  display and offset changes, undo/redo of the last 500 edits (fewer when they hold more than 512 MB, such as many whole-column changes of a large table). Long computed
  numbers show to eight significant digits (full value on hover); whole numbers
  always show in full. Selection:
  drag across cells, Shift-click or Shift+arrows for a block, ⌘A / Ctrl+A for
  all cells; Edit ▸ Find… (⌘F / Ctrl+F) opens a Find bar that steps through
  matching cells (Next or Enter; Match case) and selects every row with a
  match (in the selected columns, or all); Replace and Replace all (one
  undoable step; cells whose new text is not a valid value are left alone).
  Value labels… (Data menu or a column heading's right-click menu): names for
  a column's stored values (1 = Female, 2 = Male). The grid shows the labels
  (hover a cell for its stored value; **Stored values** on the grid toolbar
  shows the codes), typing a label stores its value, and analyses, plots and
  keys name levels by label while the data keep the codes. Export data as ▸
  **Write value labels** writes labels instead of codes. Undoable; saved in
  projects; set from scripts (`t.set_value_labels`). **Show on hover in
  plots** (column heading menu) adds a column's value to every point tooltip
  in report plots and on the graph canvas, which now has point tooltips.
  **Column charts** (grid toolbar; on by default, the toggle turns them off)
  draws a small chart under each heading: a
  histogram of a continuous column, level counts of a categorical one (at
  most eight bars, the rest pooled) or the values in row order for a date
  column, over the rows analyses use; the bar under the pointer lights up
  (full colour on a tinted slot) and clicking it selects its rows. The grid
  toolbar's round help button (**Editing tips**) shows the editing keys when
  pointed at, and keeps them open when clicked. Column
  headings can be dragged onto dialog and canvas drop targets.
  Recode values… (column heading menu, sidebar, or Data menu): a list of each
  distinct value with its row count and a new value, merging values given the
  same new value, with trim-spaces and case helpers, into a new column or in
  place (undoable). Every add or insert of rows or columns (Edit ▸ Add rows and
  Add column, toolbar + Row (above or below the selected rows or the cell cursor, or at the end; opening it or + Column ends a cell edit) and + Column (left or right of the selected columns or the cell cursor, or at the end), row and column heading menus) has a
  How many field, remembered for the session and set to the size of the
  selection it applies to (four selected rows insert four, beside the
  selection); column inserts also take a type and a name (Rep gives Rep 1,
  Rep 2, …). Enter on the last row adds a row; ⌘⇧I / Ctrl+Shift+I inserts rows
  above the cell block, or columns left of the selected headings. The rows or
  columns added together undo as one step, and the status bar says what was
  added. Delete selected columns (toolbar, Edit menu, heading menu) removes
  every selected column in one undoable step. Selecting rows ends a column
  selection and selecting columns or clicking a cell ends a row selection. A rejected entry is
  outlined with the reason under the cell. Data ▸ New random column… (also Edit ▸ Add column ▸
  Random values…) adds a column of seeded random draws (one per row) from any of the 22
  distributions of the distribution calculator (undoable; the same seed gives
  the same values). Data ▸ New rank column… adds a formula column of ranks
  (optionally within groups) with a tie rule: average, minimum, maximum,
  dense or first (row order). The status bar shows the cursor
  cell's column and value and the row counts. Click a column heading to select the column (Shift-click a run,
  ⌘/Ctrl-click to add, or drag across headings). Clear cells (Delete), Cut
  (⌘X / Ctrl+X) and Fill down (⌘D / Ctrl+D) act on the selection as one
  undoable step, leaving formula cells alone. Headings show the measurement
  level badge; numbers and dates are right-aligned and a missing value shows
  as a faint dot. Edits re-run dependent reports; a column in use by a report
  cannot be deleted: asking to delete one shows a "Column not deleted" box
  naming the reports that use it, with Show the reports.
- **Formula columns (Edit, column menu):** a column computed per row from a
  Rhai expression over the other columns, recomputed after every edit, paste,
  sort, row change, undo and redo, in dependency order (cycles refused);
  formulas that read only their own row recompute just the rows edited or
  added, so cell edits stay quick on large tables.
  Library: conditions, missing values, mathematics, normal/t/χ²/F/binomial/
  Poisson distributions, text and regular expressions, dates (parts,
  differences, adding intervals, formatting), other rows (`row()`, `lag`,
  `lead`), column summaries optionally by group (mean, SD, min, max, sum,
  count, quantile), cumulative sums, ranks (with a tie rule: `rank_ties`), p-values adjusted for multiple
  testing (`p_adjust`, optionally by group), curve transforms (`percent_of_range`,
  `fraction_of_total`, `subtract_baseline`), signal processing optionally by
  group (`lowpass_filter`, `highpass_filter`, `bandpass_filter`,
  `bandstop_filter`, `envelope`, `instant_phase`, `wavelet_denoise`) and
  seeded random numbers. The
  formula editor has column and function browsers that insert at the cursor,
  a live preview of the first rows, the formula typeset as mathematics
  under the text (**Reads as**: fraction bars, powers, square roots, |x|,
  Σ for column sums, row subscripts for `lag`/`lead`, with the parentheses
  that show how it is computed), errors marked at their place, and a
  choice of stored type (including dates). Formula cells cannot be typed into;
  a column a formula uses cannot be deleted; renames rewrite formulas;
  Convert formula to values keeps the values. Saved in projects, set from
  scripts and recorded. Reference: `docs/formulas.md`.
- **Clipboard (Edit, File):** Copy (⌘C / Ctrl+C) puts the selected columns
  (with their names), the block of cells, two or more selected rows (with a
  line of column names), or the cursor cell on the clipboard as tab-separated
  text; Cut copies the selected columns or block and then clears it; Edit ▸
  Copy selected rows with column names copies any selection. Paste (⌘V / Ctrl+V) reads tab- or comma-separated text into the
  grid from the cursor, adding rows and columns as needed (new columns typed
  from their values); text without tabs is split at commas only when not
  every comma is followed by a space, the table has several columns and the
  pieces fit (the summary says so); every value is checked against its column's type and a
  bad one stops the whole paste; a first line repeating the column names is
  skipped; one Undo removes the paste. File ▸ New table from clipboard makes
  a table from the text through the Open Data dialog, taking a first line of
  names as column names.
- **Table operations (Data):** *Rows* — sort by several columns (ascending
  or descending, missing values last, text in natural order), remove duplicate
  rows (all or chosen columns; first occurrence kept), subset (all, selected,
  included or matching rows; chosen columns) with an optional random sample
  (count or fraction, stratified by columns with proportional allocation,
  seeded). *Reshape* — stack columns (wide → long), unstack by a label column
  (long → wide, rows matched by ID columns), transpose, distance matrix (the
  distance between every pair of included rows as a new table, one column
  per row named by a label column: Euclidean or Manhattan, optionally
  standardized, Gower for mixed types with missing values, Jaccard,
  Bray–Curtis, Hamming or simple matching; *verified* against SciPy `pdist`
  and R `cluster::daisy`). *Merge* — combine rows
  of open tables (columns matched by name, optional source column) and join on
  key columns (inner, left, right, full outer; many-to-one and one-to-one
  checks; a missing key never matches; a join with no matching rows stops; a clashing right column gets its
  table's name in parentheses). Previews show at most 50 columns; transpose
  and distance matrix previews wait for the settings to stop changing.
  *Summarize by group* — N, missing, mean, SD, min, max, median, quantiles
  and sum per column, one row per group (columns to summarize listed on the
  left, grouping columns on the right, the order every two-list dialog
  follows; also listed in the Describe menu). Every dialog previews its result.
  Sort and remove duplicates change the current table as one undoable edit
  (row states move with their rows) or, optionally, make a new table; the
  other operations open a new table that keeps its source rows' states where
  rows map one-to-one and records how it was made (shown on its tab's tooltip
  and saved in the project). New tables get short names ("Summary by
  Fertilizer", "Fertilizer A only") and, with **Keep in this project** (ticked
  by default; also in Augment design), join the source's project, listed
  under the source. When the source is edited later, the made table is marked
  ⚠ in the sidebar and tab, the status bar counts tables that can be updated,
  and a "Source changed" banner above its grid offers **Update**, which re-runs
  the operation as one undoable edit; nothing updates by itself.
- **Row states (Data ▸ Row states):** select all / clear / invert; exclude and include rows
  (excluded rows leave every analysis); hide rows in plots; select excluded rows.
  In the grid, click a row number to select the row, Shift-click for the run
  of rows between two clicks, ⌘/Ctrl-click to add or remove one, or drag down
  the row numbers (the grid scrolls when the drag passes its edge); a click
  in a data cell only moves the cell cursor.
  Sidebar summary of total, selected, excluded and hidden rows.
- **Row colours and markers (Data ▸ Row states ▸ Colour and marker by
  column…, or a column heading's right-click menu):** every row takes a
  colour and, for a categorical column, a marker shape from its value (seven
  colours × eight shapes, so 56 levels stay distinct; colour is never the only
  cue), or a colour ramp from a continuous column's smallest to largest
  value. The dialog previews each level's swatch and row count. Every report
  scatter plot and canvas point layer without a grouping of its own draws the
  rows in their colours and markers and keys them by level ("Arm = Placebo")
  or by the ramp's ends. **Clear row colours and markers** removes them.
  Saved in projects, recorded, and set from scripts.
- **Row subsets (Data ▸ Row subsets, or the Subset line under the sidebar's
  row counts):** save the selected rows under a name (up to 64 per table),
  switch between saved subsets or back to All rows, select a subset's rows,
  replace it with the selection, rename or delete it. While a subset is
  active, rows outside it are left out of every report, plot, dashboard and
  script exactly as excluded rows are (reports re-run at once); the grid marks
  them ⊘ and the sidebar names the active subset. Your own exclusions and
  hidden rows are kept apart and come back unchanged. Subsets and the active
  one are saved in the project (`"subsets"` and `"active_subset"` in its row
  states), recorded, and scriptable (`t.save_subset`, `t.use_subset`,
  `t.use_all_rows`, `t.remove_subset`, `t.subset_names`, `t.subset_rows`,
  `t.active_subset`).
- **Text pane** (Text pane toggle in the grid's toolbar): the cursor cell's
  whole value in a multi-line editor above the grid, for long text such as
  comments; Save (⌘/Ctrl+Enter), Revert, or moving to another cell stores the
  edit as one undoable cell edit, checked against the column's type. Saving,
  exporting or closing, and inserting, deleting or sorting rows or columns,
  store it first, as they do a cell being typed in.
- **Settings:** colour scheme (follow the system, light or dark); text size
  (standard, large, extra large); tooltip delay (½, 1 or 2 seconds, default 1); report tables: mark significant p-values,
  separate thousands, line up decimal points; getting-started tips; open
  files directly when the table starts in the top-left cell (off by default);
  show frame time (off by default: the status bar shows how long the last
  frame took and the slowest report in it).
- **Responsiveness on large tables:** a report's sections are built once per
  computation and display options rather than on every frame, plots without
  axis breaks draw their points without copying them, reports scrolled well
  out of view keep their place without being drawn, and the row counts in the
  status bar and sidebar take one pass over the rows.
- **Background computation:** reports are computed on background threads,
  so edits, exclusions and filters never wait for an analysis; a slow report
  shows **Updating…** (with a step count for forests, boosting, Bayesian
  sampling, bootstrap and model search) over its dimmed previous result, and
  **Cancel** (which also stops predictive model fits and their tuning) keeps
  that result with **Compute again**; an analysis that fails
  unexpectedly keeps the previous result and shows the error.
- **Grid headings:** a measurement-level icon (Lucide ruler, tag or numbered
  list) and the whole column name, with level and data type on hover; columns
  open wide enough for their name and first values (up to a limit).
- **Untitled table:** a new table left blank closes by itself when a file,
  sample, design or other table opens.

### Scripting

- **Rhai scripts** (`.rhai`, run headless with `anovacraft-run script.rhai
  [arguments]`; reference in `docs/scripting.md`, examples in
  `examples/scripts`): open CSV, TSV, delimited text, JSON, workbooks (a sheet
  by name, or every sheet) and project files,
  built-in samples or new tables; add, replace, rename and remove columns,
  set cells and measurement levels, insert, remove and reorder rows, sort;
  select, exclude, hide and colour rows with a test function or by number; every Data-menu table operation (subset
  and random samples, remove duplicates, stack, unstack, transpose, combine,
  join, summarize by group); run any analysis with the settings a project file
  stores (`t.analyze("linear_model", #{ response: "y", predictors: ["x"] })`),
  giving the same sections as its dialog, and change or close a table's
  reports (listed newest first, as in the app); read report sections as data
  (tables as row maps, plots as points), single values by row label, and the
  request; `full_precision(true)` makes the analyses a script runs write every
  computed digit instead of rounded figures (for comparing with reference
  values); save reports as PDF, Word, PowerPoint, Excel, HTML or Markdown
  (`r.save("x.pdf")`, every report of a table with `t.save_reports("x.docx")`,
  paper size with `#{ paper: "a4" }`), sections as CSV/TSV, any report
  plot or graph canvas as PNG/SVG/PDF/EPS, the columns a report offers (predicted
  values, residuals, component scores, clusters, Box–Cox) back into its table,
  and tables as CSV, TSV, JSON, `.xlsx` or projects that reopen with every
  report. Read database queries and tables (`read_database`,
  `database_tables`) and web data (`read_url`); credentials are passed in the
  call and never saved. Signal processing functions on arrays: `fft`, `ifft`,
  `spectrum`, `welch_spectrum`, `spectrogram`, `filter_signal`,
  `design_filter`, `convolve`, `circular_convolve`, `cross_correlation`,
  `autocorrelation`, `deconvolve`, `hilbert`, `wavelet_decompose`,
  `wavelet_reconstruct`, `wavelet_denoise`, `cwt`.
  `examples/scripts/benchmark.rhai` times each kind of work
  (reference times in `docs/scripting.md`).
- **Script window** (Scripts ▸ Script window, Scripts ▸ Open script…, or open or
  drop a `.rhai` file): editor with Rhai highlighting and line numbers; New,
  Open, Save, Save As; Run (Ctrl/⌘+Enter), Run selection (Ctrl/⌘+Shift+Enter,
  keeping line numbers) and Stop; an output log of `print`/`debug` output and
  what each run changed, with errors marked on their line (margin glyph and
  tint) and clickable to jump there. Scripts reach the open tables
  (`current_table()`, `open_tables()`, `table(name)`); their data edits merge
  as one undoable step with reports following their columns, and row states
  and new, changed or closed reports are applied, and `t.show()` opens other tables
  as new tabs behind the current one. Runs in the background on copies, so the app stays usable; a
  table edited meanwhile keeps its edits and gets the script's version as a
  new tab. Unsaved scripts are asked about before quitting. Keep in project
  stores the script in the current table's project, to run on request or when
  the project opens (after asking). Examples:
  `examples/scripts/flag_outliers.rhai`, `examples/scripts/model_outputs.rhai`.
  Editing aids: matching brackets tinted at the cursor; ⊟/⊞ in the margin
  fold and unfold each `{ … }` block (shown as ⋯; Fold ▸ Fold all blocks,
  Unfold all; an error unfolds); completion of script functions (with their
  signatures) and of the active table's column names inside quotes, as you
  type or with Ctrl+Space (arrows, Tab or Enter, Esc); Find… (⌘/Ctrl+F) with
  Replace, Replace all, Match case and Whole names, which also works on a
  recorded action list, since recordings open in this window.
- **Script notebooks** (Scripts ▸ New notebook; reopen from Scripts ▸
  Notebooks): a document of text cells and Rhai code cells kept in the
  current table's project. Run a cell (▶ Run, ⌘/Ctrl+Enter; Shift+Enter runs
  and moves on) or Run all; cells share variables and functions, which last
  until Restart. Each cell shows its run number and outputs under it: printed
  lines, errors (click to go to the line), its last value (a table as its
  first 50 rows, an array of maps as a table, a map as name/value pairs, a
  report as its tables), and the reports it opened (click to show them).
  Changes to tables merge like a Script window run. Cells can be added,
  deleted and moved; Notebook ▸ Clear outputs, Copy as one script (text cells
  as comments), Rename…, Delete notebook. Notebooks and their outputs are
  saved in the project file (`"notebooks"`).
- **Recording** (Scripts ▸ Record actions, then Scripts ▸ Stop recording; the status
  bar shows ⏺ Recording meanwhile): what you do is written as a script that
  repeats it exactly: opening files, samples and projects, data edits
  (including undo and redo), row selection, exclusion, hiding and colours,
  new analyses, report option changes and closed reports, table operations,
  and saving. The script opens in the Script window to run or save. The app
  and scripts carry out these steps through one shared action model, so a
  replay reaches the same data, row states and reports. **Copy as script**
  (a report's ⋯ Options menu) copies the call that recreates that report.
- Errors name the line and column; limits on operations and call depth
  (optional string, array and map size limits for embedding programs); a
  cancel flag; no file access except through these
  functions (no `import` or `eval`).
- Verified: every sample report run from a script matches the same request run
  directly, section for section; exclusions and dialog defaults likewise; a
  recorded session (edits, undo and redo, row states, reports, table
  operations, typed-in data) replays to identical tables.
- **Statistical functions** on arrays of numbers (the same methods as the
  menus below): normal (exact factors) and distribution-free
  tolerance intervals; Grubbs', Dixon's (r10, r11, r21, r22 with exact
  p-values) and generalized ESD outlier tests; Dunnett's comparisons with a
  control; Hsu's comparisons with the best; Mood's median test; runs tests above and below a value and up and
  down (exact); best-subsets regression by branch and bound with R²,
  adjusted R², Mallows' Cp, AICc and BIC; `p_adjust`, `q_values` and
  `combine_p_values` (multiple-testing adjustments, Storey q-values, Fisher
  and Stouffer combined tests). *Verified:* NIST e-Handbook
  examples, Dunnett's and Dean–Dixon tables, SciPy, exhaustive enumeration
  and Draper & Smith's Hald subsets.
- **Distribution functions:** `dist_density`, `dist_cdf`, `dist_quantile`
  (of a number or an array) and seeded `random_values` for every distribution
  of the calculator, named by key (`"weibull"`, `"noncentral-t"`, …).
- **Script library** (sidebar ▸ Scripts): the `.rhai` files of a scripts
  folder (chosen once, remembered in the settings) and the scripts kept in
  the active project. Click to open in the Script window; right-click to run
  a script, keep a folder script in the project, or remove a project script.
- **Batch runs** (Scripts ▸ Run script over a folder…, or `anovacraft-run
  --batch FOLDER [--pattern "*.csv"] [--results results.csv] script.rhai`):
  one script runs once per data file in a folder (every file the app opens,
  or those matching a `*`/`?` pattern), with `batch_file`, `batch_name` and
  `batch_index` set; the value of each run's last line (a map gives one
  column per key) becomes its row of a results table (`File`, `Status`,
  `Error`, then the returned values), which opens as a new table in the app
  or is written as CSV, TSV, JSON or `.xlsx` from the command line. A failed
  run is recorded and the batch carries on; Stop ends it between files.

### AI agents and Shortcuts

- **AI agents (Model Context Protocol)**: 26 tools let AI assistants such as
  Claude Desktop and Claude Code list and open data (samples, files,
  pasted text), describe and read tables, summarize columns, run any
  analysis and read its report back (as text, or a section as data), update
  or close reports, save report columns, edit data (including a column's
  data type and date display in place, value labels and clearing a
  formula), set row states (colours, markers, colour by a column, row
  subsets, rows picked by a formula condition), make new tables as the Data
  menu does (subset, sort, stack, unstack, transpose, remove duplicates,
  summarize, join, combine rows, distance matrix, multiple imputation),
  undo their own last data edit, create
  designed experiments, export reports, plots and tables, search the
  manuals and get the steps as a Rhai script; `run_script` only when
  allowed. Resources: the scripting and formula references and the list of
  analyses; prompts: explore a table, fit and check a model, design an
  experiment, check process capability.
- **Settings ▸ AI agents** (desktop; off by default): an MCP server on
  `127.0.0.1` (port 47821) with a bearer token, refusing requests from web
  pages, working on the tables open in the window; each change is one
  undoable step and new tables open as tabs. Allowed folders (default
  Documents/AnovaCraft/Agent), a question before each file is read or
  written (Allow, Allow for this session, Don't allow), scripts off unless
  allowed, a status-bar note naming the connected assistant, and copyable
  Claude Code and Claude Desktop set-ups.
- **`AnovaCraft mcp`**: assistants start the app itself (no separate
  helper is installed) to get the same tools over stdio without a window
  (`--folder`, `--allow-scripts`), or `mcp connect` to relay to the
  window's server; an MCP bundle (`.mcpb`) for Claude Desktop, with a small
  `anovacraft-mcp` program of its own, from `scripts/build-mcpb.sh`. In the
  Mac App Store version, sandboxed, it starts AnovaCraft's window in the
  background when needed and works through the app's server (on for that
  run even when the setting is off), and AnovaCraft asks once for each
  `--folder` not yet allowed ("AI agent access": Allow… opens the system's
  folder picker on that folder), remembering confirmed folders in later
  runs, and once whether `--allow-scripts` may turn on scripts (Allow
  scripts / Don't allow scripts, remembered).
- **Shortcuts actions** (iPad and Mac App Store builds; part of the app
  itself, which the system starts in the background to run one): Describe Data,
  Summarize Column, Fit Linear Model, Compare Groups, Check Process
  Stability, Correlate Columns, Run Analysis (any analysis, returns a
  project), Create Experiment Design (returns a CSV run sheet) and Ask the
  AnovaCraft Manual, with Siri phrases for three of them.

### Describe

- **Distribution** (one column): summary statistics (moments, skewness,
  excess kurtosis, CV, CI for the mean); *options:* quantiles (Hyndman–Fan
  types 1–9), robust estimates (median, MAD, IQR, trimmed and winsorized
  means), histogram, box plot, normal fit with Shapiro–Wilk and
  Anderson–Darling tests, normal quantile plot, Box–Cox transformation (save
  the transformed column), stem-and-leaf display (Tukey; values cut to the
  leaf unit, one, two or five lines per stem, outliers on LO/HI lines,
  depths), tolerance interval (normal with exact factors, or
  distribution-free from order statistics; two-sided or one limit; drawn on
  the histogram), outlier tests (Grubbs, Dixon r10–r22 with exact p-values,
  generalized ESD; select the flagged rows), runs tests for randomness in row
  order (above and below the median or a value, and up and down; exact),
  frequency table and chart for categorical columns (levels in natural order).
  Date columns report locations (mean, quantiles, bounds) as dates and spreads
  (standard deviation, MAD, IQR) as lengths of time.
  - *Censored values* (non-detects and detection limits): a flag column
    marks values that are only known to lie below (left-censored, the
    default) or above (right-censored) the recorded value, or a second
    column holds the upper end of an interval (empty ends open). The report
    then gives counts of exact and censored values with the detection
    limits; a nonparametric distribution function (the Kaplan–Meier
    estimate reversed for left censoring, Turnbull's estimate for mixed
    censoring; a non-detect "< d" never includes d) with its percentiles
    ("< 1" when only a bound is known) and restricted mean; maximum-likelihood
    fits of the normal, lognormal, Weibull, gamma, exponential, logistic and
    log-logistic ranked by AIC; parameters, median and mean of each fit with
    intervals; a distribution-function plot of the estimate with the fitted
    curves; and, for whole-number data, Poisson and negative binomial fits
    with censored counts. Sample: Well water arsenic. *Verified:* R
    `fitdistrplus::fitdistcens` and `survival::survfit`; count fits against
    SciPy.
- **Identify distribution** (one continuous column): maximum-likelihood fits
  of the normal, lognormal, exponential, Weibull, gamma, logistic,
  log-logistic, smallest and largest extreme value distributions, and the
  threshold forms of the lognormal, exponential, Weibull, gamma and
  log-logistic (profile likelihood over the threshold). Report: goodness of
  fit ranked by AIC with Anderson–Darling A² and p-values (published formula
  for the normal; Monte Carlo simulation, cached per family and sample size,
  for the others) and the likelihood-ratio test of each threshold; parameter
  estimates; histogram with the best density; quantile plots of the best fits
  (brushable); Johnson (SB/SL/SU, percentile method) and Box–Cox
  transformations to normality with normal quantile plots. Sample: Seal
  strength. *Verified:* closed-form and score-equation solutions, recovery of
  known parameters, simulated percentage points against D'Agostino &
  Stephens' tables, uniform p-values under the null, and Johnson fits that
  reproduce their four defining percentiles.
- **Bivariate** (two columns, by type):
  - continuous × continuous — Pearson and Spearman correlations with tests and
    95% intervals, covariance, scatter plot;
  - categorical × categorical — contingency table with margins and expected
    counts, Pearson and likelihood-ratio χ² tests, Cramér's V and (2×2) φ
    with 95% intervals by inverting the noncentral χ² distribution,
    small-count warning; adjusted (standardized) residuals with ▲ or ▼
    beside cells beyond ±1.96 (so the sign never rests on colour alone);
    differences of proportions between every pair of row groups with
    Newcombe hybrid-score intervals and a forest plot (up to 10 groups);
  - continuous × categorical — means by group with intervals, one-way ANOVA,
    pooled and Welch t (two groups) or Welch ANOVA, tests of equal
    variances, rank tests, pairwise comparisons of three or more groups
    (Tukey–Kramer by default; Games–Howell, Holm-adjusted t, Bonferroni,
    Šidák, Holm–Šidák, Fisher's LSD, Newman–Keuls, Tamhane's T2, Dunnett's
    T3 or none from the options menu), values-by-group plot.
- **Multi-way table** (several categorical columns): nested row and column
  classifications (only combinations that occur), each cell holding any of
  count, row %, column % and total %, and N, mean, SD, median, min, max and
  sum of chosen continuous columns; optional totals (All row and column) and
  subtotals of outer levels; optional frequency column. Settings editable in
  place. Sample: Multi-centre trial. *Verified:* hand-worked tables;
  frequency weights equal repeated rows.
- **Area under a curve:** x and response columns, optionally one curve per
  level of a group column; trapezoid area of the mean at each x above a
  baseline (a value, or the mean of the first points), Bailer's (1988)
  standard error from replicates with a normal interval, areas above and
  below the baseline split at crossings, peaks above the baseline (start,
  end, peak x, height, area; small peaks can be left out), a plot per curve;
  save the response minus baseline, as % of range or as a fraction of total
  (also the formula functions `subtract_baseline`, `percent_of_range`,
  `fraction_of_total`). Sample: Plasma concentration. *Verified:* hand
  calculation; R for Bailer's standard error.
- **Multiple response** (check-all-that-apply answers): items kept as one
  text column of lists (separator `;` by default, any text allowed; spaces
  around items ignored, an item ticked twice counts once; at most 1000
  different items) or as one
  indicator column per item (a non-zero number, yes, true, x or ✓ counts as
  ticked). Report: each item's count with % of cases (adding to more than
  100) and % of responses; respondents, cases with no answer and items per
  respondent; a bar chart (click a bar to select the cases that ticked the
  item); with a group column, the cross-tab of counts and % of each group's
  respondents and a 2 × G Pearson χ² test of each item with a
  Bonferroni-adjusted overall test of marginal independence (Agresti & Liu
  1999; Bilder & Loughin 2004). Items most ticked first, or as found.
  Filters: the formula functions `has_item(s, "Email")` and `item_count(s)`
  make row filters or one yes/no column per item. Sample: Visitor survey.
  *Verified:* hand-computed counts and χ² values.
- **Pharmacokinetic parameters** (non-compartmental analysis): long data
  with subject, time and concentration columns, an optional treatment or
  period column (one profile per subject and level) and a dose (none, one
  value, or a column). Per profile: Cmax, Tmax, Clast, Tlast, AUC₀–t and
  AUMC₀–t (linear trapezoid, or linear up / log down), the terminal rate
  constant λz (best fit by adjusted R² over the last three or more points
  after Cmax, the last *k* points, or a time range) with its regression,
  t½, AUC₀–∞ with the % extrapolated, AUMC₀–∞, MRT, and with a dose CL (CL/F)
  and Vz (Vz/F); extravascular dosing, intravenous bolus (C0
  back-extrapolated) or infusion. Summary by treatment: N, geometric mean
  and CV, mean, SD, median and range. Concentration–time profiles on linear
  and semi-log axes with the terminal lines. Sample: PK profiles.
  *Verified:* an independent NumPy implementation (every parameter of 24
  profiles under both area rules, 10⁻¹⁰) and hand-worked closed forms.
- **Distribution calculator** (uses no data): density or probability mass,
  P(X ≤ a), P(X ≥ a), P(a ≤ X ≤ b) or P(X < a or X > b), quantiles and
  moments for 22 distributions — normal, lognormal, exponential, gamma,
  Weibull (with thresholds), logistic, log-logistic, smallest and largest
  extreme value, uniform, triangular, beta, t, χ², F, noncentral t, χ² and F,
  studentized range, binomial, Poisson and hypergeometric — with a plot that
  hatches the region (marks the region's sticks for discrete families).
  *Verified:* SciPy 1.18 values for every family; moments, density
  integration, quantile inversion and seeded draws.

### Compare

- **One sample vs a value:** one-sample t and z, Wilcoxon signed-rank, sign
  test, test of a standard deviation; equivalence (TOST).
- **Two or more groups** (stacked or side-by-side columns): pooled and Welch t,
  Wilcoxon rank-sum (Mann–Whitney), two-sample Kolmogorov–Smirnov (exact
  without ties for small samples, asymptotic otherwise; one- or two-sided),
  one-way and Welch ANOVA, Kruskal–Wallis;
  equal-variance tests (variance ratio, Levene, Brown–Forsythe, Bartlett);
  Mood's median test (choice of how values at the median count); effect sizes
  (Cohen's d, Hedges' g, Glass's Δ; for the one-way ANOVA η², ω² and
  Cohen's f with noncentral-F intervals, Steiger 2004); equivalence (TOST);
  all-pairs comparisons by Tukey–Kramer (default), Games–Howell, Holm-adjusted t, Bonferroni, Šidák,
  Holm–Šidák, Fisher's LSD, Newman–Keuls (stepwise, coherent p-values),
  Tamhane's T2 or Dunnett's T3 (unequal variances) or Dunn; a linear-trend
  contrast across ordered groups with a test of nonlinearity; comparisons with a
  control group by Dunnett's method (two- or one-sided, simultaneous
  intervals, interval plot; up to 100 groups); comparisons with the best by Hsu's method
  (larger or smaller is better; constrained simultaneous intervals for each
  group's difference from the best of the others, a conclusion per group and
  an interval plot); for two groups, the ratio of means (first / second)
  tested against 1 with Fieller's interval, pooled and unequal variances
  (unbounded when the second mean is not clearly different from zero).
  Sample: Paint drying times.
- **Two groups, many variables:** the same Welch t, pooled t or rank-sum
  test of two groups on every chosen column (analysed columns left, grouping
  column right), p-values adjusted by any method below (Benjamini–Hochberg
  by default), a table ordered by column, p-value or size of difference, and
  a volcano plot (difference against −log₁₀ p; columns significant after
  adjustment coloured, marked and named). Sample: Gene screen (simulated).
  *Verified:* R `t.test`, `wilcox.test` and `p.adjust`.
- **Adjust and combine p-values:** a column of p-values (optional test-name
  and weight columns) adjusted by Bonferroni, Šidák, Holm, Hochberg,
  Benjamini–Hochberg and Benjamini–Yekutieli, plus Storey's q-values (λ
  chosen; 0.5 by default); a summary of rejections per method at α; Fisher's
  and Stouffer's (optionally weighted) combined tests; ordered p-values
  against the Benjamini–Hochberg line; save any adjusted column. Sample:
  Trial endpoints (invented). *Verified:* R `p.adjust`, hand calculation of
  q-values, and R for the combined tests.
- **Paired or repeated measures:** paired t, signed-rank (Hodges–Lehmann
  estimate), sign test; repeated-measures ANOVA, Friedman; equivalence of the
  mean difference or, for positive data, of the ratio of geometric means
  (TOST on logs; bounds such as 0.80–1.25). Repeated-measures ANOVA with
  three or more conditions adds Mauchly's test of sphericity and
  Greenhouse–Geisser and Huynh–Feldt (Lecoutre) corrected F tests.
  *Verified:* R `car::Anova` (O'Brien–Kaiser data).
- **Factorial repeated measures:** two- and three-way repeated-measures
  ANOVA from stacked data (one to three within-subject factors, any
  between-subject factors, four in all; replicates averaged, incomplete
  subjects dropped): design, cell means, univariate tests of every effect
  with its own error term (Type III for unbalanced groups), Mauchly's test
  and GG/HF ε with corrected p-values per within-subject effect, partial
  and generalized η², simple effects of one factor at each level of another
  and a profile plot. Sample: Reaction times by task and cue. *Verified:*
  R `car::Anova` on the O'Brien–Kaiser data (all 15 effects, both ε,
  Mauchly) and per-level simple effects.
- **Nested comparison:** nested t test or nested one-way ANOVA with
  replicate measurements within subjects (subject labels read within their
  group): REML mixed model with Satterthwaite degrees of freedom for the
  overall F test, group means and pairwise differences; variance components
  and intraclass correlation; the classical nested ANOVA when balanced; a
  plot of measurements by subject. Sample: Dendrite lengths per mouse.
  *Verified:* R `lmerTest` (`contestMD`, same contrasts) and `aov` with an
  Error stratum.
- **Proportions:** exact binomial, two-proportion (score z, Pearson and G²
  tests of equal proportions across groups), Fisher exact, McNemar for paired
  outcomes.
- **Event rates:** exact Poisson tests of a rate and of a rate ratio.
- **Stratified tables and exact tests:** a row × column table in each stratum
  (combinations of one or more stratum columns; optional frequency column;
  levels from the rows counted, so excluded rows add no empty level; at most
  500 row or column levels; levels with value labels ordered and scored by
  their codes):
  counts by stratum; per stratum and pooled, the odds ratio (2 × 2), Pearson
  χ² and Fisher's exact test for r × c tables (Mehta–Patel network
  algorithm; a seeded Monte Carlo estimate from Patefield's random tables,
  flagged in the report, when a table is too large, at a cost that does not
  grow with the total count; a table whose total exceeds 2⁵³ shows "exact
  test not available" with the reason); generalized Cochran–Mantel–Haenszel statistics
  (nonzero correlation, row mean scores, general association; numeric labels
  as scores) and, for 2 × 2 tables, the continuity-corrected Mantel–Haenszel
  test, the Mantel–Haenszel common odds ratio with the Robins–Breslow–
  Greenland interval beside the crude odds ratio, and the Breslow–Day test
  with and without Tarone's correction. Optionally each stratum's Pearson
  and exact p-values adjusted across strata for the false discovery rate
  (Benjamini–Hochberg, Benjamini–Yekutieli, or Storey q-values with π̂₀).
  Without strata: one table with its exact test. Sample: Multi-centre trial. *Verified:* statsmodels
  `StratifiedTable`, Agresti's job satisfaction table (general association
  10.2 on 9 df), an independent NumPy implementation, exact enumeration and
  R's published Fisher example (p = 0.7827).
- **Goodness of fit for counts:** Pearson χ² and likelihood-ratio G² tests of a
  category column against equal or given proportions (ratios such as
  9 : 3 : 3 : 1), or of a count column against a Poisson distribution with the
  mean estimated (neighbouring counts pooled until each cell expects at least
  a chosen minimum, 5 by default; one degree of freedom for the mean); optional
  frequency column; observed, expected, contribution to χ² and Pearson
  residual per cell, and a plot of observed against expected counts. Sample:
  Horse-kick deaths. *Verified:* Mendel's peas and von Bortkiewicz's horse
  kicks against SciPy.
- **Crossover trial and equivalence:** a two-period, two-treatment crossover
  from stacked data (response, subject, period and treatment columns):
  sequence summary, treatment, period and carryover effects with t tests,
  the analysis of variance (carryover against subjects within sequences),
  average equivalence by two one-sided tests on the difference or the ratio
  of geometric means (log scale, with the within-subject CV), and subject
  profiles by sequence. Sample: Bioequivalence crossover. *Verified:* against
  an independent least-squares fit of the crossover model (NumPy).
- **Power and sample size:** one-sample t and z, paired t (from the SD and the
  correlation), two-sample t, one-way ANOVA, one and two proportions, one and
  two Poisson rates (proportions and rates by the large-sample z test, named
  in the Assumptions table), one standard deviation, two variances,
  equivalence (one or two samples); margins of error for a mean, proportion (Wilson), standard
  deviation or rate, as the probability that the interval's margin is at most
  E; tolerance intervals (probability that the content stays below a chosen
  limit; one- or two-sided); distribution-free tolerance intervals between
  order statistics (the confidence of covering a proportion P with m order
  statistics outside, from the exact binomial sum; Wilks 1941, Guenther
  1977); two-level factorial (full or fractional, center
  points, main effects or two-factor interactions), screening (Plackett–Burman
  runs) and general full factorial designs, in replicates (noncentral F).
  Solve for power, sample size or detectable effect (smallest margin or
  content limit); power curves by sample size and by effect for every design.
  *Verified:* closed forms evaluated with SciPy 1.18, an exact binomial sum
  for the proportion margin, quadrature for two-sided tolerance intervals, and
  simulation.
- **Permutation test:** two independent groups (difference of means or of
  medians), paired columns (sign-flip test of the mean difference) or the
  correlation of two columns (Pearson or Spearman); exact enumeration of every
  arrangement when there are at most a chosen number (100 000 by default),
  otherwise seeded Monte Carlo with the (b + 1)/(B + 1) p-value, run in
  parallel and reproducible from the seed; one- or two-sided; a histogram of
  the null distribution with the observed value marked. Sample: Repair times.
  *Verified:* exact p-values against SciPy 1.18 `permutation_test` (full
  enumeration) for all three designs; Monte Carlo within binomial error of
  the exact p-value.
- **Bootstrap of any report table** (right-click a report table ▸ Bootstrap
  this table…, or ⋯ Options ▸ Bootstrap a table): re-runs the report on B
  row resamples (with replacement from the included rows with values in the
  report's columns; optionally within the levels of a stratum column),
  seeded per replicate and in parallel, and collects the chosen cells (rows
  and columns of that table): original estimate, bootstrap mean, bias,
  standard error, percentile and BCa intervals (jackknife acceleration, up to
  500 rows), the count of failed replicates, and a histogram of each
  statistic's bootstrap distribution with the estimate and interval marked.
  Saved in projects with the bootstrapped report. Sample: Repair times.
  *Verified:* BCa and percentile limits against SciPy 1.18 on identical
  replicates (one sample and stratified two-sample statistics); bootstrap SE
  of a mean ≈ s/√n·√((n − 1)/n); coverage on simulated normal and
  exponential samples.
- *Verified:* published textbook examples and SciPy.
- **Bayesian** (Compare ▸ Bayesian, also under Model; `stat-bayes`):
  - *Bayesian estimation:* closed-form posterior of a mean (Jeffreys or an
    informative prior; one group, two groups with pooled or Behrens–Fisher
    posterior, paired columns), a proportion (Jeffreys, flat or informative
    beta; labelled outcomes with an event and frequency, or successes out of
    trials; two groups by difference, ratio or odds ratio) or an event rate
    (gamma prior, exposure column; two groups by an exact scaled-F rate
    ratio); posterior summary with equal-tailed and HPD intervals (a ratio's
    mean and SD shown as — with a note when they do not exist), posterior
    probabilities about a reference value and a region of practical
    equivalence, the Savage–Dickey Bayes factor for proper priors, prior and
    posterior density plots.
  - *Bayes factor tests:* one-sample, paired and two-sample t (JZS Cauchy
    prior, scale r), Pearson correlation (stretched beta, width κ), and
    contingency tables (Dirichlet, all four sampling plans); two- or
    one-sided; evidence labels, posterior of the effect size, and a
    robustness plot of BF₁₀ over the prior scale.
  - Samples: Response rates by site, Stroop reaction times.
  - *Verified:* Bayes factors against R BayesFactor 0.9.12; posteriors
    against closed forms and quadrature identities.

### Model

The menu groups its items under headings: linear models; generalized,
nonlinear and mixed; method comparison and stability; predictive models;
compare and optimize.

- **Linear model:** continuous and categorical predictors, interactions and
  powers; models kept hierarchical (heredity enforced in the dialog; a note when
  a model breaks it). Report: fit statistics (R², adjusted R², RMSE, AICc, BIC),
  Effect Pareto (−log₁₀ p), parameter estimates (their title names the
  reference levels and says when continuous predictors are centered in
  higher-order terms, as in every model report; terms written as effects are,
  `x × z` and `x²`), effect tests, fitted line or
  observed-vs-predicted plot. *Options:* ANOVA table (with lack of fit
  tested against pure error whenever rows repeat a setting of the
  predictors), confidence limits,
  confidence band, residual plot (with dashed ±2 RMSE lines), influence diagnostics (leverage, Cook's
  distance, residual quantile plot), residual tests (Durbin–Watson d with
  exact p-values up to 400 rows and both one-sided alternatives, lag-1
  autocorrelation; Koenker's Breusch–Pagan test of constant variance), effect sizes (η², partial η², ω² and
  Cohen's f per effect, with noncentral-F intervals; Steiger 2004), Response
  Explorer, 3-D surface profiler.
  *Spline terms* (More options): a continuous predictor entered as a natural
  cubic spline or a linear, quadratic or cubic B-spline, with a number of
  interior knots at quantiles or knots at typed values; its effect test is
  the joint test of its columns, and saved prediction formulas include the
  basis (`natural_spline`, `bspline`). *Comparisons within slices*
  (options menu or dialog): for each two-factor interaction of categorical
  factors, each factor tested at every level of the other with F tests from
  the model's error, and pairwise differences of least-squares means within
  each slice (Tukey, Holm, Bonferroni, or tests only). *Slopes by group*:
  for a factor × continuous effect, each group's slope with its interval,
  the test of equal slopes, and pairwise slope differences with the same
  adjustments. Save predicted values and residuals as new columns (every row with complete
  data, excluded rows included), or **Save prediction formula**: the fitted
  equation as a formula column, so predictions follow edits to the data and
  are computed for new rows. Linear, generalized linear, penalized model and
  decision tree reports end with a Prediction Formula section showing that equation, with a
  Copy formula button (coefficients rounded to 15 significant digits so
  floating-point noise such as 1.8899999999999992 reads 1.89; levels the
  model never saw give `missing_number()`).
  - *One-way models* (a single categorical factor): tests of equal variances
    (Levene, Brown–Forsythe, Bartlett) and a choice of pairwise comparisons —
    Tukey–Kramer (default), Games–Howell, Holm-adjusted t, Bonferroni, Šidák,
    Holm–Šidák, Fisher's LSD, Newman–Keuls (stepwise, coherent p-values),
    Tamhane's T2 or Dunnett's T3 (unequal variances), or none;
    a linear-trend test across ordered levels; comparisons with a control level (Dunnett); and comparisons with the best
    (Hsu; larger or smaller is better).
- **Response surface:** full second-order model on coded factors; analysis of
  variance with lack of fit against pure error (centre points and other
  repeated runs); stationary point and canonical analysis; ridge paths of maximum and minimum response;
  contour plots over any two factors (back to the first two when an edit
  leaves fewer factors), filled with a colour bar; Response Explorer and 3-D
  profiler.
- **Mixture model:** Scheffé linear, quadratic and special-cubic models;
  mixture Response Explorer (moving one component rescales the others);
  ternary plots filled as contour maps.
- **Stepwise selection:** forward, backward or mixed, by p-values, AIC or BIC,
  with heredity rules; step history; open the selected model as a linear model.
  *Several responses, each with its own search:* the same candidates searched
  separately for each response, the selected models opened together in a
  several-responses report (desirability, best settings, simulation).
- **Screen many responses:** the same model fitted to every chosen response
  column against the same factors — linear model, Poisson or negative
  binomial regression for counts, or Kruskal–Wallis for one factor — with
  each effect's p-values adjusted across the responses for the false
  discovery rate (Benjamini–Hochberg, Benjamini–Yekutieli or Storey
  q-values). Report: summary with discoveries per effect, a results table per
  effect (sorted by p-value, effect size or column order; discoveries
  marked), a volcano plot per effect (effect size against −log₁₀ p, the
  discoveries named), and for two-level factors the difference (or rate
  ratio) with its interval and a forest plot. Optional subgroups screen each
  level of a column separately. ⋯ Options opens any response's full report,
  smallest q first. Sample: *Transcript counts (simulated)*.
- **Best subsets:** the best models of each size among every subset of the
  candidate effects (branch and bound), with forced effects, heredity rules,
  models kept per size and a largest size; R², adjusted R², Mallows' Cp, AICc
  and BIC for each; the best overall by a chosen criterion, a plot of the
  criterion against size, and any model opened as a linear model.
- **Generalized linear model:** binomial (logit, probit or complementary
  log-log link), Poisson (log or identity), Gaussian (identity or log) and
  Gamma (inverse, log or identity; Pearson dispersion, t tests) families;
  categorical predictors; the response is chosen first and suggests a
  distribution (binomial, Poisson or normal) from its values; an **Event**
  choice sets which of a binomial response's two values is modelled
  (`event` in scripts and projects); two-factor interactions, spline terms,
  comparisons within slices and slopes by group as in the linear model (Wald
  F slice tests, differences on the link scale); likelihood-ratio test per term; fitted curve or
  observed-vs-fitted plot; profilers. Save predicted values (the fitted mean),
  or the prediction formula as a formula column (the inverse link of the
  linear predictor: `logistic(…)`, `normal_cdf(…)`, `exp(…)`, …).
- **Count, proportion, cost, rare-event, quantile and robust regression**
  (one dialog, six menu items; `regression-model` in scripts and projects):
  negative binomial regression with θ, a boundary likelihood-ratio test of
  overdispersion, observed and expected count frequencies and an AIC
  comparison with Poisson; zero-inflated and hurdle Poisson and negative
  binomial models with their own zero-part predictors, estimates for each
  part and likelihood-ratio tests per term; beta regression (logit, probit or
  complementary log-log mean link, constant or modelled precision, pseudo-R²,
  0 and 1 compressed into the interval); Tweedie regression (log link, power
  fixed or estimated by profile likelihood with its plot, Pearson dispersion,
  F tests, AIC from the series density); Firth logistic regression
  (penalized likelihood ratio tests, profile penalized likelihood intervals,
  Event choice); quantile regression at up to nine quantiles (exact simplex
  solution, Hendricks–Koenker standard errors, R¹, a line per quantile and
  coefficient-by-quantile plots); robust Huber or bisquare M-estimation (MAD
  scale, tuning constant, least squares beside it, a plot of row weights and
  saved weights). Interactions, Effect Pareto, profilers, saved predictions
  and prediction formulas for all; samples in the group *Counts, rates and
  robust fits*. Checked against R (MASS, pscl, betareg, statmod, tweedie,
  logistf, quantreg).
- **Ordinal and nominal logistic regression:** a response with several
  categories, any column. Ordinal: the proportional-odds (cumulative logit)
  model with the categories in an order set in the dialog, thresholds and
  common coefficients, and the score test of parallel lines. Nominal:
  baseline-category logits against a chosen reference category. Effects,
  interactions and heredity as in the linear model; Effect Pareto and
  likelihood-ratio test per effect; Wald estimates and odds ratios with
  intervals; −2 log-likelihood, whole-model test, AIC, BIC, McFadden and
  Nagelkerke pseudo-R²; classification table; predicted probabilities against
  a continuous predictor. Save each category's probability and the most
  likely category as formula columns.
- **Dose–response (probit) analysis:** proportion responding (counts out of
  subjects, or 0/1 rows) against log₁₀, ln or linear dose with a probit, logit
  or complementary log-log line; effective doses (ED50 and any other
  percentages) with Fieller fiducial limits and delta-method limits; Pearson
  χ² test of fit and Finney's heterogeneity factor (with t) when it is
  significant; observed and expected responses; curve with the effective doses
  marked. Zero-dose controls are left out on a log scale.
- **Treatment effects from observational data** (Model ▸ Generalized, nonlinear and mixed ▸ Treatment effects
  (observational data)…): a two-level treatment's effect on a continuous,
  binary (0/1) or count outcome adjusted for covariates through a logistic
  propensity-score model. Inverse-probability weighting (normalized;
  stabilized weights optional), augmented inverse-probability weighting
  (doubly robust, with normal, logistic or Poisson outcome models in each
  group), or nearest-neighbour matching on the logit of the score (1:k, with
  or without replacement, caliper in SDs of the logit); ATE or ATT; trimming
  of extreme scores. Mean, risk or rate difference, and risk, rate and odds
  ratios, with sandwich intervals that allow for the estimated scores (robust
  clustered intervals for matched data) or stratified bootstrap percentile
  intervals. Covariate balance table (standardized mean differences and
  variance ratios before and after adjustment, every level of a categorical
  covariate) and balance dot plot with the 0.1 threshold; brushable
  propensity-score overlap plot; outcome means, effective sample sizes;
  subgroup estimates (each subgroup refitted) with a forest plot and
  Cochran's Q test of equal effects. Save propensity scores, weights and
  matched sets. Sample: Cardiac rehabilitation (invented).
- **Nonlinear regression:** least squares for a curve from the library —
  exponential growth or decay, exponential with an asymptote, logistic with 3
  or 4 parameters, Gompertz, Michaelis–Menten, power, rational (linear over
  linear), straight line, four-parameter dose–response on log dose or dose,
  five-parameter asymmetric logistic, Weibull and beta growth, segmented line
  with one breakpoint, sum of two exponentials, Gaussian and Lorentzian peaks
  — with automatic starting values and exact derivatives, for a
  differential equation dy/dx = g(x, y; θ) with the starting value as a
  parameter (adaptive Dormand–Prince 5(4)), for an implicit curve
  F(x, y; θ) = 0 by orthogonal distance, or for any
  model formula with named parameters (written like a formula column, columns
  and parameters as variables; derivatives by central differences). Starting
  values, lower and upper bounds per parameter (equal bounds fix a parameter
  at a known value: it is not estimated and uses no residual degree of
  freedom), iteration limit; a formula in two columns is a fitted surface
  (contours, Response Explorer and 3-D surface profiler). Global fits of
  several data sets with each parameter shared or fitted per data set;
  weights 1/Y², 1/Y or a weight column; robust (Cauchy-loss) fitting, or
  least squares after removing ROUT outliers at a chosen Q; model comparison
  by the extra sum-of-squares F test and AICc (does a parameter differ
  between data sets, one curve for all, or another library curve); inverse
  prediction of x for rows with a response but no x, with intervals
  (standard curves); Hougaard skewness of each estimate;
  Levenberg–Marquardt with Gauss–Newton steps and Bates & Watts' relative
  offset convergence criterion. Report: fit summary (SSE, residual standard
  error, df, iterations, convergence), warnings (no convergence, a parameter
  on a bound, an open profile limit), estimates with asymptotic standard
  errors, t ratios, Wald intervals and profile t (likelihood-ratio)
  intervals, correlation of estimates, fitted curve with the confidence band
  for the mean and prediction limits (delta method; observed by predicted
  when the formula reads several columns), residuals by predicted, and the
  fitted model as a Prediction Formula. Save predicted values, residuals,
  inverse predictions, distances to an implicit curve, or the prediction
  formula as a formula column.
- **Curve templates** (Model ▸ Generalized, nonlinear and mixed ▸ Curve templates): 37 ready-made assay
  models in five experiment types, fitted as nonlinear regressions with
  starting values computed from the data, default bounds, sharing and
  weighting. Immunoassay standard curves (4PL and 5PL, 1/Y² weights):
  back-calculated standards with recovery against ICH M10 limits (±20%,
  ±25% at the lowest and highest standard; at least 75% of standards and
  six levels; all adjustable), precision profile with the lower and upper
  limits of quantitation at a CV limit, and unknown samples read off the
  curve times a dilution factor with intervals and in-range flags. Receptor
  binding: saturation (one site, two sites, total and nonspecific fitted
  together), competition (one and two sites with Ki by Cheng–Prusoff,
  homologous competition), association (one or several ligand
  concentrations), dissociation and competitor (Motulsky–Mahan) kinetics.
  Enzyme kinetics: Michaelis–Menten with kcat, substrate inhibition,
  allosteric (Hill), competitive, uncompetitive, noncompetitive and mixed
  inhibition as global fits with the four mechanisms compared by AICc and
  Akaike weights, Morrison tight binding, and the integrated
  Michaelis–Menten progress curve (Lambert W). Dose–response: agonist (EC50,
  pEC50, ECF) and inhibitor curves, bell-shaped and biphasic curves,
  Gaddum–Schild global fit with pA2 and a Schild plot and slope test, the
  operational model of agonism (τ, KA), and relative potency from parallel
  curves with a parallelism test. Growth, decay and survival: modified
  Gompertz and Baranyi–Roberts growth with doubling times, one- and
  two-phase decay, one-phase association, plateau then decay, linear-quadratic
  cell survival (α/β, SF2, D10), Boltzmann and Arrhenius. Derived quantities
  with intervals (a parameter's profile interval mapped through the
  function, or the delta method), per data set when parameters are not
  shared. Reopens in its dialog from Edit analysis; scripts give a
  `template` member. Samples (Curve fitting): ELISA plate, receptor
  saturation, competition binding, enzyme inhibition, antagonist shift,
  bacterial growth, clonogenic survival and potency assay.
- **Method comparison:** Deming regression with a known error-variance ratio
  (orthogonal at 1) and jackknife intervals; Passing–Bablok regression with
  its cumulative-sum linearity test (an undefined slope limit for negatively
  related methods shows as ∞ with a note); constant and proportional differences read
  from the intervals; scatter plot with the identity and fitted lines;
  difference (Bland–Altman) plot with limits of agreement.
- **Shelf life:** stability data of several batches; ICH Q1E poolability
  tests of slopes and intercepts at 0.25 choosing separate, parallel or pooled
  lines (with two times per batch the slope test is skipped and slopes assumed
  common, with a note); shelf life where the one-sided 95% bound meets a lower or upper limit
  (two-sided bounds with both limits), per batch and overall; the unit of
  time (months by default) sets ICH Q1E's extrapolation limit of twice the
  data and no more than 12 months beyond them, and the report gives the shelf
  life within that limit; plot with the bound, limits and shelf life; note on
  ICH extrapolation limits. Batches can instead be a random sample: random
  intercepts and slopes by REML, the shelf life where the one-sided bound for
  a future batch (or for the mean of all batches) meets the limit, with
  Satterthwaite df, batch-to-batch variances and each batch's predicted line.
- **Mixed model:** linear and generalized linear mixed models — random
  intercepts and correlated or independent slopes for crossed or nested
  grouping columns; normal (REML or ML, Satterthwaite t/F tests), binomial,
  Poisson, Gamma and negative binomial families (Laplace, or adaptive
  Gauss–Hermite quadrature for one random intercept); variance components with
  Satterthwaite χ² limits (a component at zero is shown as 0 at the boundary
  without limits, a barely determined one with an unbounded upper limit),
  random-effect correlations, conditional modes;
  comparisons within slices and slopes by group of the fixed effects
  (Satterthwaite F tests for normal models); save
  population-level predictions, predictions with random effects, or residuals.
  Frequency and weight columns (all families; no weights for binomial) and an
  offset (GLMMs). Normal family: residual variances that differ by a grouping
  column, with a likelihood-ratio test of one variance; between–within
  denominator df beside Satterthwaite; CR2 cluster-robust standard errors on
  the outermost grouping, with Bell–McCaffrey df and HTZ effect tests.
  Ordinal family (cumulative logit; Laplace or adaptive quadrature):
  thresholds, odds ratios, observed and predicted category probabilities;
  save a probability column per category and the most likely category.
- **Bayesian** (Model ▸ Generalized, nonlinear and mixed ▸ Bayesian, also under Compare; `stat-bayes`):
  - *Bayesian linear model or ANOVA:* every model that keeps heredity
    compared by Bayes factors under Zellner–Siow or hyper-g priors for
    continuous effects and g-priors with orthonormal contrasts for factors;
    uniform or beta-binomial model prior; posterior model probabilities,
    effect inclusion probabilities and inclusion Bayes factors with a plot,
    model-averaged and best-model estimates with credible intervals.
  - *Bayesian regression or hierarchical model:* normal, logistic, Poisson
    and negative binomial models with group effects (intercepts and slopes,
    nested groupings), trials, offsets or known SDs (meta-analysis);
    weakly informative autoscaled priors (normal, t or Cauchy coefficients;
    exponential, half-normal, half-t or half-Cauchy SDs); NUTS with step-size
    and mass-matrix adaptation, 4 seeded chains in parallel; posterior
    summary with rank-normalized R̂, bulk and tail ESS and MCSE, group
    effects, sampler diagnostics and plain-language warnings, PSIS-LOO and
    WAIC, coefficient interval plot, trace, rank, autocorrelation and density
    plots of a chosen parameter, posterior predictive check.
  - Samples: Eight schools (Rubin 1981), Response rates by site, Stroop
    reaction times. Scripts: `t.analyze("bayesian-model", #{...})` and the
    other three keys.
  - *Verified:* model Bayes factors against R BayesFactor; R̂/ESS/MCSE
    against the R posterior package; LOO/WAIC against R loo; posteriors
    against long PyMC runs; simulation-based calibration of the sampler.
- **Penalized regression:** lasso, ridge and elastic net with the penalty
  chosen by k-fold cross-validation (λ_min and λ_1SE); coefficient paths;
  coefficients in original units; profilers. Save predicted values or the
  prediction formula (the λ_1SE fit; dropped predictors left out).
- **Decision tree** (Model ▸ Predictive models ▸ Decision tree): classification trees for a
  categorical response and regression trees for a continuous one (Breiman,
  Friedman, Olshen & Stone 1984).
  - *Growing:* Gini or entropy splits (classification), squared-error splits
    (regression); categorical predictors split into two groups of levels
    (exhaustively for up to 10 levels with three or more classes, otherwise by
    ordering levels on the response); minimum node and leaf sizes and a
    maximum depth.
  - *Missing values:* surrogate splits send a row with a missing predictor
    the way its best-agreeing other predictor goes, or the majority way.
  - *Pruning:* weakest-link cost-complexity pruning, with the size chosen on
    validation rows, or by cross-validation when there are none: the
    smallest tree within one standard error of the best (default), the
    lowest held-out error, or no pruning.
  - *Report:* summary, fit measures by role, confusion matrix, a tree diagram
    (each node's rule, count, prediction and class-share bar; click a node to
    select its training rows in every view, shift or ⌘/Ctrl to add; − / +
    hides or shows a branch), variable importance, a leaf table with each
    leaf's full rule, held-out error against tree size, the pruning
    sequence, and the prediction formula. Response Explorer and 3-D profiler.
  - *Save:* predicted values, or each class's probability and the most likely
    class, as formula columns (nested `if` expressions that route missing
    values as the tree does), and the validation roles as a column.
  - Sample: *Loan applications* (a three-class outcome with training,
    validation and test rows from a column, and a regression tree of the
    interest rate sized by 10-fold cross-validation).
- **Random forest** (Model ▸ Predictive models ▸ Random forest): many unpruned trees, each grown
  on a bootstrap sample of the training rows and choosing each split from a
  random subset of predictors (Breiman 2001); classification forests average
  the trees' class probabilities, regression forests their predictions.
  - *Settings:* number of trees, predictors tried per split (default √p for a
    categorical response, p/3 for a continuous one), bootstrap sample size as
    a share of the training rows, minimum node and leaf sizes, maximum depth,
    Gini or entropy, and a seed (trees are grown in parallel and the result
    does not depend on the number of threads). Missing values follow
    surrogate splits.
  - *Report:* summary (out-of-bag error, mean leaves per tree), fit measures
    by role with an out-of-bag row (or cross-validated measures when k-fold
    is chosen: one forest per fold), confusion matrix, variable importance
    (permutation importance on each tree's out-of-bag rows with its standard
    error, and impurity reduction per tree with its share), and out-of-bag
    error against the number of trees. Response Explorer and 3-D profiler.
  - *Save:* predicted values, or each class's probability and the most likely
    class, and the validation roles.
  - Sample: *Loan applications* (a forest of the outcome on the same roles as
    the tree).
- **Boosted trees** (Model ▸ Predictive models ▸ Boosted trees): gradient boosting (Friedman
  2001), a sum of small regression trees each fitted to the gradient of the
  loss at the fit so far and shrunk by a learning rate.
  - *Losses:* squared or absolute error (absolute: leaf values are medians,
    robust to outlying responses) for a continuous response; logistic for two
    classes; multinomial (one tree per class per round) for more.
  - *Trees:* second-order (Newton) split gains and leaf values with an L2
    penalty (Chen & Guestrin 2016); continuous predictors binned at
    training-row quantiles so splits scan histograms; categorical predictors
    split into two groups of levels; missing values go the way each split
    learned for them.
  - *Settings:* greatest number of rounds, learning rate, tree depth, rows
    per leaf, L2 penalty, share of rows per round (stochastic gradient
    boosting), rounds without improvement before stopping, seed.
  - *Rounds kept:* the smallest validation loss (boosting stops once
    validation rows stop improving), or the smallest k-fold cross-validated
    loss, or every round without validation.
  - *Report:* summary, fit measures by role (cross-validated with k-fold),
    confusion matrix, variable importance (total gain, share, number of
    splits), and training and held-out loss by round with the kept round
    marked. Response Explorer and 3-D profiler.
  - *Save:* predicted values, or each class's probability and the most
    likely class, and the validation roles.
  - *Verified:* a one-round stump against hand-computed Newton leaf values
    and gain; the same seed gives the same model.
  - Sample: *Loan applications* (boosted trees of the outcome, stopped on
    the validation rows).
- **Partial least squares** (Model ▸ Predictive models ▸ Partial least squares): regression on a
  few latent factors, weighted sums of the predictors chosen to explain both
  the predictors and the response (Wold; de Jong 1993). Suited to many
  strongly correlated predictors, even more predictors than rows.
  - *Methods:* SIMPLS (default) or NIPALS; predictors centered and optionally
    standardized to unit variance.
  - *Number of factors:* fixed, or the fewest factors whose held-out mean
    squared error is within one standard error of the smallest (on the
    validation rows, or by k-fold cross-validation; 10 folds when every row
    trains).
  - *Categorical response:* PLS discriminant analysis, one indicator per
    class; class probabilities are the fitted indicators clipped to [0, 1]
    and rescaled to sum to one.
  - *Report:* summary, factors table (X and Y variance explained, cumulative,
    held-out PRESS and RMSE, ◀ marks the number used), PRESS by number of
    factors, fit measures by role, confusion matrix, variable importance in
    projection (VIP; above 1 important), coefficients in original units, X
    loadings, and a score plot of the first two factors (points grouped by
    class for PLS-DA, every point a data row for brushing). Response
    Explorer and 3-D profiler.
  - *Save:* predicted values with a prediction formula (continuous
    response), or each class's probability and the most likely class, and
    the validation roles.
  - *Verified:* with every factor, PLS equals least squares (to 10⁻⁹); one
    factor matches its closed form; NIPALS and SIMPLS agree for one
    response; scores are orthogonal; VIP has mean square 1.
  - Sample: *Fuel spectra* (octane from 40 near-infrared absorbances, factors
    chosen by 10-fold cross-validation); *Flower measurements* (PLS-DA of
    the variety).
- **Support vector machine** (Model ▸ Predictive models ▸ Support vector machine): C-support
  vector classification for a categorical response (Cortes & Vapnik 1995)
  or ε-support vector regression for a continuous one, solved by SMO with
  second-order working-set selection (Platt 1998; Fan, Chen & Lin 2005).
  - *Kernels:* radial basis exp(−γ‖u − v‖²) (default), polynomial
    (γuᵀv + 1)ᵈ of degree 2 to 5, or linear.
  - *Inputs:* continuous predictors standardized on the training rows;
    categorical predictors as one indicator per level; rows missing a
    predictor are left out. For regression the response is standardized
    too, so ε is in response standard deviations (default 0.1).
  - *Tuning:* C over 0.25, 1, 4, 16 and 64, and γ over g/16, g/4, g and 4g
    (g = 1 / number of inputs), by the smallest held-out error on the
    validation rows or by k-fold cross-validation (5 folds when every row
    trains); either can be fixed instead.
  - *Several classes:* one machine per pair of classes, the class with the
    most votes predicted. *Probabilities:* Platt's sigmoid fitted to 5-fold
    cross-validated decision values of each machine (Lin, Lin & Weng 2007),
    combined across pairs by pairwise coupling (Wu, Lin & Weng 2004).
  - *Report:* summary (kernel, C, γ, support vectors and how many sit at
    the bound), tuning table with ◀ marking the setting used, held-out
    error by cost with one line per γ (each labelled), fit measures by role
    (cross-validated with k-fold), confusion matrix, and for a linear
    machine with one decision function its weights. Response Explorer and
    3-D profiler.
  - *Save:* predicted values, or each class's probability and the most
    likely class, and the validation roles.
  - *Verified:* the closed-form maximum-margin solutions of small separable
    problems (weights, offset, and support vectors on the margin); ε-SVR
    residuals within ε on exact linear data; Platt scaling and pairwise
    coupling recover known probabilities; seeded fits repeat exactly.
  - Sample: *Pump sensors* (radial and linear kernels of a fault flag set
    outside an elliptical safe zone, compared on the test rows, and an
    ε-regression of efficiency).
- **Multivariate adaptive regression splines** (Model ▸ Predictive models ▸ Adaptive regression
  splines): Friedman's (1991) method for a continuous response, a sum of hinge
  functions max(0, x − t), max(0, t − x) with knots found in the data, and
  their products up to the chosen interaction degree (additive, pairs, or
  three predictors).
  - *Forward pass:* adds the reflected pair (on any parent term, any
    predictor not already in it, any allowed knot) that most reduces the
    residual sum of squares, using Friedman's fast knot update; stops at
    the maximum number of terms, a gain in R² below the threshold (0.001),
    R² of 1 − threshold, or no improvement. Knots respect Friedman's
    minimum span and end span (α = 0.05), or set spans.
  - *Predictors:* continuous ones through hinges, or only linearly when
    listed as linear; categorical ones through indicators of each level but
    the first. Training rows missing a predictor are left out.
  - *Pruning:* backward elimination gives the best subset of each size; the
    size is chosen by GCV with a penalty per knot (2 additive, 3 with
    interactions; settable), by the validation rows, or by k-fold
    cross-validation (each fold repeats both passes).
  - *Report:* summary (terms, stop reason, RSS, R², GCV, generalized R²),
    fit by role, basis functions with coefficients, variable importance
    (number of subsets using each predictor, GCV and RSS reductions), GCV
    (and held-out error) by number of terms with the size kept marked, the
    forward-pass steps. Response Explorer and 3-D profiler.
  - *Save:* predicted values, the prediction formula as a formula column
    (hinges are `max(…, 0.0)` expressions, levels a `switch`), and the
    validation roles.
  - *Verified:* known hinges are recovered exactly; additive fits match the
    R package earth to rounding (see `docs/validation.md`).
  - Sample: *Fuel consumption* (degree-2 and additive models sized on the
    validation rows, boosted trees, and the three compared on the test
    rows).
- **Neural networks** (Model ▸ Predictive models ▸ Neural network): fully connected
  feed-forward networks with one or two hidden layers of tanh, logistic,
  rectified linear or identity nodes, for a continuous response (linear
  output, squared error) or a categorical one (a logistic output for two
  classes, softmax for more; cross-entropy).
  - *Inputs:* continuous predictors standardized on the training rows,
    categorical ones as one indicator per level; a continuous response is
    standardized and predictions returned in its units.
  - *Fitting:* weight decay (α / 2n) Σ w², with α tuned over 10⁻⁴ … 10 on
    the validation rows or by k-fold cross-validation (5 folds when every
    row trains), or fixed; L-BFGS (up to 2,000 rows) or Adam mini-batches
    (above), or either chosen; several seeded random starts (Glorot
    initialization) with the best kept, run in parallel and repeating
    exactly.
  - *Report:* summary (layers, output, penalty and how it was chosen,
    solver and iterations, every start's objective, folds not fitted),
    network diagram
    (layers as columns of marked nodes, inputs named on the axis), penalty
    tuning table and held-out error by log₁₀ α, fit measures by role
    (cross-validated with k-fold), confusion matrix, a heat map of each
    layer's weights with values printed. Response Explorer and 3-D
    profiler.
  - *Save:* predicted values, or each class's probability and the most
    likely class; for a continuous response the prediction formula as a
    formula column (hidden nodes as `tanh`, `logistic` or `max` of their
    weighted sums); the validation roles.
  - *Verified:* objective, gradient and predictions at scikit-learn's
    fitted weights for regression, two-class and three-class networks;
    fits from random starts reach scikit-learn's objective (see
    `docs/validation.md`).
  - Sample: *Polymer batches* (networks of strength and grade tuned on the
    validation rows, boosted trees of strength, and the two strength models
    compared on the test rows).
- **Gaussian processes** (Model ▸ Predictive models ▸ Gaussian process): a continuous response
  as a Gaussian process with a constant mean, Matérn 5/2 (default) or
  squared-exponential covariance and one length scale per input (automatic
  relevance; continuous inputs scaled to 0–1, categorical ones as one
  indicator per level), and a nugget estimated or fixed.
  - *Fitting:* signal variance, length scales and nugget by maximum
    likelihood (BFGS on log parameters within bounds, analytic gradient),
    from several Latin-hypercube starts with the best kept; up to 2,000
    rows.
  - *Report:* summary (kernel, signal and noise SD, log likelihood, every
    start's log likelihood), length scales in fractions of the range and in
    data units with sensitivities, fit measures by role with exact
    leave-one-out predictions (or validation roles, holdout or k-fold),
    actual by predicted, contour maps of the predicted mean and its standard
    error over the first two continuous inputs with the runs marked.
    Response Explorer with confidence bands and 3-D profiler.
  - *Save:* predicted values, standard errors, validation roles.
  - *Verified:* log marginal likelihood, its gradient, fitted
    hyperparameters and predictions against scikit-learn's
    `GaussianProcessRegressor` (see `docs/validation.md`).
  - Sample: *Reaction yield (simulated)*.
- **Explaining predictive models** (⋯ Options menu of every predictive model
  report: penalized regression, decision tree, random forest, boosted trees,
  partial least squares, support vector machine, adaptive regression
  splines, neural network, Gaussian process). Explains the prediction the
  Response Explorer shows (a value, or a class probability).
  - *Partial dependence with ICE curves:* one plot per predictor, the mean
    prediction over the training rows (up to 500) as the predictor moves
    over 25 values of its range (or its levels), with up to 60 rows'
    individual curves and every row at its own value (linked to the data);
    optionally centred at the first value.
  - *Shapley values:* exact path-dependent TreeSHAP for decision trees,
    random forests and boosted trees (score scale, e.g. log-odds, for
    boosted classifiers) for every training row; for other models
    interventional values against 25 background rows for up to 200 rows,
    exact over all coalitions up to 8 predictors, otherwise from 8
    antithetic pairs of random orderings with Monte Carlo standard errors.
    Sections: summary (mean |value|, share, mean value), the values of
    every row by predictor (stacked points marked by the third of the
    predictor's values, linked to the data), and one row's breakdown with
    the running total from the baseline ("Explain the selected row").
  - *Save:* Shapley values, one column per predictor.
  - Saved with the report in projects; scripts set `explain` in the
    request.
  - *Verified:* partial dependence and ICE against scikit-learn's
    `partial_dependence`; exact Shapley values against shap's Exact
    explainer; TreeSHAP against shap's TreeExplainer on scikit-learn trees
    and a forest (see `docs/validation.md`).
  - Sample: *Home heating energy (simulated)* (boosted trees with both
    explanations, and a neural network with Shapley values).
- **Model search** (Model ▸ Predictive models ▸ Model search): fits every predictive model that
  suits the response (decision tree, random forest, boosted trees, neural
  network, support vector machine, adaptive regression splines for a
  continuous response, partial least squares, discriminant analysis for a
  categorical one), each with its defaults and the same roles, and ranks
  them by held-out error.
  - *Ranking:* RMSE, or log loss (ties by misclassification) for classes, on
    the validation rows or by k-fold cross-validation (5 folds when every
    row trains); test rows give an honest estimate. Models are fitted in
    parallel and seeded, so a search repeats exactly; a model that cannot be
    fitted is listed with the reason.
  - *Report:* summary (roles, measure, best model with held-out and test
    error, models not fitted or not applicable), ranking table (held-out
    and test measures, training error, ◀ best), held-out error by model.
  - *Repeated and nested cross-validation* (More options): k-fold
    cross-validation repeated with fresh folds (seeds seed, seed + 1, …; up
    to 50 repeats), each model's mean error with a 95% t interval, best and
    worst repeat, and a forest plot; *nested* holds each outer fold out while
    the model tunes itself on the other rows only.
    A new search opens the best model's full report below it; ⋯ Options
    opens any ranked model's report.
  - *Verified:* on simulated data with a known model class, the true class
    wins (hinge sums by adaptive regression splines, a tanh boundary by the
    neural network); ranked rows match each model's own report.
  - Sample: *Polymer batches* (a search of tensile strength).
- **Model comparison** (Model ▸ Compare and optimize ▸ Compare models): compares models through the
  prediction columns they saved, on the rows where every model and the
  response are present.
  - *Measures* (by validation role when a column of roles is given; ◀ marks
    the best model in each): RMSE, MAE and R² for a continuous response;
    for a categorical one, each model's probability of one event class
    (default the last class) against the rest: misclassification at 0.5,
    log loss, Brier score and AUC.
  - *Plots* (on test rows when there are any, else validation rows, else all
    rows; each model a colour and marker shape, every point a data row so
    brushing links them): ROC curves with the chance diagonal, lift and
    cumulative gains by depth, and a calibration plot of observed event rate
    against mean predicted probability in tenths; actual by predicted and
    residual by predicted for a continuous response. Every plot exports as
    PNG, SVG, PDF and EPS.
  - Sample: *Loan applications* (the tree's, the forest's and the boosted
    trees' saved default probabilities compared on the test rows); *Pump
    sensors* (radial against linear support vector machines); *Fuel
    consumption* (two adaptive spline models against boosted trees); *Polymer batches*
    (a neural network against boosted trees).
- **Validation and fit measures** (predictive models): each row trains,
  validates (chooses the model's size) or tests (kept out of both). Roles
  come from a column (0/1/2 or Training/Validation/Test), from a seeded random
  draw (stratified by the response's classes or quartiles, or by whole groups
  of a column so related rows stay together), or k-fold cross-validation is
  used instead. Fit measures per role: RMSE, MAE and R² (continuous);
  misclassification rate, log loss, AUC (one class against the rest, averaged
  for three or more classes) and the confusion matrix (categorical).
  - *Verified:* AUC against direct counting of positive–negative pairs and
    the trapezoid area under the ROC curve; the pruning sequence of a small
    tree against hand computation; saved formulas reproduce every row's
    prediction, missing values included; forests reproduce exactly from
    their seed on any number of threads, and out-of-bag predictions average
    exactly the trees that left the row out.
- **Several responses** (Model ▸ Several responses): the same model (main
  effects, with interactions, or quadratic) fitted to each of several
  responses on shared factors, explored together.
  - *Terms selected stepwise for each response:* instead of every term, a
    separate stepwise search per response (forward, backward or mixed; by
    p-values, AIC or BIC; heredity rules) among the model form's terms
    (interactions and squares included) or candidates chosen in the
    stepwise dialog. Report: Term Selection (each response's selected
    effects, steps and criterion), the candidates, and a step history per
    response; a response with no term selected is predicted by its mean
    (t interval). The explorer, goals, best settings and simulation use the
    selected models.
  - *Linked Response Explorer:* one row of slice plots per response, plus a
    row for the overall desirability; moving a factor in any row moves it in
    all of them. Right-click saves every row as one figure.
  - *Goals (desirability, Derringer & Suich 1980):* per response maximize,
    minimize, hit a target or ignore, with lower and upper limits, shape
    exponents (separate above a target) and an importance; the overall
    desirability is the importance-weighted geometric mean, shown live with
    each response's prediction and desirability.
  - *Find best settings:* maximizes the overall desirability within the
    factor ranges by Nelder–Mead from a Latin hypercube of starts, every
    combination of categorical levels searched (up to 64); the top five
    distinct solutions in a table, each with a "Set to" button. The search
    (and the robust-settings search) runs in the background with progress
    and Cancel.
  - *Simulation:* each continuous factor fixed or varying (normal, uniform
    or triangular around its setting), normal noise on each response (or the
    model's RMSE), optional specification limits; simulated runs at the
    current settings give each response's mean, SD and defect rate, and the
    share of runs with any response out of specification, with 95% Wilson
    intervals and a histogram per response. It re-runs as settings change.
    *Find robust settings* moves the continuous factors to the lowest
    simulated defect rate (common random numbers); the simulated runs can be
    saved as a new table.
  - *Constraints on the factors:* linear limits such as
    `Temperature + 2*Time <= 230` and excluded combinations, in the factors'
    units (the design dialogs' syntax); best and robust settings keep to
    them, and the best-settings title counts them.
  - *Specification region:* a low and high per continuous factor (a box of
    operating settings, by default the current settings ± 5% of each range).
    At every corner (up to 8 varying factors, 256 corners) the probability
    that every response is within its limits, from the normal noise
    (∏ [Φ((U − ŷ)/σ) − Φ((L − ŷ)/σ)]) and from simulation with common random
    numbers and a Wilson interval; the worst corner is marked (Peterson 2004;
    del Castillo 2007). A contour plot of each specification limit over
    the first two varying factors shows the box with its corners, the worst
    marked.
  - Options menu opens each response's full linear model report.
  - Sample: *Coating formulation* (three factors, three responses, a
    central composite design, with a constraint and a specification region;
    a second report selects each response's terms stepwise).
  - *Verified:* desirability functions against hand-computed values;
    simulated defect rates against the analytic normal tail
    probabilities; uniform and triangular factor spreads against their
    theoretical standard deviations; region corner probabilities against
    normal tails and simulation; constrained optima of known problems.
- **Response Explorer** (all models): one slice plot per factor with its
  confidence band; drag a factor's setting line and every panel updates.
  The setting line has its own slate-grey colour, unlike the points,
  predictions, intervals and selection. On a categorical factor the chosen
  level's interval bar is drawn over the line in the same solid colour as
  the other bars, and its prediction is a diamond. The 3-D profiler's
  current-setting marker and saved figures use the same colours. One grip
  under the panels resizes them all together. Panels fill the pane's width
  and wrap onto further rows (forty factors give several full rows, never
  one row past the pane's edge); long factor names under a panel wrap.
- **3-D surface profiler:** rotatable fitted surface over two factors, with
  observed points.
- *Verified:* NIST StRD linear regression and ANOVA suites (log relative error
  ≥ 10, documented representation-limit exceptions); mixed models against an
  independent dense reference implementation and the Dyestuff data.

### Multivariate

Menu groups: Relationships, Reduce dimensions, Clusters, Groups, Text.

- **Correlations:** Pearson matrix with pairwise-complete or listwise rows;
  every pair's r, n, Fisher-z confidence interval and t-test p-value;
  heat map with the value printed in each cell (diverging ramp, so colour is
  never the only cue); optional Spearman's ρ with p-values, partial
  correlations (each pair given all other columns, listwise) and the
  covariance matrix.
- **Scatterplot matrix** (also in the Visualize menu): every pair of chosen continuous columns as a grid
  of linked graph-canvas panels, density ellipses off the diagonal and
  histograms on it; colour and marker by a grouping column; opens in the
  graph canvas, so layers can be changed and brushing is shared.
- **Outlier distances:** Mahalanobis, jackknifed Mahalanobis and Hotelling T²
  per row, with beta/F reference limits at a chosen α; distance-by-row plot
  with box selection and click brushing; table of rows above the limit; mean
  and covariance; save any of the three distances as columns.
- **Item analysis:** Cronbach's alpha (raw and standardized) with a Feldt
  confidence interval; per item mean, SD, item–total and item–rest
  correlations, alpha if deleted; reverse-scored items (low + high − x, with
  the scale's ends given or taken from the data); inter-item correlation heat
  map; save the total score.
- **Principal components:** standardized (correlation) or covariance based; eigenvalues, scree
  plot, loadings, score plot with variable loading lines; save PC scores.
- **Clustering:** k-means and hierarchical (single, complete, average, Ward)
  with dendrogram; cluster means and plots; save cluster numbers. k-means
  reports each cluster's average silhouette width and can compare numbers
  of clusters: the gap statistic (reference sets drawn over the data range
  or the principal-component box, seeded, Tibshirani's 1-SE rule) and the
  average silhouette for k = 1 … K, with plots and both suggested k.
  Starting centers for k-means typed in or read from an open table (one row
  per center), alone or beside the seeded starts, with a Starting Centers
  table saying which start won.
  *Verified:* R `cluster::silhouette` and `cluster::clusGap` (gap from
  given reference sets); R `kmeans(centers =, algorithm = "Lloyd")`.
  Hierarchical clustering can also use any distance of Data ▸ Reshape ▸
  Distance matrix (Gower takes text and ordinal columns and missing values)
  or a distance matrix stored as columns; the cluster plot then maps the
  rows by their first two principal coordinates.
  *Verified:* R `hclust` and SciPy `linkage` on Gower distances.
- **Correspondence analysis:** inertia table and symmetric map of a two-way
  table.
- **Multivariate analysis of variance (MANOVA):** two or more continuous
  responses on a linear model's effects (continuous and categorical
  predictors, interactions and powers, hierarchy kept as in the linear
  model dialog); per effect Wilks' Λ, Pillai's trace, Hotelling–Lawley trace
  and Roy's largest root with F approximations (exact, approximate or upper
  bound, labelled); Effect Pareto by a chosen statistic; univariate F-tests of
  each response; contrasts among a factor's levels (least-squares means,
  weights adding to zero) with estimates; canonical analysis of each effect
  (eigenvalues of E⁻¹H, canonical correlations, standardized coefficients);
  canonical plot of the rows for a categorical factor, marked by level with
  level means, linked to the data; residual (partial) correlations; Box's M
  test of equal covariance matrices when every predictor is categorical.
- **Factor analysis:** maximum-likelihood (with Heywood cases held at a
  bound and flagged) or principal-axis (iterated communalities; Heywood
  cases held at communality = variance, uniqueness 0) extraction
  from the correlation or covariance matrix; number of factors from the
  eigenvalues above 1 or set; varimax (Kaiser normalization) or promax
  (power 4, adjustable) rotation, with pattern and structure loadings and the
  factor correlations of an oblique solution; eigenvalue table and scree
  plot, unrotated and rotated loadings, communalities and uniquenesses,
  variance explained, chi-square test that the factors suffice (Bartlett
  correction), loading plot of factor 1 by factor 2; save regression or
  Bartlett factor scores.
- **Discriminant analysis:** linear (pooled covariance) or quadratic
  (per-class covariance) normal-theory classification with proportional or
  equal priors; validation roles of the predictive models (training,
  validation and test rows, or k-fold) with fit measures and confusion
  matrices by role and a list of misclassified rows; Fisher's canonical
  discriminant functions (eigenvalues, canonical correlations, Wilks' Λ
  tests, standardized and raw coefficients, structure correlations) and a
  canonical plot of the rows by class (colour and marker) with the class
  means; save posterior probabilities, the most likely class (usable in
  Compare models), the validation roles and canonical scores. Also listed
  under Model with the other classifiers.
- **Gaussian mixture clustering:** EM with six covariance structures
  (spherical, diagonal or full; equal or varying across components: EII,
  VII, EEI, VVI, EEE, VVV), several seeded starts (k-means or Ward
  hierarchical first start), optionally on standardized columns; BIC table
  and BIC-by-components plot (one line and marker shape per structure) for a
  chosen range of components, the smallest BIC chosen; log-likelihood, BIC,
  mixing proportions, means and covariance matrices in the columns' units; rows on the first two
  columns by most likely component with each component's 95% ellipse,
  brushable; save membership probabilities, most likely component and
  classification uncertainty.
- **Latent class analysis:** hidden classes behind several nominal or
  ordinal items (any number of levels each) under local independence,
  fitted by EM from several seeded random starts for each number of classes
  in a range, the smallest BIC chosen; blank answers skipped in the
  likelihood; optional Dirichlet smoothing. Model-selection table
  (log-likelihood, parameters, AIC, BIC, sample-size-adjusted BIC, entropy
  R², G², starts reaching the best fit) and an information-criteria plot;
  chosen model's fit with G² and Pearson X² over the response patterns;
  class sizes and item-response probabilities with standard errors
  (observed information, delta method); response-probability profile plot
  (one marker and stem per class at each level, a pane per item); average
  posterior probabilities by most likely class; save the most likely class
  and the posterior class probabilities.
- **Dimension reduction:** classical (Torgerson) and metric (SMACOF)
  multidimensional scaling, t-SNE (exact gradient up to 600 rows,
  Barnes–Hut beyond; perplexity, early exaggeration) and UMAP (neighbours,
  minimum distance; spectral start); from Euclidean distances between rows
  of chosen columns (optionally standardized) or from a distance matrix
  stored as columns; 1–3 dimensions, seeded and reproducible; fit summary
  with stress-1, KL divergence or eigenvalues and the trustworthiness of the
  map (up to 5000 rows); map of the rows, brushable, coloured and marked by an optional
  column; Shepard diagram for the scaling methods; save the coordinates as
  columns.
- **Principal coordinates** (Reduce dimensions): classical scaling of any
  distance between rows (Euclidean, Manhattan, Gower, Jaccard, Bray–Curtis,
  Hamming, simple matching; numeric columns optionally standardized) or of a
  distance matrix stored as columns; every eigenvalue including negative
  ones, with relative and cumulative shares and the broken-stick
  expectation; Lingoes or Cailliez correction for negative eigenvalues;
  ordination plot of the first two axes, brushable, coloured and marked by
  an optional column; correlations of the numeric columns with the axes;
  save up to three coordinates. Samples: Shrub traits, Town distances.
  *Verified:* R `cmdscale` and `ape::pcoa`.
- **Text exploration** (Text group): each non-empty cell of a text column
  is a document (excluded rows left out). Words split at Unicode word
  boundaries, lower-cased, English stop words and extra words of your own
  left out, optional Porter stems (labelled by their commonest word), a
  shortest length, numbers dropped or kept, terms kept by the number of
  documents they appear in and a cap on the vocabulary. Summary of words,
  terms and settings; term table (count, documents, % of documents, weight
  total); word-frequency bar chart whose bars select the documents
  containing each term; word cloud (type area proportional to the count,
  spiral packing, no overlaps; click a word to select its documents, words
  of selected documents underlined; exported like any plot); phrases of 2–6
  words that do not cross punctuation or start or end with a stop word;
  semantic dimensions by latent semantic analysis (truncated SVD of the
  count, binary, log, TF-IDF or log TF-IDF matrix with unit-length rows;
  singular values and shares, highest and lowest loading terms, a document
  map with the most prominent terms); document clusters by k-means on the
  documents' directions, with sizes and characteristic terms, shown on the
  map by colour and marker; save the semantic dimensions and the cluster.
- **Topic model** (Text group): latent Dirichlet allocation fitted by
  collapsed Gibbs sampling (2–50 topics; α = 50 ÷ topics by default, β =
  0.1; sweeps, burn-in and seed), estimates averaged over samples after the
  burn-in; summary with log-likelihood and perplexity; top terms of each
  topic with their probabilities and share of terms; documents by most
  likely topic (bars select the documents); the sampler's log-likelihood by
  sweep; the most representative documents of each topic; save each
  document's topic proportions and its most likely topic (none for a
  document with no kept term, counted in the summary).
- **Sentiment scores** (Text group): a score from −1 to 1 for each document
  from the bundled sentiment lexicon (about 7,500 words and emoticons rated
  −4 to +4; Hutto & Gilbert's VADER lexicon, MIT licence), sentiment words
  within three words after a negation reversed and damped, entries of your
  own added or replacing the lexicon's; summary with positive, neutral and
  negative shares (neutral band adjustable); score histogram (bars select
  documents); the words driving the scores with their total contribution;
  the most positive and most negative documents; save the score, the sum of
  valences, the category and the counts of positive and negative words.
- **Functional data** (Curves heading): curves in long form (curve
  identifier, time, value; uneven times and missing readings allowed)
  smoothed by B-splines (order 2–6) or Fourier series, with a
  roughness penalty (second derivative, or harmonic acceleration for
  Fourier) chosen by GCV, fixed, or none (least squares in the basis);
  landmark registration on each curve's maximum or minimum in a window
  (monotone piecewise-cubic warps) and continuous registration to the mean
  curve (Ramsay–Li minimum-eigenvalue criterion, smooth monotone warps);
  functional principal components (eigenvalues, eigenfunctions, scores,
  effect plots of the mean ± 2 SD of each score, reconstruction and its
  error per curve); component scores modelled on curve-level factors
  (multivariate regression with Wilks' Λ, p per component, Effect Pareto)
  with a Curve Explorer and 3-D profiler of the predicted curve and its
  confidence limits as the factors change; save scores, smoothed values
  and registered times. Sample: Exotherm profiles.

### Design

- **Factorial:** 2-level and 3-level full factorials; full factorials with a
  different number of levels per factor (mixed levels, evenly spaced from
  each factor's lowest to highest setting); fractional factorials with
  resolution shown.
- **Screening:** Plackett–Burman; definitive screening designs.
  *Definitive screening options:* extra runs (added in pairs from a larger
  conference matrix whose extra columns are left out; Jones & Nachtsheim
  2013) and the total number of center runs (default 1). *Compare run
  sizes* tabulates nearby choices: runs, error degrees of freedom after the
  main effects and after the main and quadratic effects, main-effect
  D-efficiency, the largest |r| among quadratic effects and between
  two-factor interactions, and the mean standard error of a quadratic
  effect (σ units). Script: `definitive_screening_design(#{ … })`,
  `compare_definitive_screening(#{ … })`.
- **Screening with categorical factors** (Design ▸ Screening): two-level
  continuous factors together with categorical factors of 2 to 12 levels,
  for a main-effects (or main effects and two-factor interactions) model,
  built by coordinate exchange maximizing det(XᵀX) with orthonormal
  (normalized Helmert) contrasts, so a design that balances every pair of
  factors (an orthogonal array) scores 100% D-efficiency. Default runs:
  terms + 4, rounded up to a multiple of the level counts' least common
  multiple when that costs at most half again. Categorical factors come out
  as nominal text columns L1, L2, …; the notes give each level's run
  count, the D-efficiency and ln det. Script: `screening_design(#{ … })`.
- **Response surface:** central composite (rotatable, spherical,
  face-centered or custom α) and Box–Behnken. A rotatable design's default
  center runs give uniform precision (Box & Hunter 1957) for its factorial
  portion, computed for every portion up to 11 factors.
- **Optimal:** D- and I-optimal designs by coordinate exchange.
  *Constraints:* linear inequality constraints on the factors and
  disallowed combinations (`exclude Temp > 180 and Time > 25`), typed in the
  factors' units one per line; every run satisfies them, they are listed in
  the design's notes, and an I-optimal design's average prediction variance
  is taken over the constrained region (estimated from 20 000 quasi-random
  points). The same constraints limit the best settings of a several-
  responses report.
- **Split-plot designs** (Design ▸ Optimal ▸ Split-plot (hard-to-change
  factors)…, or the D-optimal dialog's per-factor **Changes** choice: easy,
  hard, very hard): D-optimal split-plot and split-split-plot designs by
  candidate-set-free coordinate exchange (Goos & Vandebroek 2003; Jones &
  Goos 2007, 2009), maximizing det(XᵀV⁻¹X) for the given numbers of whole
  plots and subplots and a prior variance ratio η (whole plot ÷ run, default
  1). Hard factors stay fixed within whole plots (very hard within whole
  plots and hard within subplots); the table gets nominal Whole Plot (and
  Subplot) columns and a run order randomized within those restrictions;
  the notes give the D-efficiency, ln det(XᵀV⁻¹X), the average and largest
  prediction variance and the whole-plot error degrees of freedom. The new
  table opens with the design declared (whole-plot columns and model
  recorded), Model ▸ Generalized, nonlinear and mixed ▸ Mixed model filled in for it (the design's model with
  random intercepts for the plots, REML, Satterthwaite F tests, so
  whole-plot factors are tested against whole-plot error), and a project
  script "Fit split-plot model". Script: `split_plot_design(#{ … })`.
- **Space filling** (computer experiments): maximin Latin hypercube
  (φ₅₀ criterion minimized by simulated annealing; Morris & Mitchell 1995),
  maximin distance (point exchange over a dense candidate set, then
  continuous refinement), minimax distance (clustering; Mak & Joseph 2018)
  and uniform designs (centered L2 discrepancy minimized by threshold
  accepting; Fang et al. 2000). Runs and seed; factors keep their low/high
  ranges; no center points; the preview gives each design's minimum
  distance, φ₅₀, centered L2 discrepancy and fill distance. Sample: borehole
  water flow (Worley 1987) on a 40-run maximin Latin hypercube with a
  surrogate linear model.
- **Mixture:** simplex lattice and simplex centroid; extreme-vertices
  designs for a region with lower and upper bounds per component (McLean &
  Anderson 1966), with optional edge and face centroids, the overall
  centroid and axial check blends.
- **Robust design (orthogonal arrays):** control factors in a standard
  orthogonal array (L4, L8, L9, L12, L16, L18, L27) crossed with noise
  factors in an outer array, or repeated runs; the layout opens as a table
  with one response column per outer-array run.
- **Signal-to-noise analysis** (with a table open): smaller-the-better,
  larger-the-better and nominal-the-best (mean²/variance or variance only)
  ratios per run; response tables of the ratio and of the mean with deltas
  and ranks, main-effects plots, the best setting of each factor and the
  additive-model prediction there (Phadke 1989). *Options:* ratio edited in
  place.
- **Declare table as design** (with a table open): choose existing columns
  as factors (numeric with optional low/high settings, or categorical with
  two levels coded −1/+1) and numeric columns as responses;
  reports levels and out-of-range runs per factor, distinct and repeated
  settings (pure-error df), correlations among the coded factors, whether
  the design is orthogonal, and which models (main effects, two-factor
  interactions, quadratic) it can estimate, with error df and D-efficiency.
- **Augment design** (with a table open): add runs to the design in the
  active table, keeping the runs made — full fold-over or fold-over on one
  factor (two-level text factors swap levels), center runs, axial runs at
  ±α with center runs (a factorial becomes a central composite), or
  D-optimal runs for a (larger) model with the existing runs fixed, within
  optional constraints. Notes give the aliases a fold-over removes and the
  D-efficiency before and after; the result opens as a new table with the
  new runs in actual units (in random order with a seed) and a nominal
  Block column (1 original, 2 added).
  *New whole plots* (split-plot designs): choose the whole-plot column, how
  many whole plots to add, the runs in each and η; factors constant within
  every existing whole plot are the hard-to-change ones and stay fixed
  within each new whole plot, and the new settings maximize det(XᵀV⁻¹X) of
  all runs (Goos & Jones 2011, ch. 10). The notes give the D-efficiency
  before and after and the whole-plot error degrees of freedom; the new
  whole plots are numbered after the existing ones and run in random order,
  runs randomized within each. Script: `t.augment_whole_plots(#{ … })`.
- **Simulate responses** (with a table open): made-up responses for the
  design in the active table from random true coefficients under effect
  sparsity, hierarchy and heredity (Chipman, Hamada & Wu 1997): main effects
  active with probability p; a higher-order term with p₁₁, p₀₁ or p₀₀ when
  all, some or none of its parent factors are active (presets Strong, Weak,
  None); active coefficients N(0, τ²) in coded units, inactive ones zero
  (or small), normal noise. Up to 1000 responses at once; they are added to
  the table as columns in one undoable edit, and a table of the true
  coefficients (with each response's active terms) joins the project.
  Script: `t.simulate_responses(#{ … })`.
- **Evaluate design** (with a table open), before any responses are
  collected: for chosen factor columns and a model (main effects,
  interactions, full quadratic or a typed formula), the power of the
  two-sided test of each term for an anticipated coefficient in units of σ
  (common or per term) at a chosen α, with relative standard errors and
  variance inflation factors; the relative prediction variance profile along
  each factor, its largest and average value over the cube (with every
  point tied for the largest listed), and the
  fraction-of-design-space curve with quantiles (Zahran, Anderson-Cook &
  Myers 2003); the alias matrix for terms left out (default: the two-factor
  interactions not in the model, or the three-factor ones; or typed); a
  heat map of absolute correlations among model and alias terms; D, A, G
  efficiencies and the I criterion. A column with two levels splits the
  rows into two designs compared side by side, with relative D, A, G and I
  efficiencies, overall and per run. *Region constraints* (linear limits
  and disallowed combinations in actual units, as for optimal designs) make
  the largest and average variance and the fraction of design space refer
  to the constrained region, as the report states; a D- or I-optimal
  design created with constraints opens with this evaluation set up.
  *Options:* model, alias terms, coefficient, α, constraints and factor
  settings edited in place.
- **Factorial analysis** (with a table open; Design ▸ This table): two-level
  factor columns (numeric with optional low/high settings, or categorical
  with two levels) and one response; model of every estimable interaction
  (aliased terms of a fraction left out and listed), interactions up to an
  order, or a formula. Effects (2 × coded coefficient) fitted at the coded
  settings actually run, with a note when runs missed their targets;
  t tests when there are error df, otherwise Lenth's (1989) pseudo standard
  error with margin of error and simultaneous margin of error; Effect
  Pareto; normal and half-normal plots of effects (Daniel 1959) with term
  labels, the line of inert effects and ME/SME marks, active effects by
  marker shape and colour; main-effects plot (one pane per factor),
  interaction plots of each pair (one line per level of the second factor)
  and a cube (or square) plot of corner means, of the data or the fitted
  model. Dispersion effects: ln s per setting with its own effects and
  normal plot for replicated designs (Box & Meyer 1986); Bergman–Hynén
  (1997) F tests and Box–Meyer ln ratios for unreplicated ones. Binary
  (logistic) and count (Poisson) responses through the GLM, effects on the
  link scale with Wald z tests, odds or rate ratios; a saturated Poisson
  model is fitted exactly and judged by Lenth's method too. *Options:*
  terms, response type, α and data means or model predictions edited in
  place. Samples: Filtration rate (Montgomery), Coating thickness.
- **Propose next runs** (with a table open; Design ▸ This table):
  sequential optimization of an experiment from the runs made so far. One
  Gaussian process per response (Matérn 5/2 or squared exponential, nugget
  estimated or fixed) is fitted to the runs with every response measured;
  rows with the factors set but a response missing are runs in progress,
  which the proposals avoid.
  - *Goals:* maximize, minimize or match a target; several responses
    through the overall desirability (limits from the data or set, with
    importances).
  - *Factors:* continuous between the data's range or set bounds,
    categorical by level; linear constraints and disallowed combinations in
    the factors' units, as for optimal designs; an optional round column.
  - *Criterion:* expected improvement (closed form; for a target, the
    improvement in distance from it; for several responses, Monte Carlo
    expected improvement in desirability with common draws) or an upper
    confidence bound with κ standard errors. Batches by the constant-liar
    heuristic; candidates from a Latin hypercube with rejection, refined by
    bounded Nelder–Mead and a sweep of each categorical factor's levels.
  - *Report:* summary, each response's model (length scales, noise SD,
    leave-one-out RMSE), the best run so far, the proposed runs with
    predictions, standard errors and criterion values, a progress chart of
    each run and the best so far by round (or run), and a stop rule (the
    best run reaches a set value, or the largest expected improvement falls
    below a fraction of the observed range).
  - *Options:* batch size, criterion and stop rule edited in place; *Add
    proposed runs to the table* appends them as new rows with the next
    round number (undoable).
  - *Verified:* expected improvement against numerical integration; the
    Branin and Hartmann 3 test functions reach their optima (see
    `docs/validation.md`).
  - Sample: *Reaction yield (simulated)* (yield and impurity as formula
    columns standing in for the reaction, under a heat-budget constraint;
    round 2 follows the first report's proposals).
- **Gauge study worksheet:** a randomized run sheet for a crossed or nested
  gauge study (parts × operators × replicates; standard order, fully random
  or random within each replicate, with a seed) opened as a new table with
  an empty measurement column. Also under Quality.
- Live preview as settings change; center points; randomized run order with a
  seed; the design opens as a new data table ready for responses.

### Quality

Menu groups: Control charts, Process capability, Measurement systems,
Acceptance sampling, Problem-solving tools.

- **Control charts:** X̄ and R, X̄ and S, individuals and moving range, built
  from column roles chosen in the dialog (or dragged onto it from the variables list): measurement,
  subgroup ID (subgroups of varying size, with limits that step with the
  size), phase (each phase gets its own center line and limits, run rules
  restart, and the chart separates phases with a solid rule, shades every
  other phase and names each in a label along the top, on screen and in
  exports) and point label (shown
  on hover and in the flagged-point table). Eight run rules (Nelson) with
  flagged points labelled by rule number; excluded rows leave the limits.
  *Options:* chart type and subgroup size switched in place, the run rules
  applied to each chart, dispersion chart, 1σ/2σ zone lines, table of
  flagged points, a run chart of every value (subgroup medians or means
  joined, center at the median or mean), and "Save limits as data table"
  (center, limits, process center and σ per phase). Individuals, X̄–R and
  X̄–S charts can put the limits at kσ, take moving ranges over w values
  (σ̂ = M̄R/d₂(w)), and set the limits from standard (historical) values
  typed in or read from a saved limits table; any chart can show only its
  last N subgroups, with limits from all of them or from those N.
  - **Moving-average chart:** averages of the last *w* points (span set in
    the dialog or options, default 5) of individual values or subgroup
    means, with limits that widen over the first points of each phase and
    follow varying subgroup sizes; rule 1 only (the averages overlap).
  - **Three-way (between/within) charts:** subgroup means charted as
    individual values against their own moving range, the moving-range
    chart of the means, and a within-subgroup range or SD chart, for
    processes whose subgroup means vary more than the within-subgroup
    spread allows (Wheeler 1995).
  - **Zone chart:** each point scored 1, 2, 4 or 8 by its σ zone, scores
    added while points stay on one side of the center line, a signal at a
    cumulative score of 8 (Jaehn 1987); the score is printed above each
    point and listed with the flagged points.
  - **Short-run Z and moving-range chart:** a part-number column (any
    type); each value standardized by its own part's mean and σ (from the
    moving ranges of consecutive values of that part, per phase), so
    several part numbers share one chart; a Part Estimates table
    (Griffith 1996).
- **Count and rare-event charts:** p, np, c and u charts; Laney p′ and u′
  charts, whose limits are widened by the between-subgroup variation σ_z of
  the standardized values for large overdispersed subgroups (Laney 2002); g
  chart of the units between rare events (geometric, ḡ ± 3√(ḡ(ḡ+1));
  Benneyan 2001); t chart of the times between events, charted on the scale
  t^(1/3.6) and drawn on the original scale (Nelson 1994). u and u′ chart
  sizes are inspection units and may be fractional. An optional phase
  column gives each phase its own limits; run rules can be applied (on the
  standardized or transformed scale). *Options:* chart type and run rules
  switched in place.
- **EWMA and CUSUM charts:** target and σ given or estimated; signals table.
- **Multivariate control charts:** Hotelling T² of individual observations
  or subgroups (by an ID column or consecutive runs), the generalized
  variance |S| chart (Alt 1985) and the MEWMA chart (Lowry et al. 1992) of
  two or more correlated measurements. The first *m* points can be the
  reference sample: its points get beta-distributed (individuals) or F
  limits, and later points get the F limits for new observations. MEWMA
  limit given or found from an in-control average run length (up to 2000). Upper limit
  only; points outside it are drawn as a distinct shape and listed with
  each variable's contribution (T² minus T² without that variable) in a
  table and a chart. Points link to their rows for brushing.
- **Principal-components control chart:** a principal-components model
  (correlations or covariances) of a reference period, with the number of
  components set or chosen by element-wise cross-validation (smallest
  PRESS); T² on the retained scores with scaled-beta and F limits, and the
  squared prediction error (SPE, Q) with the Jackson–Mudholkar or scaled χ²
  limit; points above either limit listed with their largest contributor;
  T² and SPE contribution tables and plots; signalling rows against the
  reference mean in a parallel-coordinates plot; a likelihood-ratio
  change-point estimate of the mean with a permutation p-value; reference
  means and loadings. Brushable. *Options:* reference period, model,
  components and limits changed in place.
- **Environmental monitoring limits:** alert and action levels for colony
  counts (Poisson, negative binomial, zero-inflated Poisson and negative
  binomial), positive samples out of samples taken (binomial,
  beta-binomial) or continuous readings (fourteen families), fitted by
  maximum likelihood with the best family by AIC (or one chosen); levels at
  quantiles (0.975 / 0.9985), at the mean + 2/3 SD, typed in per group or
  read from columns; set for all locations, each location or each level of
  a column (a missing value as its own level); each location charted in time
  order against its levels with numbered early-warning rules (action and
  alert excursions, *n* alerts in *m* readings, a run of increases); summary
  and excursion tables by location; charts for all locations or only those
  with signals. Brushable.
- **Analysis of means:** each group's mean, proportion or Poisson rate
  against decision limits around the overall value (Ott 1967), with exact
  critical values from the equicorrelated multivariate t for equal or
  unequal group sizes (Nelson 1982); groups by a column, or each row its
  own group for counts. Two-way layouts (balanced, means): main-effect
  charts for both factors and an interaction chart when cells are
  replicated. Groups outside the limits are drawn as a distinct shape and
  listed; points link to their rows.
- **Process capability:** Cp, Cpk, Cpl, Cpu (within), Pp, Ppk, Ppl, Ppu
  (overall), Cpm; confidence intervals (within intervals with the degrees of
  freedom of the σ estimator); observed and expected nonconforming
  rates; histogram with specification limits and normal curve. Non-normal
  processes: a fitted distribution (any of the 14 families, the folded
  normal for deviations from zero such as runout or flatness, or the best
  of the 14 by AIC), a Johnson transformation or the sample's own percentiles give
  percentile-based Pp, Ppl, Ppu, Ppk (ISO 22514-2 / Clements), an
  equivalent Ppk from the expected nonconforming rate, expected rates under
  the fit, the fitted density over the histogram, a quantile plot, and the
  normal-theory indices for comparison. Or a Box–Cox power first.
  Bootstrap percentile intervals for the percentile-based indices (number
  of resamples and seed chosen; the model is refitted to every resample).
  By group of a column: a table of every group's N, mean, SD, Cp, Cpk, Pp,
  Ppk and % out of specification, and a Ppk by group chart with reference
  lines at 1 and 1.33 (sorted by label, ascending or descending). Optional
  probability plot with the specification limits; save an
  in-specification indicator (formula column, 1/0).
- **Capability summary page** (Quality ▸ Process capability ▸ Capability summary page…, or the
  "Summary page layout" option of a capability report): the indices and
  process summary, then the location and dispersion control charts from
  the chosen within-σ subgrouping, the last 25 subgroups (or values) against
  the specification limits, the histogram and a probability plot for the
  chosen model, on one page.
- **Between/within capability:** capability of batches or parallel streams
  given by a subgroup column (or consecutive rows of a fixed size): within
  σ (pooled SD or average range), between σ (moving range of subgroup means,
  or one-way variance components), between/within σ and overall σ; Cp/Cpk
  within, Cp/Cpk between/within and Pp/Ppk overall with intervals; variance
  components table; expected and observed nonconforming rates; values by
  subgroup with the subgroup means and limits; histogram. *Options:* limits
  and σ estimators edited in place.
- **Attribute capability:** binomial (percent defective and PPM with the
  exact Clopper–Pearson interval, process Z with its interval) or Poisson
  (defects per unit with Garwood's exact interval), from a count column and
  a size column or fixed size; the p, u or c chart as a stability check;
  cumulative estimate over the samples; rate against sample size; table of
  samples. *Options:* model and confidence level edited in place.
- **Acceptance sampling plan:** single and double attribute plans found
  from the producer's and consumer's risk points under a binomial,
  hypergeometric (lot size) or Poisson model; k-method variables plans with
  σ known or unknown (exact noncentral-t OC curve); OC, AOQ (with AOQL), ATI
  and, for double plans, ASN curves; comparison of entered single, double
  and variables plans. Plans are computed from the risks, not taken from
  published tables. *Options:* every setting edited in place.
- **Gauge R&R:** three study types. *Crossed:* ANOVA method (parts ×
  operators with interaction). *Nested:* destructive tests, parts within
  operators (operator, part(operator), repeatability ANOVA; parts may be
  numbered within each operator). *Expanded:* extra factor columns, each
  random or fixed and crossed or nested within parts or operators, parts
  optionally nested within operators, two-factor interactions, unbalanced
  data and missing cells, fitted by REML; variance components with standard
  errors and Satterthwaite intervals, gauge R&R totals (with intervals)
  from the random components (a random factor nested within parts, such as
  a location on the part, is within-part product variation: listed under
  part-to-part and counted with it, not in gauge R&R), F tests of fixed
  factors (with a note when missing cells leave only some of a term's
  effects testable). All report
  %contribution, %study variation, %tolerance and the number of distinct
  categories. Gauge run chart: each part's measurements in run order (an
  optional run-order column) by operator. *Options:* ANOVA table,
  measurements by part and by operator, the run chart, pooling the
  interaction when non-significant (crossed), interactions (expanded).
- **Gauge study worksheet:** see Design; the same dialog.
- **Bias and linearity:** bias of each reference part with a t test, the
  regression of individual biases on the reference value with its
  confidence band, linearity and %linearity, average bias and %bias
  against a process variation you enter (AIAG MSA method). *Options:*
  confidence level and process variation edited in place.
- **Gauge repeatability (Cg, Cgk):** repeated measurements of one master
  part: Cg, Cgk (K = 20%, 6s by default; both editable), %repeatability,
  bias with a t test, and a run chart with the reference and limits
  (Dietrich & Schulze). Optional hysteresis (mean difference between two
  directions of approach, Welch t test and interval), drift (least-squares
  slope over time or run order, with test, interval and total change) and a
  choice of summary statistics (N, mean, SD, SE, min, median, max, range,
  6 SD, CV).
- **Intraclass correlation:** the six Shrout & Fleiss (1979) forms with F
  intervals; the share of variance due to parts, Wheeler's monitor class
  (first to fourth), attenuation of process signals, the probable error and
  the effective measurement increment (Wheeler & Lyday). *Options:*
  confidence level and measurement increment.
- **Attribute agreement:** appraisers rating parts into categories (one row
  per rating: part, appraiser, rating, optional trial and standard
  columns; categories from the rows used, so excluded rows add none).
  Within each appraiser over repeat trials, each appraiser against the
  standard, between appraisers and all appraisers against the standard:
  percent of parts matched with exact Clopper–Pearson intervals, parts
  consistently misrated and parts with mixed ratings; Fleiss' (1971) kappa
  overall and per category with null standard errors and z tests; Cohen's
  (1960) kappa against the standard (every trial a pair) and for every pair
  of appraisers, with Fleiss–Cohen–Everitt standard errors and intervals;
  the counts of ratings by standard category; an agreement plot of percent
  matched with intervals per appraiser (within appraiser and against the
  standard, each with its own colour and marker). For ordered categories:
  linear and quadratic weighted kappas, Kendall's coefficient of concordance
  W (ties corrected, chi-square test) and Kendall's τ_b with the standard.
  *Options:* ordered categories and their order, confidence level.
- **Attribute gauge bias and repeatability:** a go/no-go gauge checked
  repeatedly at known reference values near a limit (counts per row, or one
  row per check with the result meaning accepted): adjusted probabilities of
  acceptance, the fitted normal gauge performance curve, bias, repeatability
  and the bias t test (AIAG MSA analytic method), with notes where the study
  departs from the recommended design. *Options:* the limit.
- **Pareto chart:** categories of a column ranked by the number of rows or
  by the sum of a frequency column, with the cumulative-percentage line
  (each point labelled), a table of counts, percentages and cumulative
  percentages, and a summary of the "vital few" that make up 80%. A grouping
  column gives side-by-side charts, each ranked on its own (Juran). Each bar
  carries its rows: clicking or box-selecting bars selects them, and
  selected rows show as a highlighted part of each bar. *Options:* pool
  categories below a chosen share into an "Other" bar (drawn lighter and
  last), bar heights as counts or as percentages of the total.
- **Cause-and-effect diagram:** a fishbone diagram from one to three columns
  (main branches, causes, sub-causes; each row one path, repeated paths
  merged) with the effect at its head (Ishikawa), and an outline table with
  the rows behind each cause. Clicking a branch, cause or sub-cause selects
  its rows; saved as PNG, SVG, PDF or EPS like any plot.
- **Multi-vari chart:** a response against one to four nested or crossed
  factors (outermost first): individual values at each cell (by default
  spread in row order within the cell and joined, a short run chart per
  cell; or stacked on one vertical), each factor's
  level means marked in its own colour and shape and joined within each
  level of the factor above, the outermost factor's levels as panes; a
  variation-by-factor table (spread of each factor's means within the factor
  above, within-cell range and pooled standard deviation; Seder's families of
  variation); a ranges view charting the range within each cell against
  3-sigma limits (cells beyond the upper limit flagged). Values and ranges
  are linked to their rows. *Options:* individual values, replicates in
  order or stacked, ranges view, cell summary table. Exported figures keep
  the pane headings inside the frame. Also a graph-canvas chart form.

### Reliability

Menu groups: Life data, Life data with predictors, Field and repair data,
Planning.

- **Survival curves** (Reliability ▸ Life data ▸ Survival curves…): Kaplan–Meier curves
  with censoring and confidence bands (plain, log or log-log scale),
  product-limit table, log-rank test across groups and Peto's log-rank test
  for trend across ordered groups (numeric labels as scores, else 1 … k);
  a number-at-risk table under the curves aligned with the time ticks
  (optionally with censored counts per interval) and as a report table;
  quick Weibull and lognormal maximum-likelihood fits with AIC/BIC
  comparison. *Verified:* trend test against R `survival::survdiff`
  (covariance), numbers at risk against `summary(survfit, times)`.
- *Verified:* published Kaplan–Meier and maximum-likelihood results.
- **Life distributions** (Reliability ▸ Life data ▸ Life distributions…): maximum
  likelihood with exact, right-, left- and interval-censored times (a time
  and censor column, or start and end columns; frequency and group columns)
  for exponential, Weibull, lognormal, log-logistic, gamma, normal, logistic,
  smallest and largest extreme value, and threshold Weibull, lognormal,
  log-logistic, exponential and gamma; model comparison (log-likelihood,
  AIC, BIC, censoring-adjusted Anderson–Darling), likelihood-ratio tests of
  nested forms; Turnbull's nonparametric estimate (Kaplan–Meier for
  right-censored data); for the chosen or best family a probability plot
  with a percentage axis and confidence limits, parameter estimates,
  percentiles and failure probabilities with Wald and likelihood-ratio
  intervals, survival and hazard plots; Weibull with a known shape for few
  or no failures (Nelson 1985). Samples: seal inspections, bearing
  endurance test. *Verified:* independent SciPy implementation.
- **Life–stress models** (Reliability ▸ Life data with predictors ▸ Life–stress models…): accelerated
  life tests with a Weibull, lognormal, log-logistic or exponential life
  whose log-life location depends on one or two stresses through Arrhenius
  (°C or K; activation energy in eV), Eyring, inverse-power or exponential
  relationships (two stresses give Peck or, with their interaction, the
  generalized Eyring model); constant scale, or ln σ linear in the stresses
  with a likelihood-ratio test of a constant shape; right, left and interval
  censoring with frequencies; parameter estimates with Wald and
  likelihood-ratio limits, activation energy or power exponent, acceleration
  factors relative to use conditions, percentiles and failure probabilities
  at use, a life–stress plot with percentile lines, a probability plot per
  test level with the fitted lines, and likelihood-ratio tests of equal
  scales, of the relationship and of individual fits per level. Sample:
  Device-A accelerated life test. *Verified:* independent SciPy
  implementation, lifelines AFT fitters, Meeker & Escobar's and Nelson's
  published fits.
- **Fatigue (stress–life) curves** (Reliability ▸ Life data with predictors ▸ Fatigue (stress–life)
  curves…): cycles to failure against stress amplitude, with run-outs
  (specimens stopped unbroken) right-censored and optional frequencies;
  Basquin (ln N linear in ln S), semi-log, quadratic log–log or
  endurance-limit (ln N = β₀ + β₁ ln(S − E), E by profile likelihood with a
  likelihood-ratio interval) curves with lognormal, Weibull or log-logistic
  scatter fitted by maximum likelihood, optionally with ln σ linear in
  ln S. Report: specimens, failures and run-outs per level; fit statistics;
  coefficients with Wald and likelihood-ratio limits and Basquin's
  S = A·N^b; fatigue strength at chosen lives; life quantiles at chosen
  stresses; S–N plot (log axes) with quantile curves such as B10 and the
  median and a lower confidence bound; standardized residuals against
  stress; probability plot of the residuals of all levels (run-outs as
  censored). Sample: Steel fatigue. *Verified:* an independent SciPy
  maximum-likelihood implementation and lifelines AFT fitters.
- **Degradation** (Reliability ▸ Life data with predictors ▸ Degradation…): repeated measurements per
  unit with linear paths on log or square-root scales, asymptotic or power
  paths; pseudo failure times (units that never reach the threshold are
  censored) fitted by a life distribution, or by a life–stress model with a
  stress column; or random unit intercepts and slopes (REML) with the
  implied time-to-threshold distribution and seeded bootstrap bands;
  destructive degradation (one measurement per unit) as a regression of the
  transformed response with an Arrhenius or other stress on the rate (the
  activation energy of the rate). Path plot with the threshold, pseudo
  failure table, life fit and probability plot, percentiles and failure
  probabilities. Samples: laser degradation, adhesive bond strength.
  *Verified:* NumPy/SciPy, statsmodels MixedLM, Meeker & Escobar's laser
  data.
- **Proportional hazards** (Reliability ▸ Life data with predictors ▸ Proportional hazards…): Cox
  partial-likelihood regression with Efron (default) or Breslow ties and
  optional strata; continuous and categorical predictors with interactions
  and powers (hierarchy kept); model summary with likelihood-ratio, Wald and
  score tests, Effect Pareto and likelihood-ratio effect tests, coefficients
  and hazard ratios with Wald and profile-likelihood limits; Grambsch–Therneau
  test of proportional hazards per coefficient and globally (Kaplan–Meier,
  rank, identity or log time) with scaled Schoenfeld residual plots;
  Breslow baseline survival, predicted survival curves by a predictor's
  levels or percentiles with pointwise bands and a table at chosen times,
  deviance residuals; Response Explorer (hazard ratio or survival at a
  time); saves linear predictor, hazard ratio, survival, martingale and
  deviance residuals. Sample: leukemia with covariates. *Verified:*
  statsmodels `PHReg`, lifelines `CoxPHFitter`, direct formulas.
- **Parametric survival regression** (Reliability ▸ Life data with predictors ▸ Parametric survival
  regression…): accelerated failure time models (Weibull, lognormal,
  log-logistic, exponential) with exact, right-, left- and interval-censored
  times and frequencies; predictors with interactions and powers; model
  summary, comparison of the four distributions, Effect Pareto and
  likelihood-ratio effect tests, estimates with observed-information
  standard errors, Wald and profile limits, time ratios, predicted quantiles
  and failure probabilities with limits, fitted survival over Turnbull
  estimates, Cox–Snell residual check; Response Explorer for a predicted
  percentile; saves the predicted percentile and Cox–Snell residuals.
  Sample: capacitor life test. *Verified:* lifelines AFT fitters and an
  independent SciPy implementation.
- **Reliability growth** (Reliability ▸ Field and repair data ▸ Reliability growth…): Crow–AMSAA
  power-law process from cumulative failure times, time- or
  failure-terminated (an optional event column marks failures; the test end
  is the last time or a given value), with the unbiased shape estimate
  (default) or the maximum-likelihood one and exact chi-square limits for
  the shape; separate fits per phase (each phase starts where the previous
  one ended); estimates table (shape, scale, current intensity and MTBF with
  limits), cumulative failures against the fitted mean, intensity and MTBF
  plots with confidence bands and a line per phase, and the Cramér–von Mises
  goodness-of-fit test (simulated p-value). *Verified:* MIL-HDBK-189 and
  Crow (1974) formulas, independent computations.
- **Repairable systems** (Reliability ▸ Field and repair data ▸ Repairable systems…): Nelson's mean
  cumulative function from repair ages of several systems with their end of
  observation, robust (Lawless–Nadeau) or Poisson variance, normal or log
  limits; MCF plot and table; for two groups, the difference of their MCFs
  with limits; homogeneous Poisson process and power-law (multi-system
  maximum likelihood) fits with a likelihood-ratio test of a constant rate;
  Laplace and MIL-HDBK-189 trend tests per group. Sample: pump repairs.
- **Competing risks** (Reliability ▸ Life data ▸ Competing risks…): units that fail from
  one of several causes or are still running (one cause column with a value
  meaning censored; optional group and frequency columns): Aalen–Johansen
  cumulative incidence per cause with delta-method standard errors and
  log(−log) limits, overlaid or stacked, with an all-causes curve; Gray's
  test of equal incidence across groups for each cause; Fine–Gray
  subdistribution hazards regression on continuous or nominal covariates
  (robust standard errors, hazard ratios with limits, Wald and
  likelihood-ratio tests, predicted incidence at chosen settings); a
  parametric life distribution per failure mode (other modes censored)
  combined into the series system's failure probability with delta-method
  limits. Sample: pump failure modes. *Verified:* lifelines Aalen–Johansen,
  independent NumPy computations of Gray's test and Fine–Gray, SciPy fits.
- **Warranty returns** (Reliability ▸ Field and repair data ▸ Warranty returns…): shipments and
  returns by period, as a triangular table (one row per shipment period,
  one return column per calendar period) or one row per count, become
  interval- and right-censored life data (ages in periods, an optional
  warranty length; a period with no shipments keeps its place; date
  columns refused); life distributions are compared by AIC with a
  probability plot, parameters and percentiles; returns are forecast per
  future period from units still in service and planned shipments, with
  prediction limits that include parameter uncertainty, plus the cumulative
  total. Sample: monthly warranty returns. *Verified:* independent SciPy
  maximum likelihood and forecast.
- **Reliability test plans** (Reliability ▸ Test plans…): demonstration
  plans with a Weibull shape (units needed, or test time per unit, for zero
  or c allowed failures, with the probability of passing at a true
  reliability); estimation plans giving the units needed to estimate a
  Weibull or lognormal percentile within a precision factor under time
  censoring; accelerated life test plans (optimum two-level and 4:2:1
  compromise plans, or your own levels) with Arrhenius, inverse-power or
  linear stress, giving levels, allocations, expected failures and the
  variance of the use-condition percentile. *Verified:* binomial and
  Fisher-information formulas (Meeker & Escobar 1998), independent
  computations.

### Series and Signals

Every time series analysis takes one or more numeric series columns (one
report each) in table order (newest-first tables, whose time column runs
backwards, are read from the bottom up; any other order is refused), an optional date-time or numeric time column
that labels the time axis (dates on the calendar) and the forecasts' time
stamps, and the observations per seasonal cycle, which follow the time
column's spacing (monthly 12, quarterly 4, weekly 52, daily 7, hourly 24,
otherwise 1) unless set. Excluded or missing rows at either end are left
out; one inside the series is reported as a gap (the methods need equally
spaced, complete data). Reports follow exclusions and edits like any other
and reopen exactly from a project file; scripts run them through
`analyze` (`docs/scripting.md`).

#### Explore

- **Series description** (Series and Signals ▸ Explore ▸ Series description…): summary and
  time series plot (brushable points joined by a line); an optional Box–Cox
  transformation (λ given, or chosen by Guerrero's method) and regular and
  seasonal differencing, with the transformed series plotted; ACF and PACF
  needle plots with white-noise limits (or Bartlett limits on the ACF) and a
  table of values; Ljung–Box tests at multiples of the period; augmented
  Dickey–Fuller (no terms, constant, or constant and trend; lag by AIC) and
  KPSS level and trend tests with statistic, lag, p-value and a
  plain-language conclusion. *Options:* unit-root tests, Dickey–Fuller
  terms, Bartlett limits, and the **spectral density** (off by default):
  periodogram markers and the modified-Daniell smoothed spectrum (choice of
  smoothing) with confidence limits on a log scale, against frequency or
  period, rules at the seasonal frequency and its multiples, and a table of
  the largest peaks. Sample: monthly electricity demand. *Verified:* the
  engine's reference tests against R (`acf`, `pacf`, `Box.test`,
  `spec.pgram`, `tseries`/`urca` unit-root tests).
- **Decomposition** (Series and Signals ▸ Explore ▸ Decomposition…): classical
  moving-average decomposition (additive or multiplicative) or STL (seasonal
  pattern the same every cycle or smoothed over a span; robust option);
  panels of the observed series, trend (with the observations), seasonal
  component and remainder on the same time axis; seasonal indices by month,
  quarter or position (classical); strengths of trend and seasonality
  (Wang, Smith & Hyndman 2006; on the log scale for a multiplicative
  decomposition). *Options:* save the trend, seasonal, remainder and
  seasonally adjusted series as columns. Sample: monthly electricity demand.
  *Verified:* R `decompose` and `stl`.
- **Trend models** (Series and Signals ▸ Explore ▸ Trend models…): linear, quadratic,
  exponential-growth or logistic S-curve fits against time (t = 1 at the
  first observation), or single moving-average forecasts of a chosen span;
  a plot of the data with the fitted curve and forecasts (prediction limits
  for the linear, quadratic and exponential models), the fitted equation,
  coefficients with standard errors and their meaning (the logistic curve's
  ceiling and midpoint), accuracy (MAPE, MAD, MSD, RMSE, mean error) and a
  forecast table with calendar time stamps. *Options:* periods to forecast;
  save fitted values and residuals (the forecast table saves as a data
  table from its right-click menu). Sample: product adoption. *Verified:*
  R `lm`/`nls` fits and textbook accuracy formulas.
- **Cross-correlation** (Series and Signals ▸ Explore ▸ Cross-correlation…): an input series
  and one or more output series; correlations of the input at time t with
  the output at t + k for k = −K…K as a needle plot with ±z/√n limits and a
  table, an explanation of the lag sign in plain words (a peak at a
  positive lag means the output follows the input) naming the largest
  correlation; optional prewhitening by an autoregression fitted to the
  input (order by AIC or fixed) with the filter listed. *Options:*
  prewhitening. Sample: advertising and sales. *Verified:* R `ccf` and
  prewhitening by `ar.yw`.

#### Forecasting models

- **Forecasting models** — shared report sections: forecast plot
  (observations as brushable points, one-step fitted values continuing as
  the forecast with diamond markers after a rule at the forecast origin,
  widest limits dashed, narrower ones thin; calendar-aware forecast times),
  forecast table (time, forecast, std error, limits at each level),
  residuals over time, residual autocorrelation with ±1.96/√n limits,
  Ljung–Box test (2m or 10 lags, fitted parameters off the degrees of
  freedom), in-sample RMSE, MAE and MAPE; horizon and interval levels (80%
  and 95% by default) in the dialog; ⋯ Options ▸ **Save forecasts as data
  table** adds a table of time, actual, one-step fitted, forecast, std error
  and limits to the project.
- **Exponential smoothing** (Series and Signals ▸ Forecasting models ▸ Exponential smoothing…): ETS
  models in innovations state-space form fitted by maximum likelihood —
  automatic selection by AICc (optionally without multiplicative forms or
  damped trends), simple, Holt linear, damped trend, additive and
  multiplicative Holt–Winters, or any error/trend/seasonal combination;
  α, β, γ, φ can be held fixed. Report: model summary (label and name,
  log-likelihood, AIC, AICc, BIC, σ), model selection table, smoothing
  parameters (estimated or fixed), initial states, and the shared sections;
  multiplicative-seasonal limits from 5000 seeded simulated paths (with the
  mean of the paths). Sample: hotel occupancy.
- **ARIMA** (Series and Signals ▸ Forecasting models ▸ ARIMA…): seasonal ARIMA(p,d,q)(P,D,Q)ₘ by exact
  maximum likelihood with a mean or drift term, or the stepwise (or
  exhaustive) automatic search with differencing by KPSS and
  seasonal-strength tests and orders by AICc; optional Box–Cox
  transformation (given λ or Guerrero's), forecasts transformed back
  (median; limits beyond the transform's range shown as 0 or ∞ with a
  note). Report: model summary (σ², log-likelihood, AIC, AICc, BIC,
  smallest root modulus), model search table, coefficients with standard
  errors, t ratios and p-values, and the shared sections. Sample: reactor
  temperature.
  - **Input series (transfer functions):** other columns enter through
    rational distributed lags ω(B)Bᵇ/δ(B) (Box–Jenkins transfer-function–
    noise models) with the ARIMA noise chosen or searched; the delay can come
    from the prewhitened cross-correlation; rows after the series with the
    inputs filled in supply future inputs for the forecasts. Report adds the
    transfer functions with steady-state gains, each input's impulse
    response (fitted and prewhitened estimates with limits) and the residual
    cross-correlation check with the prewhitened input. Sample: kiln fuel
    feed.

#### Signals and spectra

These work on curves measured point by point (sensor traces, spectra,
chromatograms) rather than on seasonal series: each takes a y column, an x
column (optional for smoothing) and an optional column holding one curve per
level; points are sorted by x and rows sharing an x averaged. Engine:
`stat-signal`. Every routine is also a formula function and a script
function (`docs/formulas.md`, `docs/scripting.md`).

- **Smoothing** (Series and Signals ▸ Signals and spectra ▸ Smoothing…): Savitzky–Golay (window, degree,
  derivative order), centred or trailing moving average, exponential
  smoothing, running median and running percentile, Gaussian kernel. Report:
  summary per curve (points, spacing, residual SD) and raw points with the
  smoothed curve overlaid; save the smoothed values (or derivative) as a
  column; settings change in place. Samples: machine vibration, ECG-like
  signal.
- **Derivatives and integrals** (Series and Signals ▸ Signals and spectra ▸ Derivatives and integrals…):
  derivative by central differences (any spacing) or Savitzky–Golay; running
  integral by the trapezoid or Simpson's rule; optional resampling onto an
  even grid by linear, not-a-knot or natural cubic spline, or PCHIP
  interpolation. Report: summary (total integral, largest and smallest slope
  and where), derivative and running-integral plots, resampled-values table
  (save as a data table); save the derivative and integral as columns.
  Sample: machine vibration (acceleration integrated to velocity).
- **Baseline correction, Peak finding and Peak fitting** (Series and Signals ▸ Signals and spectra ▸
  Baseline correction…, Peak finding…, Peak fitting…; one report): baseline by
  arPLS, asymmetric least squares, SNIP (optionally on the log–log–square-root
  scale) or a known baseline column; peaks after optional Savitzky–Golay
  smoothing by height and prominence in multiples of a robust noise level and
  by minimum separation, with position, height, prominence, width at half
  prominence and area; optional fit of a sum of Gaussian, Lorentzian,
  pseudo-Voigt, Voigt, split Gaussian or split Lorentzian peaks plus none, a
  constant or a linear baseline (Levenberg–Marquardt with bounds), starting
  from the peaks found or typed centres, with a common width and free, equal
  or fixed spacing of centres. Report: summary, spectrum and baseline plot,
  peaks table and plot, and per curve the fit with its components drawn, fit
  statistics (SSE, residual SD, R², AICc, BIC, parameters on a bound), each
  peak's centre, height, FWHM and area with standard errors and share of
  area, all parameter estimates, residuals, and a comparison of 1, 2, … peaks
  by AICc and extra-sum-of-squares F tests; with many curves, the same peak
  model fitted to each and a parameter table by curve (save as a data
  table). Save the baseline, corrected and smoothed spectra, fitted values and
  residuals as columns; peak and fit settings change in place. Samples: Raman
  bands (peak fitting), ECG-like signal (R-wave peaks).

The Fourier, filter, correlation and wavelet reports (Series and Signals ▸ Signals
and spectra) take one or more numeric signal
columns (one report each) with an optional x column and group column. With
an x column, rows are sorted by it and the sampling rate is read from its
spacing; unevenly spaced x–y pairs are resampled by linear interpolation onto
an even grid (with a note). Without one, the rate is set in the dialog (1 per
row by default). A group column gives one signal per level. The dialog shows
the sampling rate and the Nyquist frequency. Each report saves its outputs as
columns from the options menu (filtered signal, envelope, denoised signal and
so on, aligned with the original rows), and its tables as data tables like
any report. Engine: `stat-signal`, checked against NumPy, SciPy, PyWavelets
and scikit-image. Sample: test bench signals (simulated microphone,
accelerometer and strain recordings in three runs).

- **Fourier spectrum** (Series and Signals ▸ Signals and spectra ▸ Fourier spectrum…): FFT of any length
  (mixed radix, Bluestein for other lengths); amplitude, power (dB or linear)
  and optional phase spectra, one- or two-sided, density or spectrum scaling;
  windows (rectangular, Hann, Hamming, Blackman, flat-top, Kaiser, Tukey),
  detrending (none, mean, linear) and zero padding (to a multiple of the
  length or the next power of two); a table of dominant frequencies; Welch's
  averaged periodogram; a spectrogram (short-time FFT) drawn as a
  time–frequency map with a colour bar.
- **Digital filter** (Series and Signals ▸ Signals and spectra ▸ Digital filter…): Butterworth, Chebyshev
  I and II and elliptic IIR filters in second-order sections, windowed-sinc
  FIR filters, FFT filters (ideal or smooth cut-off) and notch filters; low
  pass, high pass, band pass and band stop; applied forwards or forwards and
  backwards (zero phase). Report: the signal with the filtered signal,
  frequency response (gain in dB) and, for forward filtering, phase response,
  and the filter coefficients (sections or taps).
- **Convolution and correlation** (Series and Signals ▸ Signals and spectra ▸ Convolution and
  correlation…): cross-correlation with a second signal and autocorrelation
  (coefficient, biased, unbiased or raw) with the lag of maximum per group;
  linear convolution with a kernel column; deconvolution by Wiener division or
  Richardson–Lucy iteration; envelope, instantaneous phase and instantaneous
  frequency by the Hilbert transform.
- **Wavelets** (Series and Signals ▸ Signals and spectra ▸ Wavelets…): multilevel discrete wavelet
  transform (Haar, Daubechies db1–db10, symlets sym2–sym10, coiflets
  coif1–coif5; symmetric, periodic or zero extension) with a stacked
  decomposition plot and a table of energy per level; denoising by soft or
  hard thresholds (universal, SURE or a fixed value; noise from the finest
  level or each level), showing the denoised signal; an optional continuous
  wavelet transform (Morlet or Mexican hat) drawn as a scalogram.

The image reports (Series and Signals ▸ Signals and spectra ▸ Images) take an
image stored one row per pixel: x and y columns on an even grid (y
downwards) and one or more value columns (one report each), with an
optional group column for several images in one table. Excluded or missing
pixels are filled with the image mean (counted in the summary); up to
4096 × 4096 pixels. Images are drawn as pictures with a colour bar,
linked to their rows for brushing. Engine: `stat_signal::image2d`, checked
against NumPy, SciPy and scikit-image. Samples: machined surface scan
(simulated), blurred and shifted scene (simulated).

- **Image spectrum** (Series and Signals ▸ Images ▸ Image spectrum…): centred 2-D Fourier
  log-magnitude spectrum with the dominant frequencies marked, optional
  phase spectrum; window (none, separable or radial Hann), mean removal,
  padding (zeros to a fast size, or mirror); radially averaged power
  spectrum on log–log axes with a power-law fit (slope, standard error,
  exponent β, R²); radial profiles: straight cuts through the spectrum
  along typed directions (default 0° and 90°) or through each dominant
  frequency, or wedges of ±w° averaged, plotted together and listed in a
  table that can be saved as a data table; angular power by direction; a table of dominant spatial
  frequencies with period, direction, amplitude and share of power.
- **Image frequency filter** (Series and Signals ▸ Images ▸ Image frequency filter…): low-,
  high-, band-pass and band-reject masks (ideal, Butterworth of any order,
  Gaussian) and notch filters at typed frequencies or at the strongest
  ones found, as reject or pass notches, applied by inverse FFT with mirror
  or zero padding. Report: original, filtered and removed images, the
  spectrum with the notches marked, the mask, and the notch table; save the
  filtered image and the removed part as columns.
- **Image registration and deblurring** (Series and Signals ▸ Images ▸ Image registration
  and deblurring…): deblurring of a Gaussian blur by Wiener filtering,
  constrained least squares or Richardson–Lucy iterations (save the
  restored image as a column); the shift between two images by phase
  correlation with sub-pixel refinement, the aligned image and the
  differences before and after (save the aligned image); the 2-D
  autocorrelation.

### Visualize — graph canvas

- Layout, top to bottom: two rows of labelled shelf boxes (X axis, Y axis,
  Color, Facets; then, shown or hidden by **More encodings (8)**, Right
  axis, Marker size, Marker shape, Subgroups, Weight, Frequency, Point
  labels, Pages by), each with an icon, a dashed drop box and a **+** column
  list, and Hide shelves (the second row shows on a blank graph or when one
  of its shelves is in use, otherwise starts folded); the layer bar; the view
  bar (Chart, X scale, Y scale (only the scales the chart form draws with),
  Selection Box / Lasso, Reference lines…,
  Filter: *what it keeps* folding the row filter open); the plot.
- Drag columns onto shelves: axes, Facets (the first column wraps the
  panels, a second splits them down and the first across; chips say Wrap /
  Across / Down and move between splits from their right-click menu),
  pages, colour, size, shape, subgroups, frequency, weight, point labels;
  column pickers; a per-graph row filter.
- A new graph opens on a blank plot area: a canvas with a small drawing of
  a graph, "Drag and drop variables to start plotting", **Choose
  variables…** (X axis, Y axis and Color lists, then Draw) and drop targets
  Drop for X / Drop for Y / Drop for Color / Facets, with a dashed drop strip
  for the vertical axis on its left and one for the horizontal axis below.
  While a column is dragged they light up and a tag names the drop ("X axis:
  GNP"); the rest of the canvas takes the horizontal axis; letting go draws
  the graph at once.
- Layer bar: a chip per layer that is on (⚙ opens its settings, ending with
  Remove; right-click moves it in the drawing order or removes it), **Add
  layer** (every layer by group), one-click buttons for Points, Smoother,
  Fit line, Box plot, Violin, Bars, Histogram and Contours (a ✓ after the
  name while on; click again to remove), **More…** for the other eleven, and ⋯ with Markers…, Drawing order
  and Edit key….
- Drop zones on the panels: while a column is dragged, zones appear over
  the graph (bottom edge horizontal axis, left edge vertical axis, top edge
  split across, right edge split down, centre colour), the one under the
  pointer highlighted and named ("Color by Region"); letting go assigns the
  column, an axis drop taking the axis's first place.
- Dragging columns back off: a column's chip on a shelf, or a panel's axis
  title, can be dragged onto another shelf or drop zone (it moves there) or
  off the graph, where a tag beside the pointer says "Let go to remove …"
  and letting go takes it off the graph (as its × does). A chip dropped on
  another graph is added there and kept on its own graph.
- Stacked panels (several vertical-axis columns, or Split down) line up:
  every panel of a grid column takes the width of the widest vertical axis
  (tick labels and title), so the plot areas start at the same left edge.
- The row filter's form (shared with reports' filter panel): level lists,
  from / to sliders and Step through levels or a moving window (Previous,
  Next, Play / Pause, seconds per step); **Show beside the graph** moves it
  into a panel left of the graph.
- Axis scales: linear, log₁₀, ln, logit, square root, reciprocal. Date and
  time columns get calendar axes (ticks on seconds, minutes, hours, days,
  months or years, labelled as dates and times).
- Layers, combinable: jittered points; polynomial fits with confidence and
  prediction bands and movable equation / R² / p-value labels; smoothing
  splines and LOESS; box plots (notched) and violins; summary statistics with
  error bars; density ellipses, kernel-density contours (optionally shaded),
  hexagonal and square
  binning; formula curves; bars (side by side, stacked, 100%) with error bars;
  line and run charts (rows in table order get the four run-chart tests:
  clustering, mixing, trend, oscillation), optionally shaded to zero or
  stacked by subgroup as a stacked area chart; category heat maps; histograms
  (automatic, count or width bins; overlaid or stacked subgroups; counts or
  density; selected share shaded); Wilkinson dot plots; probability plots
  against any of the 14 fitted distributions of Identify distribution, with
  an order-statistic band and percentage guides; empirical CDFs per subgroup
  with an optional Dvoretzky–Kiefer–Wolfowitz simultaneous band (selected
  rows ringed on the curve); point labels.
- Chart forms: panels with layers, treemap, parallel coordinates, multi-vari
  chart (the vertical column by up to four horizontal-axis factors, with each
  factor's means joined within the factor above), scatterplot matrix (every
  pair of the chosen continuous columns, one-variable layers such as
  histograms on the diagonal), scatter with margin histograms (the scatter
  of the first columns across and up with a histogram of each in narrow
  margins above and to the right, split by colour group; click a bar to
  select its rows).
- Round and special chart forms (the round ones and the ternary plot drawn
  true to shape on screen and in exported files):
  - Pie and donut charts: slices by a category column, sized by row count or
    by the sum of the vertical column, labelled with level, share and value
    and marked with the level's marker shape (a donut writes the total in
    its centre); clicking a slice selects its rows, and slices holding
    selected rows are ringed and say how many.
  - Radar chart: one spoke per numeric column (each scaled from its minimum
    to its maximum, range written at the spoke's end), one polygon per row
    or per colour group's means; each group has its own colour, marker and
    line pattern; optional fill.
  - Polar chart: points (optionally joined in row order) at an angle
    (compass degrees, mathematical degrees or radians) and a radius.
  - Wind rose: rows counted by direction sector (8, 16 or 36), stacked by
    round-edged bins of a magnitude column (or by its levels), rings in
    percent or counts; clicking a sector piece selects its rows.
  - Ternary plot: three component columns, each row divided by its total,
    on an equilateral triangle with 10% gridlines and edge labels; points
    coloured and shaped by the usual shelves, box and click selection.
  - Waterfall chart: running total of a numeric column's sums by category
    in table order, with a total bar; increases and decreases differ in
    colour *and* hatching (decreases hatched), and each bar is labelled with
    its signed value (+120, −35); clicking a bar selects its rows.
  - Ridgeline plot: kernel densities (Gaussian, Silverman bandwidth) of a
    column, one ridge per group stacked down the page on one height scale,
    with a rug of rows and adjustable ridge height.
  - Vector field (quiver plot): an arrow per row from (x, y) along two
    component columns, scaled together (adjustable), with the scale written
    under the graph.
- Lollipop charts: the bars layer's "Lollipops (stem and dot)" layout.
- Markers: size, colour and shape per plot and per group (right-click a
  marker); key placement.
- Right axis: a Right axis shelf draws numeric columns against a second
  vertical axis with its own scale, ticks, title and spine; the key says which
  series uses which axis ("(right axis)", with dashed lines and a different or
  hollow marker, so colour is never the only cue). Right-axis points can be
  selected like any other; the right axis drags as a ruler (double-click
  re-fits), and its title and tick display are in Plot settings ▸ Right axis
  (or right-click it).
- Axis breaks: Plot settings leaves stretches [from, to] out of a
  continuous axis (either or both; Add a break for several), drawn with
  break marks on both spines (slashes or a zigzag); data inside a gap are
  hidden and counted in a note. Segments and marks gives each piece between
  breaks its own scale (linear, log₁₀, ln, square root, logit, reciprocal;
  ticks and labels from each piece, and a note naming the scales) and a
  share of the axis length in percent. Report scatter plots take the same
  breaks. Saved figures draw the same; breaks are kept in projects and
  graph files.
- Titles: graph title and axis titles typed in Plot settings, with math
  markup; Options ▸ "Read math markup in column names, levels and labels"
  applies it to column-name titles, key entries and text labels too.
- Export to PNG (300 ppi; at most 150 million pixels), SVG, PDF and EPS, with the grid rules shown on screen, the equal
  scale and a marker-size key; summary table; save as a JSON pipeline that
  reopens on any dataset with the same column names.
- Annotations: right-click a panel ▸ Add text, Add arrow, Add line or Add
  rectangle at the point clicked. Text takes math markup (an arrow can carry
  text at its tail). Each is anchored to the data (moves with the axes and
  follows a change of scale) or to the plot frame (stays in place), chosen in
  its editor; drag to move, double-click to edit, right-click to edit,
  delete, bring forward or send backward. Click an annotation or a movable
  statistics label (fit equation, correlation) to select it, then nudge it
  with the arrow keys (1 point; Shift: 10); Escape clears the selection and
  Delete removes a selected annotation. Drawn in exported figures and kept
  with the graph (`axes.style.annotations`).
- Summary marks on top: summary points (and significance brackets) are
  drawn over the data points by default, and the error bars of bars and
  their numbers above every layer, so the points never hide them (Drawing
  order can still send summary points back).
- Summary numbers: the Summary layer's settings ("Write beside each point")
  and the Bars layer's ("Write above each bar", side-by-side bars) tick any
  of mean, median, standard deviation, standard error, confidence interval
  (t-based, at the layer's level), minimum, maximum and count n (plus the
  plotted statistic when it is a percentile or sum), rounded automatically
  or to fixed decimals. The numbers are those of each group's rows
  (frequencies and weights as for the marks), written one per line in the
  ink colour (text, so never colour alone); each label can be dragged
  elsewhere and is kept with the graph (`value_labels`) and drawn in every
  exported figure.
- Drawing order: Layers ▸ Drawing order lists the layers front to back with
  Bring forward / Send backward buttons (also on right-clicking a layer's
  toggle); the order is saved (`layer_order`), and layers turned on later
  take their usual place.
- Editable key: Edit key… (in the Chart bar, or right-click the key) lists
  every key entry with a check box to show or hide it, its text (rename;
  math markup as elsewhere) and buttons to move it up or down; Reset key
  undoes every change. Edits follow what each entry stands for (a layer's
  entry, or a column and level), so new levels still appear; exported
  figures show the edited key; saved as `axes.style.key`.
- Swarm points: a points-layer layout (Points ▸ … ▸ Swarm) that places
  markers on a category axis side by side without overlap, nearest the
  category's centre line first (deterministic; saved in the graph JSON).
- Significance brackets (layer for category axes): pairwise comparisons by
  Tukey–Kramer (default), Games–Howell, Holm-adjusted t or Dunnett against
  the first category; every compared pair or only the pairs ticked in the
  layer's settings; each bracket a chosen gap above the tallest point of
  the categories it spans, wider brackets arching over narrower ones;
  labelled with the adjusted p-value, stars or both, with star thresholds
  of the user's choice and optionally "ns" on pairs that are not
  significant; optionally only pairs below a chosen p; the procedure and
  star key in the graph's notes.
- Error bars (summary points and bars): colour, line width, cap width (or
  no caps) and direction (both ways, upper only, lower only), saved with
  the graph.
- Convex hulls (layer for scatter panels): the hull of each color or subgroup
  group, outlined in the group's color with its own line pattern, optionally
  shaded; click inside a hull to select its rows.
- Clustered heat map (chart form): numeric columns across, rows down, an
  optional row-label column; values standardized per column (optional);
  rows and columns reordered by hierarchical clustering (average, complete,
  single or Ward linkage) with dendrograms; a ramp key; values in
  cells (optional); click a cell to select its row.
- Estimation plot (chart form): every value of each group as a swarm with
  the group mean ± SD; two groups give a Gardner–Altman plot (the mean
  difference on a floating axis anchored at the reference mean), more give a
  Cumming plot (a lower panel of differences from the reference group).
  Intervals by the BCa bootstrap (5000 resamples, seeded, with the bootstrap
  distribution drawn) or Welch t; level and reference group chosen in the
  canvas; the differences and intervals in the notes and the summary table.
- Flow charts (chart forms): Sankey diagram of two or more categorical
  columns as stages, flows sized by rows or by the sum of the vertical
  column, node order chosen by barycentre sweeps to reduce crossings; chord
  diagram of flows between a "from" and a "to" column; network of the two
  ends of each edge with an optional numeric weight, laid out by a seeded
  Fruchterman–Reingold force-directed algorithm. Click a flow, ribbon, arc,
  node or edge to select its rows.
- Samples: Reading trial (invented), Parcel flows (invented), Regional
  climate (invented).
- Samples: Harbour weather (wind rose, vector field, radar chart,
  ridgelines, donut), Household budget (waterfall, donut by sum,
  lollipops), Soil texture (ternary plot); all invented.

### Visualize — 3-D scatter, contour and surface plots

- 3-D scatter plot of three numeric columns: colour (a ramp for a continuous
  column, colour and marker shape per level otherwise), marker size and
  shape columns; drop lines to the floor; drag to turn, view from above or
  from the side; box or click selection linked to every view; excluded rows
  hollow.
- Contour and surface plot of a response over two columns, made by Delaunay
  triangulation (linear on each triangle, blank outside the data), an
  interpolating thin-plate spline, or a smoothing thin-plate spline with λ
  chosen by generalized cross-validation (fit table with λ, effective df,
  GCV and residual SD, the last two over the distinct locations when rows
  at one location were averaged); grid divisions 8–120. Filled contour plot
  with a colour bar, labelled levels and selectable observations; turnable 3-D
  surface, filled or wireframe, with contours on the surface, a floor contour
  map and the data points, in the contour plot's colour scale.
- Contour maps (response surface, mixture ternary, nonlinear surface and
  contour-and-surface reports): bands between levels filled in a colour scale
  (sequential, heat, spectrum, diverging around a centre, grey), with a colour
  bar; Plot settings switch fill, level lines and level values, reverse the
  scale, set the opacity, the number of levels and a fixed range; "Lines only"
  gives level lines and values alone. Saved with the report in projects,
  dashboards and scripts (`contour_style`); exports draw the bands as real
  shapes (one even–odd outline per band in SVG, PDF and EPS).
- Both 3-D plots save as PNG, SVG, PDF and EPS at the current angle; both
  run from scripts (`scatter-3d`, `data-surface`) and are kept in projects
  with their angle and display options.
- Sample: Hillside survey (invented).

### Visualize — image plots

- Image plot (Visualize ▸ Image plot…) of a value column over x and y
  columns on an evenly spaced grid, drawn cell for cell (no smoothing) in a
  colour scale (sequential, heat, spectrum, diverging, grey; any of them
  reversed, grey from black to white by default) over the data range or a
  fixed range, with a colour bar; y downwards as in image files or
  upwards; equal scale on both axes; grids larger than the graphics card's
  largest picture are averaged down to fit. Hovering names the cell, its position
  and value; box or click selection selects the pixels' rows, shown as a
  tinted overlay and linked to every view; excluded rows are blank (a stray excluded row off the grid is ignored). A Grid
  table gives the size, spacing and value range.
- Exports embed the picture as a bitmap: PNG data in SVG, an image object
  (with transparency) in PDF, an inline image in EPS, pixel for pixel in PNG
  and on figure pages. Runs from scripts (`image-plot`) and is kept in
  projects.

### Visualize — figure page

- Several plots on one page, added from any plot's right-click menu (Add to
  figure page) or a graph canvas's options menu; report plots, graph
  canvases and Response Explorers redraw at their panel's size (text keeps
  its point size), other pictures shrink to fit.
- Page size in millimetres or inches, with journal-column (89, 120, 183 mm)
  and A4 / US Letter presets; 1–6 columns, panels spanning columns, space
  between panels, an optional page title; panel letters A, a, (A), (a) or
  none, with a letter size; plots' own titles kept or left out; reorder and
  remove panels; live preview.
- Saved as one PNG (72–1200 pixels per inch, recorded in the file), SVG, PDF
  or EPS; PDF and EPS optionally in CMYK colour; transparent background;
  sans-serif or serif text.

### Plots (everywhere)

- Light and dark themes; plots drawn on a softly tinted canvas with rounded
  corners, whose edge stands in for the axis lines (a line is drawn only for
  an axis offset from the data, or beside a second vertical axis; saved
  figures keep a white background with a frame, for print); quiet grid
  (horizontal major rules by default); data-framing axis ranges (6% padding, zero baseline kept for non-negative
  data, except that scatter points at or just above zero get padding below;
  categorical axes leave half a category at each end). Date axes in reports
  and the graph canvas tick on calendar units and read as dates, with no zero
  baseline; sample and subgroup axes tick on whole numbers. Tick labels that
  would be cut off at the top or collide in the corner are left out.
- Labels inside plots keep clear of each other: survival end labels and
  run-rule numbers move apart, Pareto cumulative percentages that would
  collide are left out, reference lines are named beside their lines, and
  correspondence-map names move off other markers. Ternary plots are drawn
  true to shape without numeric axes. In dark mode the darkest group colours
  are lightened. Labels drawn over data sit on a soft halo of the plot's
  background and move beside their place when crowded (gauge linearity
  bias labels, neural-network diagram, sentiment bands, Several responses
  region labels, image-spectrum peaks, mixture corners); crowded tick labels
  (such as probability-plot percentages) are thinned.
- Readability: a report plot does not repeat its section heading as an
  in-plot title, and short units in parentheses ("Yield (%)") stay in the
  axis title instead of a separate subtitle. Tick labels stand a few points
  off the axis; long vertical axis titles break onto two lines. Dense scatter
  points get smaller (and fainter under fitted curves), and fitted lines,
  bands and group lines are drawn above the points. Group means, stationary
  points and similar marks are drawn as rings over the points and keyed with
  the same ring. A graph's colour key shows lines for line layers (such as
  ECDF), swatches for areas and markers for points. Colour bars tick at round
  values with no "-0.00". Lag plots tick whole lags. Competing-risks curves
  for several groups use the cause's colour with one line pattern per group,
  so colours no longer repeat. Cluster-map rows get enough height for their
  names. Image-spectrum frequency axes read "cycles/µm" (per axis unit).
- Axes are draggable rulers: drag an end to rescale, the middle to shift; no
  scroll or pinch zoom. The end grips show only while the pointer is over the
  axis, and round charts (pies, ternary plots) have none. Reset view re-fits. One line above the reports says
  how to work the plots (each plot's round help button, **Plot tips**,
  repeats it when pointed at or clicked).
- Lasso selection in report scatter plots (right-click ▸ Lasso selection):
  drag a freehand outline instead of a box.
- Zoom to selected points (a report plot's right-click menu) frames the
  selection; Reset view goes back.
- Hovering a point in a report plot shows its row number and its two values
  (the category on a categorical axis).
- Each plot's key names its lines, bands and markers for what they are
  (fitted line, reference line y = x, 4/n threshold, OC curve, limits of
  agreement...); crowded category labels turn instead of overlapping
  (Plot settings ▸ Category labels: Automatic — level, else slanted 45°,
  else upright — or fixed Horizontal, Slanted (45°), Vertical; thinned only
  when even upright names overlap; exported figures follow the setting).
- Box selection in the plot (lasso too on the graph canvas); click to select a
  point; selected rows ringed.
- **Plots with very many points:** above 20,000 points, report scatter and
  quantile plots, box-plot values beyond the whiskers and selection rings,
  and the graph canvas's point layers are drawn as one density picture at the
  screen's resolution instead of a marker per row (darker where points
  overlap, the selection in its own colour on top, excluded rows in theirs),
  with a note under the plot saying so. Box, lasso and click selection and
  hovering work as before, and exported files keep every point. The GPU is
  also asked for its largest buffers, so a frame with very much geometry no
  longer stops the program.
- Plot settings per plot: titles, ranges, major/minor ticks, tick origin, grid
  lines, number format, axis position, equal scale, key; on the graph canvas
  also the right axis; on scatter plots and the canvas, axis breaks
  (several per axis, a scale and share per piece, bold slash or zigzag marks; the pointer readout gives the real value on either side of a break). The settings
  (all but dragged ranges; ranges typed in Plot settings are kept) are kept
  with the plot in projects, dashboards, scripts and graph files
  (`plot_styles` in a report, `axes.style` in a graph), so reopened plots
  look as they were left.
- **Copy plot style / Paste plot style** (every plot's right-click menu and
  section heading; a graph canvas's ⋯ Options and plot menu): the copied
  style is kept for the session; the paste submenu names its source and has
  ticks for Axis ranges (off by default), Ticks, grid and spines, Font and
  size, Colours and markers (between canvases), Reference lines and Key, and
  pastes **Onto this plot**, **Onto every plot in this report** or **Onto
  every plot in this project**. Titles, breaks and annotations stay; pasted
  settings are saved with each plot's style.
- Figure output, in every plot's right-click menu (a graph canvas's ⋯
  Options): **Copy plot** puts the figure on the clipboard as PDF, PNG and
  SVG at once (macOS `com.adobe.pdf`, `public.png`, `public.svg-image`;
  Windows a bitmap, `PNG` and `image/svg+xml`; Linux `image/png`,
  `application/pdf`, `image/svg+xml`; falls back to the picture alone if the
  clipboard refuses the rest). **Save plot as…** opens a dialog with the
  format, a size on paper in millimetres or inches (journal-column widths,
  keep proportions), PNG resolution (36–1200 ppi, pixel size shown), a
  transparent background, the font and the text size, with a preview; text
  keeps its point size at any paper size. **Transparent background** and
  **Plot font** (Sans serif or Serif, text size 50–300%) are also menu items.
  Sans serif is Helvetica in PDF and EPS, Liberation Sans in PNG; Serif is
  Times, Liberation Serif in PNG; SVG names the font with its stand-ins. On
  screen the font and text size apply to the plot's titles and tick labels
  (numbers stay in the monospaced face); in figures the text size enlarges
  text, marks and lines together. The plot keeps these settings with its
  style (`export` in `plot_styles` and in a graph's `axes.style`), and the
  quick Save plot as PNG/SVG/PDF/EPS items and Copy plot use them. Pictures
  kept as drawn (3-D views, trees, diagrams, word clouds) keep them for the
  session and scale to the size on paper.
- Axis look (Plot settings ▸ each axis): **Ticks** — tick direction (inside,
  outside, across the axis line), length and thickness of major and minor
  marks (minor marks drawn whenever the axis has minor ticks), and your own
  tick labels: a label in math markup at any value replaces the number there
  or adds a tick (**Add a tick at…**; or double-click a tick label on the
  plot, or right-click the axis ▸ **Edit tick label…**, with *Use the
  number* to undo); **Spine** — offset of the axis line from the data area
  (marks, labels and the draggable axis ruler move with it) and **Extend to
  nearest ticks** (an automatic range widened to the major ticks just
  outside it; off by default). **Plot area**: a scale ratio at equal scale
  (one x unit as long as *r* y units) and a print scale for saved figures
  (1 x unit = *N* mm). Saved SVG, PDF, EPS and PNG figures of report plots
  and graph canvases draw these settings as the screen does (report figures
  also the user's tick intervals, minor ticks, number format, grid choice
  and axis sides).
- Reference lines and bands (Plot settings ▸ Reference lines…, the plot's
  right-click menu, or the canvas's Chart row): any number of horizontal or
  vertical lines, each with its value, label (optionally followed by the
  value), colour, width and dash pattern (solid, dashed, dotted, dash-dot),
  and shaded bands between two values with fill colour, opacity, edge lines
  and edge values, drawn behind the data. A value is typed or a statistic
  of the plotted values on that axis — mean, median, a quantile, mean ± k
  standard deviations, or an individuals chart's centre line and 3σ limits
  (x̄ ± 3·MR̄/d₂) — recomputed as data and row states change (excluded rows
  left out). On the graph canvas a statistic is of the whole graph, each
  panel or each subgroup (one line per subgroup in its colour). Every line
  and band has a key entry and a label on the plot; the view widens to show
  them; saved figures (SVG, PDF, EPS, PNG, figure page) draw them; they are
  saved with the plot's style.
- Math in labels: titles typed in Plot settings read a small markup —
  subscripts and superscripts (`x_1`, `x_{ij}`, `e^{-t}`), Greek letters by
  name (`\alpha`, `\Delta`), a few symbols (`\pm`, `\le`, `\infty`), stacked
  fractions (`\frac{a}{b}`, or `a/b` inside `$…$`), square roots
  (`\sqrt{x}`), `\sum` and `\prod`, and escapes (`\_`, `\^`,
  `\$`, `\\`); vertical titles too. Saved SVG, PDF, EPS and PNG figures set
  the same scripts and fractions. Text without markup characters draws
  exactly as before.
- Resizable plots: a strip under each plot sets its height, a strip on its
  right edge its width, the corner both; double-click restores the default.
  Never wider than the visible pane. Covers x–y plots, charts, survival
  plots, the graph canvas and the 3-D scatter and surface plots; a Response
  Explorer's panels share one grip that resizes them all together (kept per
  report; saved figures follow it). Diagrams sized by their text (heat maps,
  trees, cause-and-effect, Effect Pareto) scroll instead.
  Plots of one variable against another and 3-D plots open at most about
  760 points wide;
  observed-vs-predicted, probability (against y = x) and score plots open at
  equal scale, a little taller (360 points) and only as wide as their data's
  shape needs (square for observed against predicted), so the shared scale
  frames the data instead of stretching the shorter axis across the pane;
  image plots likewise open on a canvas of the picture's shape. Dragging one axis limit of an equal-scale plot moves only
  that limit and rescales the other axis about its centre; on the graph
  canvas a drag fixes only the dragged axis. Exported figures take the
  proportions of the drawn plot frame.
- Grouped data use a colour-blind-safe palette paired with distinct marker
  shapes.
