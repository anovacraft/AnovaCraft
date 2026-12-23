# Crash reports and recovery

AnovaCraft is built so that a fault in one part does not cost you your work.

## An analysis that fails

If an analysis stops on an internal error (a bug, rather than data it cannot
use), its report says **stopped with an internal error** and shows the
message in place of its sections. The rest of the program keeps running,
and the report keeps its settings, so it is saved with the project as it
was. It computes again whenever its data, row states or settings change.

## Crash reports

Each internal error, and anything that makes the program stop, writes a
short text file: what happened, where in the program, the version, and a
backtrace. The files go to

| System | Folder |
|---|---|
| macOS | `~/Library/Logs/AnovaCraft` |
| Windows | `%LOCALAPPDATA%\AnovaCraft\Logs` |
| Linux | `$XDG_STATE_HOME/anovacraft/logs` (normally `~/.local/state/anovacraft/logs`) |

Files for errors the program survived are named `analysis-error-…`, those
for stops `crash-…`; the newest 20 are kept. **Help ▸ Show crash reports**
opens the folder. The files contain no data from your tables.

## Recovery copies

About two seconds after you stop changing a project, AnovaCraft writes a
copy of it, on a background thread, as an ordinary project file in the
`Recovery` folder beside the settings file (for example
`~/Library/Application Support/Statistical Engine/Recovery` on macOS). The
copy holds everything the project file holds: data, row states, reports and
graphs, dashboards, notes, notebooks and project scripts. The window layout
is kept beside it. Row selections are left out, as they are when the
program decides whether a project has unsaved changes. The Script window's
text is kept the same way while it has changes not saved to a file.

Copies are also written at once, without waiting for the pause, when you
switch to another app, when the iPad app leaves the screen, and when you
close the program. While changes keep coming, a copy is written at least
every 30 seconds. A large project that takes longer to write waits longer
between copies (about ten times its writing time), so writing never takes
more than a small share of the computer's time. When nothing changes, no
copies are written.

If a copy cannot be written, for example because the disk is full, a message
says so and AnovaCraft tries again every 30 seconds.

Saving a project deletes its copy, and quitting normally deletes all of
them.

When AnovaCraft starts after a run that did not end normally (it crashed,
was forced to quit, or the computer lost power), it shows **Restore unsaved
work**. This happens even when you start it again straight away. The
window lists each project kept, the file it came from and when the copy was
written, and the Script window's text when it was kept:

- **Restore** opens the copies as projects with unsaved changes, with the
  tables and windows laid out as they were. Saving one writes to the file it
  came from; a project that had never been saved asks for a name. Kept
  Script window text opens in the Script window, linked to its file when it
  had one, with its changes unsaved.
  The old copies are deleted once AnovaCraft has written new ones of the
  restored work. If a report or tile in a copy cannot be read, a message
  names it and that copy is offered again at the next start. When several
  script texts were kept, the newest opens and the others are offered at the
  next start.
- **Discard** deletes the copies.
- **Decide later** keeps them and asks again at the next start.
- **Show crash report** (when the run ended in a crash) opens its report.

On the iPad the work comes back by itself, without asking, because iPadOS
often closes apps that are in the background. If the app stops while
opening it, the next start asks first.

A copy reflects the project as it was a few seconds before the end. Several
windows of the program running at once each keep their own copies and do
not offer each other's: each running program holds a lock on its own
recovery folder, and the operating system releases the lock when the
program ends, however it ends.
