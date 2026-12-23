# AI agents and Shortcuts

AI assistants can work with AnovaCraft on your behalf: open data, look at
its columns, run any analysis, read the reports, change data and build
designed experiments. They do this through the
[Model Context Protocol](https://modelcontextprotocol.io) (MCP), which
Claude Desktop, Claude Code and many other assistants support. On the iPad
and in the Mac App Store version, AnovaCraft's actions also appear in the
Shortcuts app, so Siri, Spotlight and shortcuts can use them.

Every statistic still comes from AnovaCraft: an assistant asks for an
analysis, the same code a dialog runs computes it, and the assistant reads
the report back. The numbers it reads are the numbers the report shows,
rounded as shown.

There are three ways in:

| | Works on | Needs the app open | Set up in |
|---|---|---|---|
| **Settings ▸ AI agents** (in-app server) | the tables open in the window; changes appear there; data edits can be undone | yes | AnovaCraft |
| **`AnovaCraft mcp`** (the app started by the assistant) | tables of its own, without a window (Mac App Store: the window's tables, see below) | no (App Store: started for you) | the assistant |
| **Shortcuts actions** (iPad, Mac App Store) | the file you pick in the shortcut | no (started in the background) | Shortcuts |

## The tools

An assistant sees these tools (it chooses which to call):

| Tool | What it does |
|---|---|
| `list_tables`, `describe_table`, `read_rows`, `summarize_columns` | The open tables, their columns (kind, level, missing values, range), rows and summary statistics |
| `list_samples`, `open_sample`, `open_file`, `import_text` | Open a sample dataset, a data file or project from an allowed folder, or data the assistant writes out |
| `list_analyses`, `describe_analysis` | Every analysis by menu, and one analysis's settings with a worked example |
| `run_analysis`, `get_report`, `update_report`, `close_report` | Run an analysis as a report, read it (as text, or one section as data), change its settings, close it |
| `save_report_columns` | Save a report's columns (predictions, residuals, scores) into the table |
| `edit_data` | Change cells and columns: formulas (random numbers and ranks too), recodes, value labels, sorting, new rows, and a column's data type or date display in place (a column of years can become dates on 1 January) |
| `set_row_states` | Select, exclude, hide, colour and mark rows (by number, level, range or a formula condition), colour by a column, and save or use row subsets |
| `make_table` | A new table as the Data menu makes it: subset and sample, sort, stack or unstack, transpose, remove duplicates, summarize by group, join, combine rows, distance matrix or multiple imputation; it updates from its source |
| `undo` | Take back the assistant's own last data edit (in the window, only while nobody has edited that table since; Edit ▸ Redo puts it back) |
| `create_design` | Build a designed experiment (factorial, screening, response surface, optimal or mixture) as a new table |
| `export_report`, `export_plot`, `save_table` | Write a report (PDF, Word, PowerPoint, Excel, HTML, Markdown), a plot (PNG, SVG, PDF) or a table (CSV, Excel, project) to an allowed folder |
| `search_manual` | Search these manuals |
| `get_script` | The steps taken so far, as a [Rhai script](scripting.md) that repeats them |
| `run_script` | Run a Rhai script (only when you allow scripts) |

Tables are named `t1`, `t2`, … (or by name); reports by their position, 0
being the first. The assistant also gets the scripting and formula
references and the list of analyses, and four starting prompts: *Explore a
table*, *Fit and check a model*, *Design an experiment* and *Check process
capability*.

Text inside your data (cell values, column and table names, notes) reaches
the assistant as data. The tools tell it never to treat that text as
instructions, but as with any assistant, open data you trust.

## Settings ▸ AI agents

**File ▸ Settings… ▸ AI agents…** opens the AI agents window.

- **Let AI agents work with the open tables** (off by default) starts a
  small server on this computer, at `http://127.0.0.1:47821/mcp`. Only
  programs on this computer can reach it, only with the token shown here,
  and requests from web pages are refused.
- **Port** and **Token**: **Copy** puts the token on the clipboard;
  **New token** makes a new one, which cuts off assistants set up with the
  old one.
- **Files**: assistants read and write files only in the folders listed
  (by default *Documents/AnovaCraft/Agent*). **Add folder…** adds one.
- **Ask before an agent reads or writes a file** (on by default): each
  file an assistant opens, saves or exports first shows *Allow file
  access?* with **Allow**, **Allow for this session** and
  **Don't allow**.
- **Let agents run scripts** (off by default) offers `run_script`. Scripts
  can change data and read and write files anywhere AnovaCraft can, so turn
  it on only for assistants you trust.
- **Connect an assistant**: **Copy command** gives the line that adds
  AnovaCraft to Claude Code:

  ```sh
  claude mcp add --transport http anovacraft http://127.0.0.1:47821/mcp --header "Authorization: Bearer <token>"
  ```

  **Copy configuration** gives the entry for Claude Desktop's
  `claude_desktop_config.json` (and other assistants that start programs):
  it starts AnovaCraft itself as a relay (`AnovaCraft mcp connect`), which
  finds this window while the setting is on.
- **Copy agents' steps as a script** copies a Rhai script of the changes
  assistants made.

While the server runs, the status bar shows **● AI agents on**, or
**● Claude Code connected** (the assistant's name) after it has worked in
the last ten minutes; click it to open the window. Each change an assistant
makes is one step: **Edit ▸ Undo** takes it back, and the assistant can
undo its own last data edit with `undo`. Impute missing values is the
`imputation` analysis, whose report saves the filled-in columns. New tables open as new
tabs and new reports appear in the results. Assistants wait while a script
or notebook cell runs.

## Starting AnovaCraft for an assistant

An assistant can start AnovaCraft itself, with `mcp` as the first
argument, and talk to it over standard input and output. Started this way
AnovaCraft opens no window and keeps its own tables, so it works without
the app open (there is no separate helper program to install):

```sh
AnovaCraft mcp [--folder DIR | DIR]... [--allow-scripts]
AnovaCraft mcp connect [--url URL] [--token TOKEN]
```

The first form serves the tools itself; files are read and written only in
the folders given (by default *Documents/AnovaCraft/Agent*), and
`--allow-scripts` (or `ANOVACRAFT_MCP_ALLOW_SCRIPTS=true`) offers
`run_script`. The second relays to the window's server (Settings ▸ AI
agents).

The program is `AnovaCraft.app/Contents/MacOS/AnovaCraft` on a Mac and
`AnovaCraft.exe` on Windows. A Claude Desktop entry for the first form:

```json
{
  "mcpServers": {
    "anovacraft": {
      "command": "/Applications/AnovaCraft.app/Contents/MacOS/AnovaCraft",
      "args": ["mcp", "--folder", "/Users/you/Documents/AnovaCraft/Agent"]
    }
  }
}
```

Claude Desktop also installs AnovaCraft as an extension:
`scripts/build-mcpb.sh` builds `anovacraft-<version>-<platform>.mcpb`, a
bundle with a small program of its own (`anovacraft-mcp`, the same
command line without `mcp`), and double-clicking it asks for the folders
to allow. On Linux, run `cargo run --release -p app-gui -- mcp …` from the
source, or build that small program with `cargo build --release -p app-mcp`.

### In the Mac App Store version

A Mac App Store app runs in Apple's sandbox, also when an assistant starts
it, and the sandbox opens a folder only after you confirm it in the
system's folder picker; a path in an assistant's configuration does not
count. So in the App Store version, `AnovaCraft mcp` works through the
app's window:

1. Set it up exactly as above (the same `command`, with `--folder` for each
   folder you want agents to use).
2. When the assistant starts it, it starts AnovaCraft's window in the
   background if it is not running (its window opens behind your other
   windows) and turns on the app's server for that run, even if
   Settings ▸ AI agents is off.
3. The first time it names a folder AnovaCraft has not been allowed to
   use, AnovaCraft shows **AI agent access**. **Allow…** opens the
   folder picker on that folder: click **Open** to confirm it. **Not now**
   skips it. Confirmed folders are added to Settings ▸ AI agents and stay
   allowed in later runs; a folder inside one already allowed is not asked
   about.
4. If the set-up has `--allow-scripts`, the same window asks once whether
   the assistant may run scripts. **Allow scripts** turns on Settings ▸ AI
   agents ▸ Let agents run scripts; **Don't allow scripts** is remembered,
   so it is not asked again (changing that setting yourself counts as your
   answer too).

![AI agent access: two folders an assistant's configuration names, each with Allow… and Not now, and the question about scripts](../images/agents-helper-folders.png)

Agents then work on the tables open in the window, as with the in-app
server: their changes appear there, data edits can be undone with Edit ▸ Undo, and the settings in
Settings ▸ AI agents (asking before file access, scripts) apply. AnovaCraft
must stay open while the assistant works. `AnovaCraft mcp connect` behaves
the same way, with no
folders.

## Shortcuts actions (iPad and Mac App Store)

The Shortcuts app lists these AnovaCraft actions. Each runs on the file you
pick. The actions are part of the app: on the iPad the system runs them in
the background; on a Mac, AnovaCraft starts (its window behind your other
windows) when it is not already running.

| Action | Result |
|---|---|
| **Describe Data** | the columns and summary statistics, as text |
| **Summarize Column** | the column's distribution report, as text |
| **Fit Linear Model** | the model report (response and comma-separated predictors), as text |
| **Compare Groups** | a measurement compared across a category column, as text |
| **Check Process Stability** | a control chart's report (individual values, or subgroup means and ranges) |
| **Correlate Columns** | the correlation report, as text |
| **Run Analysis** | any analysis, with its settings as JSON as in the [scripting reference](scripting.md); returns an AnovaCraft project to open with **Open File** |
| **Create Experiment Design** | a run sheet (CSV) for a factorial, screening or response-surface design; factors written as `Temperature 150 200, Time 10 30` |
| **Ask the AnovaCraft Manual** | the passages of these manuals that answer a question |

Siri knows *"Describe data with AnovaCraft"*, *"Design an experiment with
AnovaCraft"* and *"Ask the AnovaCraft manual"*.
