#!/usr/bin/env bash
# Build the validation study (Help ▸ Validation study) into
# crates/app-gui/assets/manuals/validation-study.pdf.
#
#   ./scripts/build-validation-paper.sh                       # typeset the committed tables
#   ./scripts/build-validation-paper.sh validation/results/1.0.0-linux-x86_64 [more runs…]
#
# With run folders (written by ./validation/run-all.sh), the tables and figures
# in docs/validation-paper/generated/ are regenerated first; the first run is
# the one the paper reports, further runs (other platforms) fill the platform
# table. Commit docs/validation-paper/generated and the two files written to
# crates/app-gui/assets/manuals (the test validation_study_is_for_this_version
# fails once Cargo.toml's version is newer than the study's).
#
# Typesets with tectonic when it is installed, otherwise with pdflatex
# (TeX Live: latex-base, latex-recommended, latex-extra, fonts-recommended).
set -euo pipefail
cd "$(dirname "$0")/.."

paper=docs/validation-paper
out=crates/app-gui/assets/manuals
if [ "$#" -gt 0 ]; then
    python3 -I validation/tools/paper_tables.py "$@" --out "$paper/generated"
fi

# The body (everything before \appendix) must stand on its own: it names no
# project file or folder, which belong in the replication appendix.
if sed -n '1,/^\\appendix/p' "$paper/validation-study.tex" | grep -v '^%' |
    grep -nE '(crates/|docs/|blackbox-validation|validation/|validation\.md|\.rs\b|\.py\b|\.rhai\b|\.sh\b)'; then
    echo "The paper's body names project files (above); move them to Appendix A." >&2
    exit 1
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -R "$paper"/. "$work"/
# Reproducible PDF: dates and IDs from the commit, not the clock.
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct 2>/dev/null || date +%s)}
export FORCE_SOURCE_DATE=1
if command -v tectonic > /dev/null; then
    (cd "$work" && tectonic --keep-logs validation-study.tex)
else
    for _ in 1 2 3; do
        (cd "$work" && pdflatex -interaction=nonstopmode -halt-on-error validation-study.tex > build.log) || {
            tail -n 40 "$work/build.log"
            exit 1
        }
    done
    if grep -q "There were undefined references" "$work/validation-study.log"; then
        grep "undefined" "$work/validation-study.log" | head
        exit 1
    fi
fi
mkdir -p "$out"
cp "$work/validation-study.pdf" "$out/validation-study.pdf"
sed -n 's/.*\\newcommand{\\vVersion}{\(.*\)}.*/\1/p' "$paper/generated/numbers.tex" > "$out/validation-study-version.txt"
ls -lh "$out/validation-study.pdf"
echo "version $(cat "$out/validation-study-version.txt")"
