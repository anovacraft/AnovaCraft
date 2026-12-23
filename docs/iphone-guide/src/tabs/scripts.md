# Scripts

The third tab is for automating work. Scripts are written in Rhai, a small
language that looks a little like JavaScript; the
[Reference Manual](../../../iphone-manual/src/more/scripts.md) has the
whole language and every function.

## Record actions

Tap **Record actions**, then work as usual: open data, run analyses,
change rows. A dot on the tab shows a recording is on. Tap **Stop
recording** and the steps you took open as a script that repeats them.

## Scripts

- **New script** opens the editor. **Open from Files** copies a `.rhai`
  file into your scripts. **Run script over a folder** runs one script on
  every data file in a folder and collects the results.
- Your scripts are listed below. Tap one to open it; touch and hold it to
  **Run** it or keep it in a project; swipe left to delete it.
- **Kept in** a project: scripts saved inside a project file travel with
  it. Touch and hold one to choose **Offer to run on open**; when the
  project next opens, you choose **Run**, **Show in Scripts** or **Don't
  run**.

## The editor

The title shows **Runs on** and the table the script treats as the
current one; with several tables open, tap it to choose another. The
play button runs the script and shows what it printed below; touch and
hold it for **Run selection**. The square stops a long run. The **⋯** menu
has **Find and replace**, folding, showing and clearing the output,
**Save**, **Save as…**, **Keep in project…** and **Share…**.

## Notebooks

A notebook mixes text cells and code cells. Code cells run one at a time
(or all at once) on the open tables and share their variables, and each
shows its output under it: printed lines, a table, or the reports it
made. **New notebook** asks which open project it belongs to. Notebooks
in a project file are saved with it.

## Formula columns

**New formula column** asks for a table, then adds a column whose values come from a formula of
other columns, such as `Weight / Height ** 2`. The formula editor lists
the columns and functions you can use, shows how the formula reads, and
previews the first values. Formula columns recompute when the data
change.
