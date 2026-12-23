# Rebuilding the validation study

The paper's source is `docs/validation-paper/validation-study.tex`. Every
number in its results comes from `docs/validation-paper/generated/`, which
is written from a validation run:

```sh
./validation/run-all.sh                     # every test, recording each comparison
./scripts/build-validation-paper.sh validation/platform-runs/<version>-linux-x86_64 \
    validation/platform-runs/<version>-darwin-arm64 …
```

The first run folder is the one the paper reports (it must hold the
`registry.json` that `run-all.sh` writes); further folders (other
platforms) fill the platform tables. Copy each run's
`validation/results/<version>-<platform>/` into `validation/platform-runs/`
with `records.jsonl` compressed (`gzip -9`) and commit it, so the paper can be
rebuilt. The build stops if the body of the paper (everything before the
appendices) names a project file or folder. The script typesets with Tectonic when it is installed and
otherwise with `pdflatex` (TeX Live), and writes
`crates/app-gui/assets/manuals/validation-study.pdf` and
`validation-study-version.txt`. Commit both with the generated tables. The
test `validation_study_is_for_this_version` fails when `Cargo.toml`'s
version is newer than the version the embedded study reports, so every
release carries a study regenerated for it.
