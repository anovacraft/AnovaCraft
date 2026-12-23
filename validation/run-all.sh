#!/bin/sh
# Run every accuracy check and summarize it for the validation study.
#
#   ./validation/run-all.sh            # everything (about 15–30 min)
#   ./validation/run-all.sh --quick    # NIST suites, stress tests and black-box only (a few minutes)
#
# Writes validation/results/<version>-<platform>/:
#   records.jsonl     one line per comparison with a reference value
#   registry.json     the routines of docs/validation.md and the tests they cite
#   environment.json  version, commit, platform and toolchain of the run
#   rng-battery.tsv, rng-draws.tsv   p-values of the random-number battery
#   summary.json/.md  the figures the study quotes
# Exits non-zero when a test or a recorded check fails.
# Needs Rust and Python 3 (standard library only).
#
# The tests are compiled with the profile the platform's app ships with
# (dist on macOS, release elsewhere; VALIDATION_PROFILE overrides it), and the
# black-box suite runs inside the app executable itself (`--run-script`):
# the one this script builds with that profile, or the shipped one named by
# ANOVACRAFT_APP (for example the notarized
# AnovaCraft.app/Contents/MacOS/AnovaCraft).
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
cd "$root"

quick=0
[ "${1:-}" = "--quick" ] && quick=1
if [ "$(uname -s)" = Darwin ]; then default_profile=dist; else default_profile=release; fi
profile=${VALIDATION_PROFILE:-$default_profile}

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
platform="$(uname -s | tr '[:upper:]' '[:lower:]')-$(uname -m)"
out="$here/results/$version-$platform"
mkdir -p "$out"
records="$out/records.jsonl"
rm -f "$records"
: > "$records"
status=0

echo "== Engine tests (recording every reference comparison)"
export ANOVACRAFT_VALIDATION_OUT="$records"
if [ "$quick" = 1 ]; then
    cargo test --profile "$profile" -p stat-strd --no-fail-fast || status=1
    cargo test --profile "$profile" -p stat-core --test distribution_sweep --test rng_battery --no-fail-fast || status=1
else
    cargo test --profile "$profile" --workspace --exclude app-gui --no-fail-fast || status=1
fi
unset ANOVACRAFT_VALIDATION_OUT

echo "== Black-box suite inside the app executable"
if [ -n "${ANOVACRAFT_APP:-}" ]; then
    app=$ANOVACRAFT_APP
else
    cargo build --profile "$profile" -p app-gui || status=1
    app="${CARGO_TARGET_DIR:-$root/target}/${CARGO_BUILD_TARGET:+$CARGO_BUILD_TARGET/}$profile/app-gui"
fi
echo "   $app"
# The script saves its CSV next to itself; keep the committed copy (from the
# Mac App Store build) and move this run's results into the run folder.
bb="$root/blackbox-validation"
# The committed copy is moved aside first, so if this run cannot save, no
# results file exists and the audit fails instead of reading the old one.
rm -f "$out/blackbox-results.csv"
mv "$bb/AnovaCraft_Full_Validation.csv" "$out/.committed-blackbox.csv"
(cd "$bb" && "$app" --run-script anovacraft_validate_all.rhai) || status=1
mv "$bb/AnovaCraft_Full_Validation.csv" "$out/blackbox-results.csv" || status=1
mv "$out/.committed-blackbox.csv" "$bb/AnovaCraft_Full_Validation.csv"
python3 -I "$bb/audit_all.py" "$out/blackbox-results.csv" --records "$records" > "$out/blackbox-audit.txt" || status=1
tail -n 3 "$out/blackbox-audit.txt"
grep -q " 0 FAIL/ERROR | 0 MISSING" "$out/blackbox-audit.txt" || status=1

echo "== Black-box suite again, report numbers at full precision"
# The same script with full_precision(true) first, so report cells carry every
# computed digit instead of the rounded figures reports show.
full="$out/blackbox-full"
rm -rf "$full"
mkdir -p "$full"
{ echo 'try { full_precision(true); } catch { }'; cat "$bb/anovacraft_validate_all.rhai"; } > "$full/anovacraft_validate_all.rhai"
(cd "$full" && "$app" --run-script anovacraft_validate_all.rhai > run.txt) || status=1
python3 -I "$bb/audit_all.py" "$full/AnovaCraft_Full_Validation.csv" --full-precision --records "$records" \
    > "$out/blackbox-full-audit.txt" || status=1
tail -n 3 "$out/blackbox-full-audit.txt"
grep -q " 0 FAIL/ERROR | 0 MISSING" "$out/blackbox-full-audit.txt" || status=1

echo "== Second references for the black-box oracles"
# Oracle values against SciPy/statsmodels/mpmath and R (committed JSON; see
# validation/second-reference/README.md). Fails when two references disagree.
python3 -I "$here/second-reference/compare.py" --records "$records" --markdown "$out/second-reference.md" || status=1

echo "== Summary"
python3 -I "$here/tools/registry.py" docs/validation.md > "$out/registry.json" || status=1
commit=$(git rev-parse --short HEAD 2>/dev/null || echo unknown)
dirty=$(git status --porcelain 2>/dev/null | grep -qv '^??' && echo " (uncommitted changes)" || true)
rustc_version=$(rustc --version 2>/dev/null || echo unknown)
# Record the app's path relative to the repository (or just its file name),
# never an absolute path, which would name the machine's home folder.
case $app in
    "$root"/*) app_label=${app#"$root"/} ;;
    /*) app_label=$(basename "$app") ;;
    *) app_label=$app ;;
esac
app_sha256=$(python3 -I -c 'import hashlib, sys; print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())' "$app" 2>/dev/null || echo unknown)
python3 -I - "$out/environment.json" "$version" "$commit$dirty" "$platform" "$rustc_version" "$quick" "$profile" "$app_label" "$app_sha256" <<'PY'
import json, sys, datetime, platform, subprocess
path, version, commit, plat, rustc, quick, profile, app, app_sha256 = sys.argv[1:]

def os_name():
    if sys.platform == "darwin":
        v = subprocess.run(["sw_vers", "-productVersion"], capture_output=True, text=True).stdout.strip()
        return f"macOS {v}".strip()
    try:
        for line in open("/etc/os-release", encoding="utf-8"):
            if line.startswith("PRETTY_NAME="):
                return line.split("=", 1)[1].strip().strip('"') + " (Linux)"
    except OSError:
        pass
    return platform.platform()

def cpu_name():
    if sys.platform == "darwin":
        return subprocess.run(["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True).stdout.strip()
    try:
        for line in open("/proc/cpuinfo", encoding="utf-8"):
            if line.startswith("model name"):
                return line.split(":", 1)[1].strip()
    except OSError:
        pass
    return platform.processor()

json.dump({
    "version": version, "commit": commit, "platform": plat, "rustc": rustc,
    "profile": profile, "app": app, "app_sha256": app_sha256,
    "os": os_name(), "cpu": cpu_name(),
    "python": platform.python_version(), "date": datetime.date.today().isoformat(),
    "scope": "quick (NIST suites, stress tests and black-box)" if quick == "1" else "full",
}, open(path, "w"), indent=1)
PY
python3 -I "$here/tools/summarize.py" "$out" || status=1
exit $status
