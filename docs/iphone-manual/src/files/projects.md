# Projects and saving

## Documents and projects

Everything you open is a *document*, listed under **Open** on the
Projects tab with its number of tables and reports and how many changes
are not saved. A document opened from a project file is a *project*;
a data file or sample becomes one when it is first saved.

A project file (`.acraft`) holds one or more tables, each with its data,
measurement levels, value labels, formulas, row states and subsets, and
each report's request and display choices (Show in report switches, plot
styles, filters, switchers); plus the project's dashboards, notes,
notebooks, kept scripts, folders, and tables made from others with their
lineage. The phone saves the whole project, so a project saved on the
iPhone opens on the desktop as it was, and the other way round.

## A project's page

A project with one table shows that table's page directly; one with
several lists **Tables** (swipe left on one for **Remove**, which asks
first and cannot be undone). Then:

- **Dashboards** with **New dashboard** (see
  [Dashboards](../more/dashboards.md)).
- **Folders**: the project's folders as a tree. The folder button adds
  one; touching and holding a folder offers **New folder inside…**,
  **Rename…**, **Move to** and **Remove folder** (what it held moves up a
  level); touching and holding a table, report, dashboard or notebook
  offers **Move to** a folder or **No folder**. Tap an item to open it.
- **Notes**: free text kept in the project.

A table's page has **Data**, **Reports** (new ones marked **New** until
saved; swipe left to remove; **Export** on the heading), **New analysis**,
**Run script** (a new script that runs on this table), and for a design
table **Augment design** and **Simulate responses**.

## The File menu

The ⋯ at the top right of a project's page:

| Item | What it does |
|---|---|
| **Save project** (⌘S) | Writes the whole project to its file. For a document that is not a project yet it reads **Save project…** and asks where to put the new `.acraft` file. |
| **Save project as…** | Writes the project to a new file and carries on in it. |
| **Save project as template…** | Writes an `.acrafttemplate`: the reports, graphs, dashboards, scripts, notes and plot styles, and per table the columns they read and the formula columns they use, without the data. |
| **Rename project…** | The project's name. |
| **Add to this project** | **Empty table**, **Table from clipboard**, **Data file…**, **From the web…**, **From a database…** |
| **Export data…** | See [Exporting and sharing](exporting.md). |
| **Export image…** | See [Exporting and sharing](exporting.md). |
| **Export reports to one file…** | See [Exporting and sharing](exporting.md). |
| **Close project** | Closes the document. With unsaved changes it asks: **Save and close**, **Close without saving** or **Cancel**. |

A report or dashboard tile that names a column its table does not have
cannot be written to the file. Saving leaves it out and a message names
it (before the file picker, for **Save project as…**); **Save and close**
then keeps the project open so the message can be read.

## Autosave

A few seconds after each change, and whenever the app leaves the screen,
every open document is copied to the app's own storage. If the app is
closed from the app switcher, the phone restarts or the app stops
unexpectedly, the next launch opens the same documents again with all
their work. Each still belongs to its own file and is still marked
unsaved, so **Save project** writes it where it came from. Closing a
document removes its copy. A copy that cannot be read is moved to the
**Recovered** folder of AnovaCraft in the Files app, and a message names
it.

## Undo

The data grid's **Undo** and **Redo** keep one list for the whole app:
cell edits, rows and columns, column settings, the Data menu's operations,
report settings, report filters and switchers, and plot settings, in the
order they were made. A table undone back to its saved state is no longer marked changed.
Dashboards have their own Undo and Redo.
