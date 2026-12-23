# Second references

The black-box oracles in `blackbox-validation/` (`build_oracle*.py`) are
hand-written Python standard-library solvers, and the expected values in
`anovacraft_validate_all.rhai` were typed in by hand. Each was a single
reference: an error in it could hide an error in the engine, or flag a correct
engine as wrong. This folder recomputes every value it can with established
software, from different code, on the same inputs, and flags every pair of
references that disagree.

| File | What it is |
|---|---|
| `blackbox_python.py` | Recomputes the oracle values with SciPy, statsmodels, scikit-learn, lifelines and NumPy, and the closed forms with mpmath at 50 digits. Writes `blackbox_python.json` and the oracle inputs `blackbox_inputs.json` |
| `blackbox_r.R` | The same values from R (stats, survival, MASS, nnet, lme4, psych; mcr when installed adds Passing–Bablok and Deming). Reads `blackbox_inputs.json`, writes `blackbox_r.json` |
| `compare.py` | Compares each oracle value with every second reference (standard library only). Writes `comparison.md` |
| `comparison.md` | The latest comparison, value by value |
| `../../blackbox-validation/oracle_corrections.json` | Oracle values the second references showed to be wrong, with the corrected value, the reason and the references that settled it. `audit_all.py` scores the engine against the corrected values; the oracle files keep their original numbers |

## Running

```sh
pip install scipy statsmodels scikit-learn mpmath lifelines pandas
python3 validation/second-reference/blackbox_python.py      # about 3 minutes
Rscript validation/second-reference/blackbox_r.R            # seconds
python3 validation/second-reference/compare.py --markdown validation/second-reference/comparison.md
```

R packages: `install.packages(c("jsonlite", "survival", "MASS", "nnet", "lme4", "psych", "mcr"))`.
The committed JSON files were made with the versions listed in their `tools`
entry; `./validation/run-all.sh` runs only `compare.py` (standard library), so
the harness needs neither R nor SciPy.

## Agreement rule

Two references agree when their log relative error (digits in common) is at
least 9 for closed forms and at least 6 for values from iterative solvers
(GLM, mixed models, nonlinear least squares, survival and time-series
likelihoods), the study's acceptance rule for iterative estimators. A source
whose own stopping rule is looser says so with a `needed` field (SciPy's and
lifelines' Weibull fits stop near 1e-6, so they need 5). A zero value is scored
by absolute difference.

## What the second references found

Four errors in the first references, none in the engine (details in
`oracle_corrections.json`):

- **Ordinal logistic standard error.** The oracle took it from a finite-difference
  Hessian (step 1e-6) that keeps only about three digits; re-running the oracle
  under another Python gives a different third digit. A 40-digit mpmath Hessian,
  statsmodels and R's `polr` agree on 0.621180 to 8 digits, which is what
  AnovaCraft reports. The black-box check's 2e-3 tolerance had hidden the error.
- **Pharmacokinetic terminal half-life.** The oracle assumed an exact 4-hour
  half-life, but the data's last concentration (0.4 at 24 h) gives 5.0909 h over
  the last four points. The black-box audit already carried this correction inline.
- **Noise level constant.** The oracle used 1.4826 for 1/Φ⁻¹(0.75)
  (= 1.482602…), an error in the sixth digit.
- **Grubbs p-value.** The value typed into the black-box script was wrong in the
  seventh digit (its 1e-5 tolerance hid it); the engine's value equals
  2n·P(T > t) to 15 digits by SciPy and 50-digit mpmath.

Values with no second reference yet are listed at the end of `comparison.md`:
mostly exact constants of the signal, table and formula checks (counts, sums,
positions), plus Passing–Bablok (R's mcr package, run on a machine that has it)
and the Bailer standard error (a formula with no library implementation).
