# Opening data

## Open

**Open** at the top right of the Projects tab (⌘O) shows the Files picker:
On My iPhone, iCloud Drive and any storage provider the Files app shows.
Files also open from other apps with *Open in AnovaCraft*. AnovaCraft
reads:

| Kind | Files |
|---|---|
| AnovaCraft project | `.acraft`, from the iPhone or the desktop app |
| Spreadsheet workbook | Excel `.xlsx`, `.xlsm`, `.xlsb`, `.xls`; OpenDocument `.ods` |
| Delimited text | CSV, TSV and other delimiters (detected), plain text |
| JSON | An array of row objects |
| Statistics files | Parquet, Stata `.dta`, SAS transport `.xpt` |
| Pictures | PNG, JPEG, TIFF, BMP |

A file opened from Files is opened where it is, so **Save project**
writes back to it once it is a project. Files you open are listed under
**Recent** (swipe left to remove one) and reopen in place.

## Choices when opening

A data file whose table starts in the top-left cell opens straight away
when **Settings ▸ Opening data ▸ Open files directly when the table
starts in the top-left cell** is on. Otherwise, and whenever the file
needs a choice, a preview shows its first rows with:

- **Sheets**: which sheets of a workbook to open, each becoming a table,
  and **Stack them into one table** when they share their columns.
- **Table**: **Data starts in row** and **First column**, for files with
  notes above or beside the data, and **Comma as decimal mark (3,14)**.

**Open** reads the file with these choices; they are remembered with the
document, so autosave reopens it the same way.

A picture asks for its **Columns** (*Grey (one intensity column)* or
*Red, green, blue and luminance*), and for a picture larger than the app
keeps, whether to *Shrink*, *Cut out a part* (drag the rectangle on the
preview, or set its left, top, width and height) or *Keep every pixel*;
and the **Pixel size** (the length of one pixel in x and y units). It
opens as a table with a row per pixel.

## Sample data

**Sample data** on the Projects tab lists the sample tables by topic (one
page per topic), each with its description and the reports it comes
with, and the sample **Projects** (several tables with dashboards and
reports) at the top. **Search samples** looks through every name and
description. A sample has no file of its own, so its first save asks
where to put it.

## New project

The **New project** menu:

- **New data table**: an empty table with one column, to type into.
- **New table from clipboard**: cells copied from a spreadsheet, a web
  page or Notes (tab- or comma-separated).
- **New project from template…**: pick a template file (`.acrafttemplate`,
  made with **Save project as template…** here or on the desktop), choose
  an open table for each of its tables and a column for each column it
  needs, and **Build**. The template's reports, graphs, dashboards,
  scripts, notes and plot styles are rebuilt on your data.
- **Import from the web…**: an **Address**, read as *Detect*, *JSON*,
  *CSV or other delimited text* or *Table on a web page*, with the **Path
  to the rows** in a JSON reply, **Which table on the page** (number or
  caption) and a **Table name**.
- **Import from database…**: SQLite (a database file chosen in Files),
  PostgreSQL or MySQL (**Server**, **Port**, **Database name**, **User**,
  password and **Encryption**: *When offered*, *Required* or *Off*).
  **List tables** fills the **Table** picker; *Use the query below*
  runs an SQL query instead.

A table read from the web or a database remembers its source: **Refresh
from source** in its Data menu reads it again (asking for the database
password when it needs one).

The same items are in a project's ⋯ ▸ **Add to this project**, which adds
the new table to that project instead of opening a new document, together
with **Data file…**.
