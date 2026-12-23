#!/bin/sh
# Run the black-box validation suite headless against the current source and
# audit its output. Needs Rust and Python 3 (standard library only).
#   ./blackbox-validation/run.sh
# Writes this run's results to AnovaCraft_Full_Validation.csv in this folder
# (replacing the committed copy) and prints the audit; exits non-zero when any
# check fails or the results could not be saved.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
cd "$here/.."
python3 -I "$here/test_audit.py" -q
cargo build --release -p stat-script --bin anovacraft-run
target=${CARGO_TARGET_DIR:-target}
case $target in /*) ;; *) target="$PWD/$target" ;; esac
runner="$target/${CARGO_BUILD_TARGET:+$CARGO_BUILD_TARGET/}release/anovacraft-run"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$here"
# The results go to a fresh file, so a failed save can never leave the
# committed CSV to be audited as this run's.
"$runner" anovacraft_validate_all.rhai "$work/results.csv"
python3 -I audit_all.py "$work/results.csv" | tee "$work/audit.txt"
cp "$work/results.csv" AnovaCraft_Full_Validation.csv
grep -q " 0 FAIL/ERROR | 0 MISSING" "$work/audit.txt"
