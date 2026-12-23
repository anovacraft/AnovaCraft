# Keeping the manuals current

AnovaCraft has two manuals, both mdBooks in the repository that change in
the same pull request as the code they describe, so they never fall behind
a release:

- this **Reference Manual** (`docs/manual`), the detailed one for power
  users: every option, report section, method and script function;
- the **Quick Guide** (`docs/guide`), for people new to the app or to
  statistics: one page per menu describing every item in plain language,
  plus a first walk-through, a "which analysis do I need?" chooser and a
  glossary. Each entry links to the Reference Manual page with the
  details. Its pictures (named `guide-*`) are in `docs/guide/src/images`.

The iPhone app has two books of its own, written for the phone's tabs,
forms and gestures rather than the desktop's menus and dialogs (see
[The iPhone books](#the-iphone-books)):

- the **iPhone Quick Guide** (`docs/iphone-guide`): a first analysis,
  getting around, the four tabs, working in a project, one page per
  analysis menu and the glossary;
- the **iPhone Reference Manual** (`docs/iphone-manual`): every screen,
  menu and gesture in detail, with a page per analysis menu listing every
  form field.

## The rule

Any change a user can see updates the manual page that describes it, in the
same pull request. That includes:

- a new analysis, report section, option, dialog setting, menu item or file
  format: add or extend its page;
- a change to something already finished, such as a renamed menu item, a
  new default, a different layout or a removed option: correct every page
  that mentions it, and replace or re-mark any screenshot it makes wrong;
- a feature leaving the [Coming soon](../manual/src/analyses/coming-soon.md) page: move
  it to its own page;
- a menu item added, renamed or moved: its entry on the Quick Guide's page
  for that menu (`docs/guide/src/menus/<menu>.md`), in **bold**, in a sentence
  or two of plain language;
- a change an iPhone user can see (a screen, menu, gesture or form): the
  iPhone books' page that describes it.

`FEATURES.md` (the terse list of what the app does) changes in the same pull
request too; the manual is the explanation, `FEATURES.md` the inventory.

## How it is enforced

- **CLAUDE.md** states the rule, so every coding session follows it.
- The **pull request template** has a manual checkbox.
- **CI** builds both manuals on every pull request and checks them: a
  missing page or include, a link to a page that does not exist, an image
  that is not in `images/`, a picture whose proportions are not a window's
  (5:4 to 2:1) or whose size is forced, or a screenshot marker missing from
  the checklist fails the build. It also warns when a pull request
  changes user-facing code (`crates/app-gui`, `crates/app-model`,
  `crates/stat-script`) or `FEATURES.md` without touching either manual,
  `docs/formulas.md` or `docs/scripting.md`, and when it changes the iPhone
  app (`apple/AnovaCraftPhone`, `crates/app-agent/src/phone`,
  `crates/app-agent/src/forms`) without touching the iPhone books. A warning
  is a prompt to check, not a failure: internal refactors need no manual
  change. The iPhone books' pictures must be the phone's screen, upright.
- The test `embedded_manuals_match_their_sources` fails when either book
  changed without its PDF being rebuilt (see below).
- The GUI test `quick_guide_names_every_menu_item` (run with the other
  tests) opens every menu of the running app and fails if the Quick Guide
  does not name one of its items.

## Where things go

| What | Where |
|---|---|
| Pages | `docs/manual/src/<part>/<page>.md` |
| Table of contents | `docs/manual/src/SUMMARY.md` |
| Quick Guide pages | `docs/guide/src/menus/<menu>.md` and the pages beside it |
| Screenshots | `docs/manual/src/images/<id>.png`, rendered by `scripts/capture-manual-shots.sh` (see [Screenshots](screenshots.md)) |
| iPhone books | `docs/iphone-guide/src`, `docs/iphone-manual/src`; pictures in each book's `src/images`, taken by `scripts/capture-iphone-shots.sh` |
| Formula function reference | `docs/formulas.md` (included here, not copied) |
| Script API reference | `docs/scripting.md` (included here, not copied) |

## The PDFs in the app

Help ▸ Quick guide and Help ▸ Reference manual open PDFs of the two books
that are built into the app (`crates/app-gui/assets/manuals`, embedded with
`include_bytes!`, so every build carries them); the iPhone app's Manual tab
opens PDFs of the two iPhone books, built into the iPhone and iPad library
only. After changing any of the four books, `docs/formulas.md` or
`docs/scripting.md`, rebuild them:

```sh
./scripts/build-manual-pdfs.sh
```

It builds the books with mdBook, prints each to a PDF with a title page,
linked contents, in-document chapter links and a bookmark outline
(`scripts/book-pdf.mjs`, which needs Node with Playwright's Chromium), and
re-encodes the screenshots as JPEG at most 1100 pixels wide (quality 0.65;
`MANUAL_IMAGE_WIDTH` and `MANUAL_JPEG_QUALITY` change that). It also writes
`docs-stamp.txt`, a hash of every source file of the books
(`scripts/manual-stamp.mjs`). Commit the files it writes.

The test `embedded_manuals_match_their_sources` (run with the other tests)
computes the same hash and fails when the Markdown changed but the PDFs were
not rebuilt. When two branches both rebuilt the PDFs, resolve the merge by
running the script again on the merged sources.

Help ▸ Validation study opens a third PDF, built separately from LaTeX
source: see [Validation study](validation-study.md).

## Previewing

Install mdBook once, then serve the book with live reload:

```sh
cargo install mdbook
mdbook serve docs/manual --open   # the Reference Manual
mdbook serve docs/guide --open    # the Quick Guide
mdbook serve docs/iphone-guide --open
mdbook serve docs/iphone-manual --open
```

`scripts/check-manual.sh` runs the same checks as CI.

## The iPhone books

The iPhone books describe what an iPhone user sees: tabs, pages, ⋯ menus,
sheets and touch gestures, never desktop menus, dialogs or right-clicks.
They share the desktop books' facts but not their wording.

- **Form pages are generated.** The pages listing every analysis form's
  fields (`docs/iphone-manual/src/analyses/<menu>.md`,
  `analyses/design-list.md` and `data/operations.md`) are written from the
  engine's form descriptions (`crates/app-agent/src/forms/manual.rs`). The
  test `iphone_manual_lists_every_form` fails when a form changes and the
  pages do not; rewrite them with
  `ANOVACRAFT_WRITE_DOCS=1 cargo test -p app-agent --lib iphone_manual_lists_every_form`.
  Edit the form (its label, help or choices), not the generated page.
- **Shared references.** The formula and script references are
  `docs/formulas.md` and `docs/scripting.md` from their `iphone` anchors
  on, which leave out the desktop windows' own sections.
- **Pictures.** `scripts/capture-iphone-shots.sh` (on a Mac with Xcode)
  builds the app for the iPhone Simulator, opens each screen with the
  screenshot tour (`-demoSample`, `-demoScreen`), scales the shots to 590
  pixels wide and writes them to both books' `src/images`.
- **Search.** The Manual tab's search covers only the iPhone books
  (`app_model::manual_search::phone_manual_index`, the `books: "iphone"`
  argument of the `search_manual` tool).

## Style

- Write for someone using the app, not building it: what to click, what they
  get, what it means.
- Use the app's own labels in **bold**, and menu paths as Menu ▸ Item.
- In the Quick Guide, write for someone who has never taken a statistics
  course: what the item is for and when to reach for it, in everyday words;
  leave options and formulas to the Reference Manual.
- Name the published method and, where useful, the sample dataset to try.
- Follow the project's clean-room naming: standard statistical terms only.

## Knowledge pack for chat assistants

`knowledge-pack/` (in the public repository; built locally here and not
tracked, since it is generated) holds Markdown files that a user can give any web chat
assistant so it can answer questions about AnovaCraft: an `llms.txt` index, a
short `00-essentials.md`, and seven files covering the overview and glossary,
menus and features, this manual, the validation record, design conventions, a
code map built from doc comments, and the development guide, plus
`anovacraft-knowledge-pack.md`, which holds all seven in one self-contained
file for assistants that take a single upload. The files are
generated from FEATURES.md, both manuals, `docs/validation.md`, CLAUDE.md,
ROADMAP.md and the crates' doc comments; never edit them by hand.

```sh
python3 scripts/build-knowledge-pack.py          # regenerate
python3 scripts/build-knowledge-pack.py --check  # is it current?
python3 scripts/build-knowledge-pack.py --zip knowledge-pack.zip  # also zip it
```

`scripts/export-public.sh` builds the pack into every public release
snapshot, so it always matches the released documentation. Build it here
only to try it with an assistant.

## Licence notices

`THIRD-PARTY-NOTICES.txt` at the repository root holds the copyright notices
and licence texts of everything the shipped programs contain that
AnovaCraft's authors did not write: the bundled fonts, icons and lexicon, and
every Rust crate compiled into the app, `anovacraft-run` or the web viewer
(on macOS, Windows and WebAssembly). The app and `anovacraft-run` embed it,
the macOS and Windows build scripts copy it beside the program, and Publish
as web app… writes it beside the viewer in the published folder. It is
generated from Cargo.lock and the crates' own licence files (crates that ship
none get the standard text from `scripts/licences/`); never edit it by hand.

```sh
python3 scripts/build-notices.py          # regenerate after changing dependencies
python3 scripts/build-notices.py --check  # is it current?
```

The test `third_party_notices_match_cargo_lock` fails when Cargo.lock changes
without the file being rebuilt. A new bundled font, icon set or data file gets
an entry in the script's `ASSETS` list, with its licence file in the
repository.
