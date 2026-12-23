#!/usr/bin/env python3
"""Summarize a validation run.

Reads the JSON-lines records written by the test suite
(`stat_core::accuracy::record`) and by the black-box audit
(`blackbox-validation/audit_all.py --records`), groups them by the test file
that made them and by the routines of docs/validation.md that name that file,
and writes:

  summary.json  every figure the validation study quotes, machine-readable
  summary.md    the same as readable tables

    python3 -I validation/tools/summarize.py RUN_DIR

RUN_DIR holds records.jsonl, registry.json and environment.json (written by
validation/run-all.sh). Standard library only. Exit status 1 when any recorded
check failed.
"""
import json
import math
import statistics
import sys
from collections import defaultdict
from pathlib import Path

MAX_LRE = 15.0
# The black-box suite is described in prose in docs/validation.md, not in a table.
BLACKBOX_AREA = "Independent black-box validation"


def number(v):
    if isinstance(v, (int, float)):
        return float(v)
    return {"NaN": math.nan, "Infinity": math.inf, "-Infinity": -math.inf}.get(v)


def lre(computed, reference):
    """Log relative error, as stat_core::accuracy::log_relative_error."""
    if computed is None or reference is None:
        return None
    if computed == reference:
        return MAX_LRE
    if not (math.isfinite(computed) and math.isfinite(reference)):
        return 0.0
    err = abs(computed) if reference == 0 else abs((computed - reference) / reference)
    return MAX_LRE if err == 0 else max(0.0, min(MAX_LRE, -math.log10(err)))


def required(reference, allowed):
    if allowed is None or reference is None:
        return None
    if not allowed > 0:
        return MAX_LRE
    scale = 1.0 if reference == 0 or not math.isfinite(reference) else abs(reference)
    return max(0.0, min(MAX_LRE, -math.log10(allowed / scale)))


def load_records(path):
    out = []
    with open(path, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            line = line.strip()
            if not line:
                continue
            try:
                r = json.loads(line)
            except json.JSONDecodeError as e:
                raise SystemExit(f"{path}:{n}: not JSON ({e})")
            c, ref = number(r.get("computed")), number(r.get("reference"))
            r["lre"] = lre(c, ref)
            r["required_lre"] = required(ref, number(r.get("allowed")))
            r.setdefault("layer", "unit and integration tests")
            out.append(r)
    return out


def group_stats(records):
    lres = [r["lre"] for r in records if r["lre"] is not None]
    margins = [r["lre"] - r["required_lre"] for r in records if r["lre"] is not None and r["required_lre"] is not None]
    return {
        "checks": len(records),
        "pass": sum(1 for r in records if r["pass"]),
        "fail": sum(1 for r in records if not r["pass"]),
        "min_lre": round(min(lres), 2) if lres else None,
        "median_lre": round(statistics.median(lres), 2) if lres else None,
        "min_margin": round(min(margins), 2) if margins else None,
    }


def source_key(source):
    # Test files are recorded by file!(); Windows writes backslashes.
    return source.replace("\\", "/")


def main():
    run = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    records = load_records(run / "records.jsonl")
    registry = json.loads((run / "registry.json").read_text(encoding="utf-8"))["routines"]
    env_path = run / "environment.json"
    environment = json.loads(env_path.read_text(encoding="utf-8")) if env_path.exists() else {}

    by_source = defaultdict(list)
    for r in records:
        by_source[source_key(r["source"])].append(r)
    by_layer = defaultdict(list)
    for r in records:
        by_layer[r["layer"]].append(r)

    # Map each recorded test file to the routines (and menu areas) that cite
    # it: by its exact path when any routine names the file, otherwise by a
    # cited folder (the NIST suite, the black-box folder).
    def exact(test, source):
        return source == test

    def within(test, source):
        return source.startswith(test.rstrip("/") + "/")

    by_section = defaultdict(list)
    routines_with_records = set()
    unregistered = []
    for source, recs in by_source.items():
        hits = [i for i, r in enumerate(registry) if any(exact(t, source) for t in r["tests"])]
        if not hits:
            hits = [i for i, r in enumerate(registry) if any(within(t, source) for t in r["tests"])]
        sections = {registry[i]["section"] for i in hits}
        if source.startswith("blackbox-validation"):
            sections.add(BLACKBOX_AREA)
        elif not hits:
            unregistered.append(source)
        routines_with_records.update(hits)
        for section in sections:
            by_section[section].extend(recs)

    kinds = defaultdict(int)
    for routine in registry:
        # Each routine once, under the kind its method cell states first.
        text = " ".join(str(routine.get(k) or "") for k in ("validation", "method")).lower()
        found = sorted((text.find(k.lower()), k) for k in routine["kinds"] if k.lower() in text)
        kinds[found[0][1] if found else (routine["kinds"] or ["not stated"])[0]] += 1

    summary = {
        "environment": environment,
        "totals": group_stats(records),
        "layers": {k: group_stats(v) for k, v in sorted(by_layer.items())},
        "sections": {k: group_stats(v) for k, v in sorted(by_section.items())},
        "sources": {k: group_stats(v) for k, v in sorted(by_source.items())},
        "registry": {
            "routines": len(registry),
            "routines_with_recorded_checks": len(routines_with_records),
            "reference_kinds": dict(sorted(kinds.items())),
            "routines_without_kind": [r["routine"] for r in registry if not r["kinds"]],
            "routines_without_test_path": [r["routine"] for r in registry if not r["tests"]],
        },
        "unregistered_sources": sorted(unregistered),
        "failures": [
            {k: r.get(k) for k in ("source", "quantity", "computed", "reference", "allowed", "lre", "required_lre")}
            for r in records if not r["pass"]
        ],
    }
    (run / "summary.json").write_text(json.dumps(summary, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    (run / "summary.md").write_text(markdown(summary), encoding="utf-8")

    t = summary["totals"]
    print(f"{t['checks']} checks: {t['pass']} pass, {t['fail']} fail; "
          f"minimum LRE {t['min_lre']}, median {t['median_lre']}; "
          f"{summary['registry']['routines_with_recorded_checks']} of {summary['registry']['routines']} "
          f"routines have recorded checks")
    print(f"Wrote {run / 'summary.md'} and {run / 'summary.json'}")
    return 1 if t["fail"] else 0


def table(rows, first):
    out = [f"| {first} | Checks | Pass | Fail | Min LRE | Median LRE | Min margin |", "|---|---:|---:|---:|---:|---:|---:|"]
    for name, s in rows:
        cells = [s["checks"], s["pass"], s["fail"], s["min_lre"], s["median_lre"], s["min_margin"]]
        out.append(f"| {name} | " + " | ".join("–" if c is None else str(c) for c in cells) + " |")
    return "\n".join(out)


def markdown(s):
    env = s["environment"]
    lines = ["# Validation run summary", ""]
    if env:
        lines += [
            f"Version {env.get('version', '?')}, commit `{env.get('commit', '?')}`, "
            f"{env.get('platform', '?')}, {env.get('rustc', '?')}, run {env.get('date', '?')}.", ""]
    t = s["totals"]
    lines += [
        f"**{t['checks']} recorded checks: {t['pass']} pass, {t['fail']} fail.** "
        f"Minimum LRE {t['min_lre']}, median {t['median_lre']}. "
        "LRE is the log relative error (about the number of matching significant digits, capped at 15); "
        "the margin is the achieved LRE less the LRE the test requires. "
        "Tests that compare a whole vector or matrix on one common scale (spectra, curves, loadings) "
        "accept elements near zero with no relative digits, so their minimum LRE can be 0 "
        "while every element is within its tolerance.", "",
        "## By evidence layer", "", table(sorted(s["layers"].items()), "Layer"), "",
        "## By area of the validation record", "",
        "A check counts in every area whose routines cite its test file.", "", table(sorted(s["sections"].items()), "Area"), "",
        "## By test file", "", table(sorted(s["sources"].items()), "Test file"), "",
        "## Coverage of the validation record", "",
        f"{s['registry']['routines_with_recorded_checks']} of {s['registry']['routines']} routines in "
        "`docs/validation.md` cite a test file that recorded checks in this run.", "",
        "| Reference kind | Routines |", "|---|---:|",
    ]
    lines += [f"| {k} | {v} |" for k, v in s["registry"]["reference_kinds"].items()]
    if s["unregistered_sources"]:
        lines += ["", "Test files that recorded checks but are not cited in `docs/validation.md`:", ""]
        lines += [f"- `{x}`" for x in s["unregistered_sources"]]
    if s["failures"]:
        lines += ["", "## Failures", "", "| Test file | Quantity | Computed | Reference | LRE | Required |", "|---|---|---:|---:|---:|---:|"]
        for f in s["failures"]:
            lines.append(f"| {f['source']} | {f['quantity']} | {f['computed']} | {f['reference']} | {f['lre']} | {f['required_lre']} |")
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    sys.exit(main())
