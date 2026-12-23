# Validation harness

One command runs every accuracy check in AnovaCraft and summarizes the
results for the validation study:

```sh
./validation/run-all.sh            # whole engine test suite + black-box suite
./validation/run-all.sh --quick    # NIST suites + black-box suite only
```

It needs Rust and Python 3 (standard library only) and writes
`validation/results/<version>-<platform>/`:

| File | What it holds |
|---|---|
| `records.jsonl` | One line per comparison of a computed value with a reference value |
| `registry.json` | Every routine in `docs/validation.md`: area, reference kinds, reference data, tolerance and the test files it cites |
| `environment.json` | Version, commit, platform, Rust and Python versions, date, scope |
| `blackbox-results.csv`, `blackbox-audit.txt` | This run's black-box output and its audit |
| `blackbox-full/`, `blackbox-full-audit.txt` | The same at full precision |
| `summary.json`, `summary.md` | Checks, passes, failures, minimum and median LRE and the smallest margin, by evidence layer, by area of the validation record and by test file; routines without a stated reference kind or test path |

The script exits non-zero when a test fails or a recorded check misses its
tolerance. Results are not committed (see `results/.gitignore`); the study's
tables are generated from a run on the release build's platforms.

## Windows

A Windows machine needs no Rust toolchain. On Linux, from a checkout at
`/AnovaCraftValidation` (the tests find their data through paths fixed at
build time, which Windows reads as `\AnovaCraftValidation` on the current
drive), run

```sh
git worktree add --detach /AnovaCraftValidation HEAD   # if needed
cd /AnovaCraftValidation && ./scripts/build-windows-validation-kit.sh
```

It needs the MinGW-w64 cross compiler (`apt install gcc-mingw-w64-x86-64
g++-mingw-w64-x86-64`) and `rustup target add x86_64-pc-windows-gnu`, and
writes `dist/AnovaCraft-<version>-windows-validation-kit-part<i>-of-<n>.zip`
(zips of at most `KIT_PART_MB`, default 200 MB, that extract into one
folder): the sources and
test data, every test program, the application (`AnovaCraft.exe`, which
runs the black-box suite with `--run-script`), and
`run-validation.cmd` / `run-validation.ps1` with a `README.txt`. On Windows,
extract every part to `C:\` so the folder is `C:\AnovaCraftValidation`,
install Python 3 and
double-click `run-validation.cmd`. It writes the same results folder as
`run-all.sh` (`validation\results\<version>-windows-x86_64`) and a zip of it
on the Desktop; unzip that into `validation/platform-runs/` and pass the
folder to `paper_tables.py` with the others.

## Where the records come from

- **Engine tests.** `run-all.sh` sets `ANOVACRAFT_VALIDATION_OUT` to the records
  file and runs `cargo test --workspace --exclude app-gui`. Tests that compare
  with an outside reference call `stat_core::accuracy::record_value` (or
  `record_values`) beside their assertion. The call records; it never asserts,
  so a failing check is still recorded with the accuracy it reached. Without
  the variable it does nothing.
- **Black-box suite.** `blackbox-validation/anovacraft_validate_all.rhai` runs
  through the headless script runner, and `audit_all.py --records` appends
  its direct-function and report checks. The suite runs twice. As published,
  report checks compare values as the reports display them (4–6 significant
  figures), so their LRE is limited by display rounding (layer
  `report (display-rounded)`). A second run puts `full_precision(true)` at the
  top of the script, so report cells carry the exact computed values (layer
  `report (full precision)`); there the LRE is limited by the engine and by
  how many digits the reference value has.
- **Second references.** `second-reference/compare.py --records` scores every
  black-box oracle value against the same quantity recomputed by SciPy,
  statsmodels, scikit-learn, lifelines, mpmath and R
  (`second-reference/blackbox_python.json`, `blackbox_r.json`, committed) and
  appends the comparisons (layer `reference agreement`; computed = the oracle,
  reference = the second source). Oracle values found wrong are corrected in
  `blackbox-validation/oracle_corrections.json`. See
  `second-reference/README.md`.

Recorded today: the NIST StRD suites (univariate, ANOVA, linear and all 27
nonlinear problems from both starts) and the shared comparison helpers of 37
reference-test files (R, SciPy, statsmodels, scikit-fda, lifelines, BayesFactor
and others; see `docs/validation.md`). Also recorded: scikit-learn comparisons of
trees, support vector machines, Gaussian processes, partial least squares,
the elastic net and neural networks (`crates/stat-predictive/tests`); seeded
reproducibility of the stochastic routines (forests, boosting, networks,
Gaussian-process starts, cross-validation folds, NUTS, multiple imputation,
bootstrap), each repeated value recorded with an allowed error of 0; and
simulation checks of coverage and bias (NUTS calibration, multiple
imputation, bootstrap intervals), recorded against the nominal level or the
true value with the Monte Carlo allowance as the allowed error. Also recorded: the second references of `second-reference/` and the
reference tests that closed the record's known gaps (k-means, LOESS, kernel
densities, graph polynomial bands, optimal designs, probit, Deming and shelf
life). Unit tests inside `src/` files are not recorded yet.

## Record format

Each line of `records.jsonl` is a JSON object:

| Field | Meaning |
|---|---|
| `source` | The test file (`file!()`), or `blackbox-validation/<suite or test>` |
| `quantity` | What was compared, for example `NIST Longley B3 estimate` |
| `computed` | AnovaCraft's value |
| `reference` | The reference value |
| `allowed` | Largest absolute difference the test accepts (`null` when the black-box suite does not state it) |
| `lre` | Log relative error, `−log₁₀(|c − r| / |r|)` (absolute when `r = 0`), in [0, 15] |
| `required_lre` | The LRE that `allowed` corresponds to at this reference value |
| `pass` | Whether the difference is within `allowed` |
| `layer` | Black-box and second-reference records only: `direct`, `report (display-rounded)`, `report (full precision)` or `reference agreement` |

Non-finite numbers are written as the strings `"NaN"`, `"Infinity"` and
`"-Infinity"`. The summary recomputes `lre` and `required_lre` from the values,
so every line is scored the same way.

## Adding a check

In a reference test, record each comparison where it is asserted:

```rust
fn close(got: f64, want: f64, rel: f64, what: &str) {
    stat_core::accuracy::record_value(file!(), what, got, want, rel * want.abs());
    assert!((got - want).abs() <= rel * want.abs(), "{what}: {got} vs {want}");
}
```

Pass the absolute error the assertion allows, so the record and the test agree
on pass or fail. Make sure `docs/validation.md` cites the test file, or the
summary lists it under "not cited".
