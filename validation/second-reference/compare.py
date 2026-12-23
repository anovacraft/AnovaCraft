#!/usr/bin/env python3
"""Compare the black-box oracles with their second references and flag every
case where two references disagree.

    python3 validation/second-reference/compare.py [--records records.jsonl] [--markdown out.md]

Reads blackbox-validation/reference_oracle*.json (the first references, from the
hand-written standard-library oracles), the DIRECT expected values in
blackbox-validation/AnovaCraft_Full_Validation.csv (typed into the black-box
script), and every validation/second-reference/blackbox_*.json present
(blackbox_python.json from SciPy/statsmodels/mpmath; blackbox_r.json from R).

Two references agree when their log relative error (LRE, digits in common) is
at least 9 for closed-form values and at least 6 for values from iterative
solvers (the acceptance rule of the validation study for iterative
estimators). A zero reference is scored by absolute difference.

With --records, each comparison is appended to the validation records file in
the format of validation/README.md, layer "reference agreement", with the first
reference as `computed` and the second as `reference`.

Exits 1 when any pair disagrees. Python standard library only.
"""
import csv
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
BB = ROOT / "blackbox-validation"
ORACLES = ["reference_oracle", "reference_oracle_complete", "reference_oracle_p3"]
ITERATIVE = ("GLM", "MixedLM", "curve_fit", "minimize", "ARIMA", "OrderedModel", "MNLogit", "PHReg", "Fitter",
             "odr", "fit(", ".fit", "glm", "lme", "lmer", "nls", "survreg", "coxph", "polr", "multinom", "optim",
             "uniroot", "arima", "Arima", "integrate", "quad", "deming", "mcr", "qtukey")


def lre(a, b):
    if a == b:
        return 15.0
    if a == 0 or b == 0:
        # a zero reference is scored by absolute difference
        return max(0.0, min(15.0, -math.log10(abs(a - b))))
    if not (math.isfinite(a) and math.isfinite(b)):
        return 0.0
    d = abs(a - b) / abs(b)
    return 15.0 if d == 0 else max(0.0, min(15.0, -math.log10(d)))


def flatten(prefix, v, out):
    if isinstance(v, dict):
        for k, w in v.items():
            flatten(f"{prefix}.{k}" if prefix else k, w, out)
    elif isinstance(v, list):
        for i, w in enumerate(v):
            flatten(f"{prefix}[{i}]", w, out)
    elif isinstance(v, (int, float)) and not isinstance(v, bool):
        out[prefix] = float(v)


def first_references():
    refs = {}
    for name in ORACLES:
        flat = {}
        flatten("", json.loads((BB / f"{name}.json").read_text()), flat)
        for k, v in flat.items():
            refs[f"{name}/{k}"] = v
    with open(BB / "AnovaCraft_Full_Validation.csv", newline="", encoding="utf-8") as f:
        for row in csv.DictReader(f):
            if row.get("section") != "DIRECT":
                continue
            try:
                refs[f"direct/{row['test_id']}"] = float(row["expected"])
            except (TypeError, ValueError):
                pass
    return refs


def second_references():
    out = []  # (first key, tool label, value, via, needed LRE or None)
    for path in sorted(HERE.glob("blackbox_*.json")):
        data = json.loads(path.read_text())
        if "values" not in data:
            continue  # blackbox_inputs.json
        label = path.stem.replace("blackbox_", "")
        for file, sections in data["values"].items():
            for section, keys in sections.items():
                for key, entry in keys.items():
                    base, _, alt = key.partition("@")
                    tool = f"{label}:{alt}" if alt else label
                    if file == "direct":
                        first = f"direct/{base}"
                    else:
                        first = f"{file}/{section}.{base}"
                    vals = entry["value"] if isinstance(entry["value"], list) else [entry["value"]]
                    need = entry.get("needed")
                    if len(vals) == 1:
                        out.append((first, tool, float(vals[0]), entry.get("via", ""), need))
                    else:
                        for i, v in enumerate(vals):
                            out.append((f"{first}[{i}]", tool, float(v), entry.get("via", ""), need))
    return out


def main():
    args = sys.argv[1:]
    records = md_path = None
    if "--records" in args:
        i = args.index("--records")
        records = args[i + 1]
        del args[i:i + 2]
    if "--markdown" in args:
        i = args.index("--markdown")
        md_path = args[i + 1]
        del args[i:i + 2]
    firsts = first_references()
    corrections = json.loads((BB / "oracle_corrections.json").read_text())["corrections"]
    rows = []
    for key, tool, value, via, need in second_references():
        if key not in firsts:
            rows.append(("NO FIRST", key, tool, None, value, None, None, via))
            continue
        if need is None:
            need = 6.0 if any(m in via for m in ITERATIVE) else 9.0
        score = lre(firsts[key], value)
        status = "agree" if score >= need else "DISAGREE"
        if status == "DISAGREE" and key in corrections:
            # A disagreement already settled: the corrected value must agree.
            if lre(corrections[key]["value"], value) >= need:
                status = "corrected"
        rows.append((status, key, tool, firsts[key], value, score, need, via))
    covered = {r[1] for r in rows if r[0] != "NO FIRST"}
    uncovered = sorted(k for k in firsts if k not in covered)
    bad = [r for r in rows if r[0] == "DISAGREE"]
    fixed = [r for r in rows if r[0] == "corrected"]
    nofirst = [r for r in rows if r[0] == "NO FIRST"]

    lines = ["# Second references for the black-box oracles", "",
             f"First-reference values: {len(firsts)}; covered by a second reference: {len(covered)} "
             f"({100 * len(covered) / max(1, len(firsts)):.0f}%); comparisons: {len(rows) - len(nofirst)}; "
             f"disagreements settled by a correction to the first reference: {len(fixed)}; "
             f"open disagreements: {len(bad)}.", "",
             "Agreement needs LRE ≥ 9 for closed forms and ≥ 6 for iterative solvers.", ""]
    if fixed:
        lines += ["## Disagreements settled (see blackbox-validation/oracle_corrections.json)", "",
                  "| Value | Second reference | First (oracle) | Second | LRE | Corrected value | Why |",
                  "|---|---|---|---|---|---|---|"]
        for _, k, t, a, b, s_, n, via in sorted(fixed, key=lambda r: r[1]):
            c = corrections[k]
            lines.append(f"| `{k}` | {t} | {a:.17g} | {b:.17g} | {s_:.1f} | {c['value']:.17g} | {c['reason']} |")
        lines.append("")
    if bad:
        lines += ["## Open disagreements", "", "| Value | Second reference | First | Second | LRE | Needed | Via |",
                  "|---|---|---|---|---|---|---|"]
        for _, k, t, a, b, s, n, via in sorted(bad, key=lambda r: r[5]):
            lines.append(f"| `{k}` | {t} | {a:.17g} | {b:.17g} | {s:.1f} | {n:.0f} | {via} |")
        lines.append("")
    lines += ["## All comparisons", "", "| Value | Second reference | LRE | Status | Via |", "|---|---|---|---|---|"]
    for st, k, t, a, b, s, n, via in sorted((r for r in rows if r[0] != "NO FIRST"), key=lambda r: r[1]):
        lines.append(f"| `{k}` | {t} | {s:.1f} | {st} | {via} |")
    if uncovered:
        lines += ["", "## First-reference values without a second reference", "",
                  ", ".join(f"`{k}`" for k in uncovered)]
    if nofirst:
        lines += ["", "## Second-reference values with no first reference (key mismatch)", "",
                  ", ".join(f"`{r[1]}` ({r[2]})" for r in nofirst)]
    text = "\n".join(lines) + "\n"
    if md_path:
        Path(md_path).write_text(text, encoding="utf-8")
    else:
        sys.stdout.write(text)
    print(f"{len(rows) - len(nofirst)} comparisons, {len(bad)} disagreements, "
          f"{len(covered)}/{len(firsts)} first-reference values covered", file=sys.stderr)

    if records:
        with open(records, "a", encoding="utf-8") as out:
            for st, k, t, a, b, s, n, via in rows:
                if st == "NO FIRST":
                    continue
                note = ""
                if st == "corrected":
                    # Record the corrected oracle value, which is what the
                    # audit now uses, not the superseded one.
                    a, note = corrections[k]["value"], ", oracle corrected"
                # As lre(): absolute when either value is zero.
                allowed = abs(b) * 10 ** -n if a != 0 and b != 0 else 10 ** -n
                out.write(json.dumps({
                    "source": f"validation/second-reference/{t.split(':')[0]}",
                    "quantity": f"{k} vs {t} ({via}{note})",
                    "computed": a, "reference": b, "allowed": allowed,
                    "pass": abs(a - b) <= allowed, "layer": "reference agreement",
                }) + "\n")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
