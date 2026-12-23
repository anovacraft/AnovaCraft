"""Generate the LaTeX tables and figures quoted by the validation paper.

    python3 validation/tools/paper_tables.py RUN_DIR [MORE_RUN_DIRS...] \
        --out docs/validation-paper/generated

RUN_DIR is a folder written by validation/run-all.sh (records.jsonl,
summary.json, environment.json, registry.json, rng-*.tsv). The first run is
the primary one the paper reports; further runs (other platforms) feed the
cross-platform table. Everything the paper states as a number comes from
these files, so regenerating them after a new run updates the paper.
Standard library only.
"""
import unicodedata
import argparse
import collections
import csv
import gzip
import json
import math
import re
import statistics
import sys
from pathlib import Path


def tex(s):
    """Escape text for LaTeX."""
    s = str(s).replace("`", "")
    out = []
    for c in s:
        if c in "&%$#_{}":
            out.append("\\" + c)
        elif c == "~":
            out.append("\\textasciitilde{}")
        elif c == "^":
            out.append("\\textasciicircum{}")
        elif c == "\\":
            out.append("\\textbackslash{}")
        else:
            out.append(c)
    s = unicodedata.normalize("NFD", "".join(out))
    out = []
    for c in s:
        if c in TEXT_ACCENT and out and len(out[-1]) == 1 and out[-1].isalpha():
            out[-1] = f"{TEXT_ACCENT[c]}{{{out[-1]}}}"
        elif c in COMBINING:
            prev = out.pop() if out else "{}"
            inner = prev[1:-1] if len(prev) > 1 and prev[0] == "$" and prev[-1] == "$" else prev
            out.append(f"${COMBINING[c]}{{{inner}}}$")
        elif ord(c) < 128:
            out.append(c)
        elif c in MATH:
            out.append(f"${MATH[c]}$")
        elif c in TEXT:
            out.append(TEXT[c])
        else:
            kind, _, base = unicodedata.decomposition(c).partition(" ")
            if kind in ("<sub>", "<super>") and base:
                b = chr(int(base.split()[0], 16))
                b = "-" if b == "\u2212" else MATH.get(b, b)
                head = "$_{" if kind == "<sub>" else "$^{"
                if out and out[-1].startswith(head):
                    out[-1] = out[-1][:-2] + b + "}$"  # 10⁻¹² is one exponent
                else:
                    out.append(head + b + "}$")
            else:
                # Accented letters: drop the accent rather than the letter.
                out.append(unicodedata.normalize("NFKD", c).encode("ascii", "ignore").decode())
    # Neighbouring formulas join into one ($a$$b$ would open display math).
    return re.sub(r"(?<!\\)\$\$", "", "".join(out))


# Characters of the validation record set in math mode (without the dollars).
MATH = {
    "α": "\\alpha", "β": "\\beta", "γ": "\\gamma", "δ": "\\delta", "ε": "\\epsilon", "η": "\\eta",
    "θ": "\\theta", "κ": "\\kappa", "λ": "\\lambda", "μ": "\\mu", "µ": "\\mu", "ν": "\\nu", "ξ": "\\xi",
    "π": "\\pi", "ρ": "\\rho", "σ": "\\sigma", "τ": "\\tau", "φ": "\\phi", "χ": "\\chi", "ψ": "\\psi",
    "ω": "\\omega", "Γ": "\\Gamma", "Δ": "\\Delta", "Λ": "\\Lambda", "Π": "\\Pi", "Σ": "\\Sigma",
    "Φ": "\\Phi", "Ω": "\\Omega", "≥": "\\ge", "≤": "\\le", "×": "\\times", "·": "\\cdot", "√": "\\surd",
    "∞": "\\infty", "±": "\\pm", "∓": "\\mp", "→": "\\to", "↔": "\\leftrightarrow", "≈": "\\approx",
    "∫": "\\int", "∏": "\\prod", "⌈": "\\lceil", "⌉": "\\rceil", "⌊": "\\lfloor", "⌋": "\\rfloor",
    "‖": "\\|", "′": "'", "″": "''", "▸": "\\blacktriangleright", "°": "^\\circ", "−": "-",
}
TEXT = {
    "½": "1/2", "⅓": "1/3", "⅔": "2/3", "¼": "1/4", "¾": "3/4",
    "–": "--", "—": "---", "…": "\\ldots{}", "§": "\\S{}", "’": "'", "‘": "`", "“": "``", "”": "''",
    "é": "\\'e", "ö": "\\\"o", "ü": "\\\"u", "ä": "\\\"a", "è": "\\`e", "á": "\\'a", "ñ": "\\~n",
}
# Accents on letters of names (Pérez, Müller), set in text.
TEXT_ACCENT = {"\u0301": "\\'", "\u0300": "\\`", "\u0308": '\\"', "\u0303": "\\~", "\u030c": "\\v",
               "\u0327": "\\c"}
# Combining marks, applied to the character before them.
COMBINING = {"\u0302": "\\hat", "\u0304": "\\bar", "\u0305": "\\bar", "\u0307": "\\dot",
             "\u033f": "\\bar\\bar", "\u0303": "\\tilde"}


def num(v, digits=2):
    if v is None:
        return "--"
    if isinstance(v, float):
        return f"{v:.{digits}f}"
    return f"{v:,}".replace(",", "{,}")


def thousands(n):
    return f"{n:,}".replace(",", "{,}")


sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import summarize  # noqa: E402  (same folder: the LRE as the summary computes it)


def load(run):
    run = Path(run)
    records = []
    path = run / "records.jsonl"
    if not path.exists() and (run / "records.jsonl.gz").exists():
        path = run / "records.jsonl.gz"
    if path.exists():
        opener = gzip.open if path.suffix == ".gz" else open
        with opener(path, "rt", encoding="utf-8") as f:
            for number, line in enumerate(f, 1):
                line = line.strip()
                if line:
                    # A damaged record stops the tables, as it stops summarize.py,
                    # rather than silently dropping a check.
                    try:
                        r = json.loads(line)
                    except json.JSONDecodeError as e:
                        sys.exit(f"{path}:{number}: not a JSON record ({e})")
                    # Black-box records carry no LRE; compute it as the summary does.
                    c, ref = summarize.number(r.get("computed")), summarize.number(r.get("reference"))
                    r["lre"] = summarize.lre(c, ref)
                    r["required_lre"] = summarize.required(ref, summarize.number(r.get("allowed")))
                    records.append(r)
    summary = json.loads((run / "summary.json").read_text(encoding="utf-8"))
    return records, summary


def lre_of(r):
    v = r.get("lre")
    return float(v) if isinstance(v, (int, float)) else None


REFERENCE_LAYER = "reference agreement"


def own(records):
    """AnovaCraft's own comparisons: every record except those that compare
    two reference programs with each other."""
    return [r for r in records if r.get("layer") != REFERENCE_LAYER]


def margin_of(r):
    """Digits to spare: log10(allowed difference / actual difference), capped
    at 15; or the achieved minus the required LRE where only that is known."""
    c, e, a = summarize.number(r.get("computed")), summarize.number(r.get("reference")), r.get("allowed")
    if c is not None and e is not None and c == e:
        return 15.0  # exact agreement, including checks that require it
    if isinstance(a, (int, float)) and a > 0 and c is not None and e is not None and math.isfinite(c - e):
        d = abs(c - e)
        return 15.0 if d == 0 else min(15.0, math.log10(a / d))
    lre, need = lre_of(r), r.get("required_lre")
    if lre is not None and isinstance(need, (int, float)):
        return lre - need
    return None


def min_margin(rs):
    ms = [m for m in (margin_of(r) for r in rs) if m is not None]
    return min(ms) if ms else None


def stats_row(rs):
    lres = [lre_of(r) for r in rs if lre_of(r) is not None]
    req = [r.get("required_lre") for r in rs if isinstance(r.get("required_lre"), (int, float))]
    return {
        "n": len(rs),
        "pass": sum(1 for r in rs if r.get("pass")),
        "min": min(lres) if lres else None,
        "median": statistics.median(lres) if lres else None,
        "required": min(req) if req else None,
    }


def tabular(spec, header, rows, caption, label, note=None, long=False):
    lines = []
    if long:
        lines.append(f"\\begin{{longtable}}{{{spec}}}")
        lines.append(f"\\caption{{{caption}}}\\label{{{label}}}\\\\")
        lines.append("\\toprule")
        lines.append(header + " \\\\")
        lines.append("\\midrule\\endfirsthead")
        lines.append("\\toprule")
        lines.append(header + " \\\\")
        lines.append("\\midrule\\endhead")
        lines.append("\\bottomrule\\endfoot")
        lines += [r + " \\\\" for r in rows]
        lines.append("\\end{longtable}")
        if note:
            lines.append(f"{{\\footnotesize {note}\\par}}")
        return "\n".join(lines) + "\n"
    lines.append("\\begin{table}[htbp]\n\\centering\\small")
    lines.append(f"\\caption{{{caption}}}\\label{{{label}}}")
    lines.append(f"\\begin{{tabular}}{{{spec}}}\n\\toprule")
    lines.append(header + " \\\\\n\\midrule")
    lines += [r + " \\\\" for r in rows]
    lines.append("\\bottomrule\n\\end{tabular}")
    if note:
        lines.append(f"\\par\\smallskip{{\\footnotesize {note}\\par}}")
    lines.append("\\end{table}")
    return "\n".join(lines) + "\n"


LAYER_NAMES = {
    "direct": "black-box, direct functions",
    "report (display-rounded)": "black-box reports, as shown",
    "report (full precision)": "black-box reports, full precision",
}


def layer_table(records):
    groups = collections.OrderedDict()
    for r in records:
        groups.setdefault(r.get("layer") or "unit and integration tests", []).append(r)
    order = ["unit and integration tests", "direct", "report (display-rounded)", "report (full precision)"]

    def row(name, rs):
        s = stats_row(rs)
        return (f"{tex(name)} & {thousands(s['n'])} & {thousands(s['pass'])} & {thousands(s['n'] - s['pass'])} & "
                f"{num(s['min'])} & {num(s['median'])} & {num(min_margin(rs))}")
    rows = [row(LAYER_NAMES.get(k, k), groups[k]) for k in order if k in groups]
    rows.append("\\midrule\n" + row("All AnovaCraft checks", own(records)))
    if REFERENCE_LAYER in groups:
        rows.append("\\midrule\n" + row("References compared with each other", groups[REFERENCE_LAYER]))
    return tabular("lrrrrrr", "Evidence & Checks & Pass & Fail & Min LRE & Median LRE & Min margin", rows,
                   "Recorded comparisons by kind of evidence.", "tab:layers",
                   "LRE: log relative error, capped at 15. A check passes when the difference is within the "
                   "tolerance its test states. Margin: digits to spare, $\\log_{10}$(allowed difference / actual "
                   "difference), capped at 15. The minimum LRE can be low where a test compares a whole vector on a "
                   "common scale and an element is near zero; the margin shows how far within the tolerance it "
                   "still is. The 254 report values are checked twice, as shown and at full precision. The last row "
                   "compares the black-box suite's references with second references (Section~\\ref{sec:second}) "
                   "and is not part of AnovaCraft's count.")


STRD_SOURCES = {
    "crates/stat-strd/tests/univariate_certified.rs": "Univariate summary",
    "crates/stat-strd/tests/summarize_certified.rs": "Univariate summary (table summaries)",
    "crates/stat-strd/tests/anova_certified.rs": "One-way ANOVA",
    "crates/stat-strd/tests/ols_certified.rs": "Linear regression",
    "crates/stat-strd/tests/nls_certified.rs": "Nonlinear regression",
}


NOT_STRD = {"synthetic", "Synthetic", "SatCurve", "GenLogistic", "NarrowPeak", "RationalKinetics"}


def strd_table(records):
    groups = collections.OrderedDict()
    for r in records:
        suite = STRD_SOURCES.get(r.get("source"))
        if not suite:
            continue
        m = re.match(r"NIST (\S+)", r.get("quantity", ""))
        # The NIST-format problems with invented data and SciPy references are not StRD datasets.
        if not m or m.group(1) in NOT_STRD:
            continue
        groups.setdefault((suite, m.group(1)), []).append(r)
    order = list(STRD_SOURCES.values())
    rows = []
    last = None
    for (suite, ds), rs in sorted(groups.items(), key=lambda kv: (order.index(kv[0][0]), kv[0][1])):
        s = stats_row(rs)
        if last and suite != last:
            rows.append("\\midrule")
        rows.append(f"{tex(suite) if suite != last else ''} & {tex(ds)} & {s['n']} & {num(s['min'], 1)} & "
                    f"{num(s['median'], 1)} & {num(s['required'], 1)}")
        last = suite
    return tabular(">{\\raggedright\\arraybackslash}p{3.6cm}lrrrr", "Suite & Dataset & Values & Min LRE & Median LRE & Required", rows,
                   "NIST StRD certified values: achieved log relative error per dataset.", "tab:strd",
                   "Nonlinear problems are solved from both of NIST's starting points; every estimate, standard "
                   "deviation, residual sum of squares and residual SD is scored. Required LRE is the lowest "
                   "required of any value of the dataset (Section~\\ref{sec:floors}).", long=True)


def sweep_table(records):
    groups = collections.OrderedDict()
    for r in records:
        if not r.get("source", "").endswith("distribution_sweep.rs"):
            continue
        m = re.match(r"([a-z-]+)\((.*?)\) (cdf|sf|quantile) at", r.get("quantity", ""))
        if not m:
            continue
        groups.setdefault(m.group(1), {"cdf": [], "sf": [], "quantile": []})[m.group(3)].append(r)
    rows = []
    for fam, kinds in groups.items():
        cells = []
        for k in ("cdf", "sf", "quantile"):
            s = stats_row(kinds[k])
            cells.append(f"{s['n']} & {num(s['min'], 1)}")
        total = sum(len(v) for v in kinds.values())
        rows.append(f"{tex(fam)} & {total} & " + " & ".join(cells))
    return tabular("lrrrrrrr", "Family & Values & \\multicolumn{2}{c}{cdf} & \\multicolumn{2}{c}{survival} & "
                   "\\multicolumn{2}{c}{quantile} \\\\\n & & n & min LRE & n & min LRE & n & min LRE", rows,
                   "Distribution sweep against 50-digit references: number of values and minimum LRE by family "
                   "and function.", "tab:sweep",
                   "Parameters and probabilities are listed in Section~\\ref{sec:sweep}. Values below the smallest "
                   "normal double are not scored.")


def wilkinson_table(records):
    groups = collections.OrderedDict()
    for r in records:
        if not r.get("source", "").endswith("wilkinson_quiz.rs"):
            continue
        q = r.get("quantity", "").replace("Wilkinson NASTY ", "")
        m = re.match(r"(BIG|LITTLE|HUGE|TINY|ROUND|X)\b", q) or re.match(r"r\(X, (\w+)\)", q)
        key = m.group(1) if m else ("polynomial" if q.startswith("polynomial") else q)
        groups.setdefault(key, []).append(r)
    rows = []
    for k, rs in groups.items():
        s = stats_row(rs)
        rows.append(f"{tex(k)} & {s['n']} & {s['pass']} & {num(s['min'], 1)} & {num(s['median'], 1)}")
    return tabular("lrrrr", "Column or check & Values & Pass & Min LRE & Median LRE", rows,
                   "Wilkinson's statistics quiz (NASTY data): means, standard deviations, correlations and "
                   "regressions on X, scored against exact rational arithmetic.", "tab:wilkinson")


def rng_table(run):
    rows = []
    for name in ("rng-battery.tsv", "rng-draws.tsv"):
        path = Path(run) / name
        if not path.exists():
            continue
        with path.open(encoding="utf-8") as f:
            for r in csv.DictReader(f, delimiter="\t"):
                p = float(r["p_value"])
                rows.append(f"{tex(r['test'])} & {tex(r['method'])} & {float(r['statistic']):.4g} & "
                            f"{p:.3f} & {'yes' if r['pass'] == 'true' else '\\textbf{no}'}")
    if not rows:
        return "% No random-number battery results in this run.\n"
    return tabular("p{6.4cm}lrrl", "Test & Method & Statistic & $p$ & Pass", rows,
                   "Random-number battery: the generator's output and the catalogue's seeded draws.", "tab:rng",
                   "Every test uses a fixed seed; a test passes when $p \\ge 10^{-4}$.", long=True)


def first_kind(routine):
    """The kind of evidence a routine states first in its method cell."""
    text = " ".join(str(routine.get(k) or "") for k in ("validation", "method")).lower()
    kinds = routine.get("kinds") or []
    found = [(text.find(k.lower()), k) for k in kinds if k.lower() in text]
    return min(found)[1] if found else (kinds[0] if kinds else "not stated")


def kinds_table(registry):
    counts = collections.Counter(first_kind(r) for r in registry["routines"])
    names = {"not stated": "Other independent computation or hand calculation"}
    rows = [f"{tex(names.get(k, k))} & {v}" for k, v in counts.most_common()]
    rows.append(f"\\midrule\nAll routines & {sum(counts.values())}")
    return tabular("lr", "Kind of reference & Routines", rows,
                   "Routines by the kind of reference that checks them.", "tab:kinds",
                   "Each routine counts once, under the kind of evidence its entry in "
                   "Appendix~\\ref{app:routines} states first.")


def platform_table(runs):
    rows = []
    for records, summary in runs:
        env = summary["environment"]
        t = stats_row(own(records))
        rows.append(f"{tex(env.get('platform'))} & {tex(env.get('rustc', '').split(' (')[0])} & "
                    f"{tex(env.get('scope'))} & {thousands(t['n'])} & {thousands(t['n'] - t['pass'])} & {num(t['median'])}")
    note = None
    if len(runs) > 1:
        def grouped(records):
            # Labels can repeat (a helper called in a loop), and tests run in
            # any order: pair values by source, label and reference value,
            # sorted within each group.
            g = collections.defaultdict(list)
            for r in records:
                c = summarize.number(r.get("computed"))
                if c is not None:
                    g[(r.get("source"), r.get("quantity"), repr(r.get("reference")))].append(c)
            return {k: sorted(v, key=lambda x: (math.isnan(x), x)) for k, v in g.items()}
        base = grouped(runs[0][0])
        diffs = []
        for records, summary in runs[1:]:
            same = differ = unpaired = 0
            agreement = []
            for k, vals in grouped(records).items():
                if k not in base or len(base[k]) != len(vals):
                    unpaired += len(vals)
                    continue
                for a, b in zip(base[k], vals):
                    if a == b or (math.isnan(a) and math.isnan(b)):
                        same += 1
                    else:
                        differ += 1
                        agreement.append(summarize.lre(b, a))
            agreement.sort()
            below = sum(1 for v in agreement if v is not None and v < 10)
            diffs.append(f"{tex(summary['environment']['platform'])}: {thousands(same)} values bitwise identical to "
                         f"{tex(runs[0][1]['environment']['platform'])}, {thousands(differ)} different (median "
                         f"agreement {statistics.median(agreement) if agreement else 15:.1f} digits; "
                         f"{thousands(below)} agree to fewer than 10; {thousands(unpaired)} not paired)")
        note = ("Checks: AnovaCraft's own comparisons, without the comparisons between references. "
                + "; ".join(diffs) + ". Values are paired by test, quantity and reference value; a value whose "
                "reference is computed in the run itself (repeat runs from a seed, sampler simulations, references "
                "derived from computed data) differs in its reference too and is not paired.")
    return tabular("llp{3.2cm}rrr", "Platform & Compiler & Scope & Checks & Fail & Median LRE", rows,
                   "Validation runs by platform.", "tab:platforms", note)


def numbers(runs, primary_run):
    records, summary = runs[0]
    env = summary["environment"]
    t = stats_row(own(records))
    reg = summary["registry"]
    sweep = [r for r in records if r.get("source", "").endswith("distribution_sweep.rs")]
    wil = [r for r in records if r.get("source", "").endswith("wilkinson_quiz.rs")]
    strd = [r for r in records if r.get("source") in STRD_SOURCES
            and re.match(r"NIST (\S+)", r.get("quantity", "")) and r["quantity"].split()[1] not in NOT_STRD]
    disp = summary["layers"].get("report (display-rounded)", {})
    full = summary["layers"].get("report (full precision)", {})
    rng_n = 0
    for name in ("rng-battery.tsv", "rng-draws.tsv"):
        p = Path(primary_run) / name
        if p.exists():
            rng_n += sum(1 for _ in p.open(encoding="utf-8")) - 1
    vals = {
        "Version": env.get("version"),
        "Platform": env.get("platform"),
        "Rustc": env.get("rustc", "").split(" (")[0],
        "RunDate": env.get("date"),
        "RunScope": env.get("scope"),
        "NChecks": thousands(t["n"]),
        "NPass": thousands(t["pass"]),
        "NFail": thousands(t["n"] - t["pass"]),
        "MedianLRE": num(t["median"]),
        "NRoutines": thousands(reg["routines"]),
        "NRoutinesRecorded": thousands(reg["routines_with_recorded_checks"]),
        "NSweep": thousands(len(sweep)),
        "SweepMinLRE": num(stats_row(sweep)["min"], 1),
        "NWilkinson": thousands(len(wil)),
        "WilkinsonMinLRE": num(stats_row(wil)["min"], 1),
        "NStrd": thousands(len(strd)),
        "StrdMedianLRE": num(stats_row(strd)["median"], 1),
        "NRng": thousands(rng_n),
        "NReport": thousands(disp.get("checks", 0)),
        "ReportMedianDisplay": num(disp.get("median_lre")),
        "ReportMedianFull": num(full.get("median_lre")),
        "NPlatforms": str(len(runs)),
    }
    second = Path(primary_run) / "second-reference.md"
    if second.exists():
        head = second.read_text(encoding="utf-8")
        m = re.search(r"First-reference values: (\d+); covered by a second reference: (\d+) \((\d+)%\); "
                      r"comparisons: (\d+); disagreements settled by a correction to the first reference: (\d+); "
                      r"open disagreements: (\d+)", head)
        if m:
            for k, g in zip(("SecondFirst", "SecondCovered", "SecondShare", "SecondComparisons", "SecondSettled",
                             "SecondOpen"), m.groups()):
                vals[k] = thousands(int(g))
    vals.setdefault("SecondFirst", "--")
    for k in ("SecondCovered", "SecondShare", "SecondComparisons", "SecondSettled", "SecondOpen"):
        vals.setdefault(k, "--")
    lines = ["% Generated by validation/tools/paper_tables.py; do not edit."]
    for k, v in vals.items():
        lines.append(f"\\newcommand{{\\v{k}}}{{{tex(v) if k in ('Platform', 'RunScope', 'Rustc') else v}}}")
    return "\n".join(lines) + "\n"


def lre_figure(records):
    """pgfplots histogram of achieved LRE, one series per evidence layer."""
    layers = collections.OrderedDict()
    for r in records:
        v = lre_of(r)
        if v is None or r.get("layer") == REFERENCE_LAYER:
            continue
        layer = {"direct": "black-box, direct functions", "report (display-rounded)": "black-box reports, as shown",
                 "report (full precision)": "black-box reports, full precision"}.get(r.get("layer"), "engine tests")
        layers.setdefault(layer, [0] * 16)[min(15, int(math.floor(v)))] += 1
    total = {k: sum(v) for k, v in layers.items()}
    lines = ["% Generated by validation/tools/paper_tables.py; do not edit.",
             "\\begin{figure}[htbp]\n\\centering",
             "\\begin{tikzpicture}",
             "\\begin{axis}[width=0.92\\linewidth, height=5.6cm, ybar=0pt, bar width=3.2pt, xmin=-0.5, xmax=15.5,",
             "  ymin=0, ymax=1, xtick={0,1,...,15}, xticklabels={0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,$\\ge$15},",
             "  xlabel={Achieved LRE (digits, rounded down)}, ylabel={Share of checks},",
             "  legend style={at={(0.02,0.98)}, anchor=north west, font=\\footnotesize, draw=none},",
             "  tick label style={font=\\footnotesize}, label style={font=\\small}, ymajorgrids]"]
    for k, bins in layers.items():
        pts = " ".join(f"({i},{c / total[k]:.4f})" for i, c in enumerate(bins))
        lines.append(f"\\addplot coordinates {{{pts}}};")
        lines.append(f"\\addlegendentry{{{tex(k)} (n = {thousands(total[k])})}}")
    lines += ["\\end{axis}", "\\end{tikzpicture}",
              "\\caption{Distribution of the achieved log relative error by kind of evidence.}\\label{fig:lre}",
              "\\end{figure}"]
    return "\n".join(lines) + "\n"



# Areas of the application, by the crate that holds a check's test file.
CRATE_AREAS = collections.OrderedDict([
    ("stat-strd", "NIST reference datasets and Wilkinson's quiz"),
    ("stat-core", "Distributions, special functions and numerical kernels"),
    ("stat-data", "Data tables and row states"),
    ("stat-linear", "Linear, nonlinear and method-comparison models"),
    ("stat-inference", "Hypothesis tests, intervals and power"),
    ("stat-discrete", "Categorical data and generalized linear models"),
    ("stat-mixed", "Mixed models"),
    ("stat-multivariate", "Multivariate methods"),
    ("stat-doe", "Design of experiments"),
    ("stat-quality", "Quality control and measurement systems"),
    ("stat-reliability", "Reliability and survival"),
    ("stat-predictive", "Predictive modelling and machine learning"),
    ("stat-bayes", "Bayesian analysis"),
    ("stat-functional", "Functional data"),
    ("stat-text", "Text analysis"),
    ("stat-timeseries", "Time series"),
    ("stat-signal", "Signals, spectra and images"),
    ("stat-viz", "Graph statistics"),
    ("stat-script", "Scripting"),
    ("app-model", "Analysis reports and data operations"),
    ("app-agent", "Agent tools"),
    ("app-mcp", "Agent tools"),
    ("app-gui", "Interface"),
    ("blackbox-validation", "Black-box suite (reports and direct functions)"),
    ("validation", "Second references"),
])


def area_of(path):
    """The area of a test file or record source, from its crate."""
    path = str(path or "")
    m = re.match(r"crates/([\w-]+)/", path)
    key = m.group(1) if m else path.split("/")[0]
    return CRATE_AREAS.get(key, "Other")


def crate_area_table(records, registry):
    groups = collections.OrderedDict((a, []) for a in dict.fromkeys(CRATE_AREAS.values()))
    for r in own(records):
        groups.setdefault(area_of(r.get("source")), []).append(r)
    rows, medians = [], []
    for name, rs in groups.items():
        if not rs:
            continue
        s = stats_row(rs)
        medians.append(s["median"])
        rows.append(f"{tex(name)} & {thousands(s['n'])} & {thousands(s['n'] - s['pass'])} & {num(s['min'])} & "
                    f"{num(s['median'])} & {num(min_margin(rs))}")
    # Areas whose routines (Appendix B) record no comparisons.
    tested = collections.OrderedDict()
    for row in registry["routines"]:
        tests = row.get("tests") or []
        if tests and not row.get("section", "").startswith(("Independent black-box", "Recorded accuracy")):
            tested[area_of(tests[0])] = True
    silent = [a for a in tested if a in groups and not groups[a]]
    nist = [r for r in records if r.get("source") in STRD_SOURCES and re.match(r"NIST (\S+)", r.get("quantity", ""))
            and r["quantity"].split()[1] in NOT_STRD]
    note = ("Each check is counted under the component whose tests made it. Median of the area medians: "
            f"{num(statistics.median([m for m in medians if m is not None]))}.")
    if nist:
        note += (f" The first row includes {thousands(len(nist))} values of nonlinear test problems written in NIST's "
                 "format with invented data (not StRD datasets, so not in Table~\\ref{tab:strd}).")
    if silent:
        names = [tex(a).lower() for a in silent]
        listed = names[0] if len(names) == 1 else ", ".join(names[:-1]) + " and " + names[-1]
        note += (" Tests of " + listed + " pass or fail without recording the "
                 "values they compare, so these areas have no row.")
    return tabular("p{6.6cm}rrrrr", "Area & Checks & Fail & Min LRE & Median LRE & Min margin", rows,
                   "Recorded comparisons by area of the application.", "tab:areas", note)


def clean_cell(text):
    """Markdown of a validation-record cell as plain LaTeX text."""
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", str(text or ""))
    parts = re.split(r"(`[^`]*`)", text)
    out = []
    for part in parts:
        if part.startswith("`") and part.endswith("`") and len(part) > 1:
            body = part[1:-1]
            if body.isascii() and not re.search(r"[%#{}\\^~$&]", body):
                # Breakable at any character (see \\UrlBreaks in the paper).
                out.append("\\nolinkurl{" + body + "}")
            else:
                out.append("\\texttt{" + tex(body) + "}")
        else:
            part = re.sub(r"\*\*([^*]+)\*\*", r"\1", part)
            # Markdown escapes (\*, \_, \|) stand for the character itself.
            part = re.sub(r"\\([*_|`#\[\]()<>])", r"\1", part)
            part = re.sub(r"(?<![\w*])\*([^*]+)\*(?![\w*])", r"\1", part)
            out.append(tex(part))
    return "".join(out)


def routine_appendix(registry, records):
    by_source = collections.defaultdict(list)
    for r in records:
        by_source[r.get("source", "")].append(r)
    groups = collections.OrderedDict((a, []) for a in dict.fromkeys(CRATE_AREAS.values()))
    for row in registry["routines"]:
        if row.get("section", "").startswith(("Independent black-box", "Recorded accuracy")):
            continue
        tests = row.get("tests") or []
        groups.setdefault(area_of(tests[0]) if tests else "Other", []).append(row)
    lines = ["% Generated by validation/tools/paper_tables.py; do not edit.",
             "{\\scriptsize\\setlength{\\tabcolsep}{3pt}\\renewcommand{\\arraystretch}{1.15}"]
    count = 0
    for area, rows in groups.items():
        if not rows:
            continue
        body = []
        for row in rows:
            name = row.get("routine") or row.get("routine checked") or ""
            method = row.get("validation") or row.get("method") or row.get("suite") or ""
            ref = (row.get("reference data") or row.get("reference") or row.get("reference data and source")
                   or row.get("datasets") or "")
            tol = row.get("tolerance") or row.get("required lre") or "pass/fail"
            tests = row.get("tests") or []
            rs = []
            for t in tests:
                rs += by_source.get(t, [])  # a test file's own records; a folder counts none
            s = stats_row(rs) if rs else None
            checks = f"{thousands(s['n'])}; {num(s['min'], 1)}" if s else "--"
            test_cell = ", ".join("\\nolinkurl{" + t + "}" for t in tests) or "--"
            body.append(f"{clean_cell(name)} & {clean_cell(method)} & {clean_cell(ref)} & {clean_cell(tol)} & "
                        f"{test_cell} & {checks}")
            count += 1
        lines.append(f"\\subsection*{{{tex(area)}}}")
        lines.append("\\begin{longtable}{>{\\raggedright}p{2.6cm}>{\\raggedright}p{4.1cm}>{\\raggedright}p{3.4cm}"
                     ">{\\raggedright}p{2.7cm}>{\\raggedright}p{2.3cm}>{\\raggedleft\\arraybackslash}p{1.2cm}}")
        head = ("Routine & Method & Reference data & Tolerance & Test & Checks; min LRE")
        lines += ["\\toprule", head + " \\\\", "\\midrule\\endfirsthead", "\\toprule", head + " \\\\",
                  "\\midrule\\endhead", "\\bottomrule\\endfoot"]
        lines += [b + " \\\\" for b in body]
        # A longtable steps the table counter even without a caption.
        lines.append("\\end{longtable}\\addtocounter{table}{-1}")
    lines.append("}")
    return "\n".join(lines) + "\n", count


def approximate_reference(quantity, reference):
    """Black-box checks whose reference is not the dataset's exact answer: a
    simulation's generating value (labelled "≈") or a percentage written to
    four decimals."""
    q = str(quantity)
    return "≈" in q or ("%" in q and isinstance(reference, float) and abs(reference * 1e4 - round(reference * 1e4)) < 1e-9
                        and reference != round(reference, 2))


def blackbox_appendix(records):
    shown = {}
    for r in records:
        if r.get("layer") == "report (display-rounded)":
            shown[(r.get("source"), r.get("quantity"))] = r.get("computed")
    groups = collections.OrderedDict()
    for r in records:
        if r.get("layer") in ("report (full precision)", "direct"):
            groups.setdefault(r.get("source", ""), []).append(r)
    head = "Case & Value & Reference & Computed & In report & LRE \\\\"
    lines = ["% Generated by validation/tools/paper_tables.py; do not edit.",
             "{\\scriptsize\\setlength{\\tabcolsep}{3pt}",
             "\\begin{longtable}{>{\\raggedright}p{3.2cm}>{\\raggedright}p{3.9cm}rrrr}",
             "\\toprule", head, "\\midrule\\endfirsthead",
             "\\toprule", head, "\\midrule\\endhead",
             "\\bottomrule\\endfoot"]
    def g(v):
        v = summarize.number(v)
        return "--" if v is None else f"{v:.15g}"
    n = approximate = 0
    for src, rs in groups.items():
        case = src.split("/", 1)[-1]
        for i, r in enumerate(rs):
            s = shown.get((src, r.get("quantity")))
            lre = lre_of(r)
            mark = ""
            if approximate_reference(r.get("quantity"), r.get("reference")):
                mark = "$^\\dagger$"
                approximate += 1
            name = ("\\nolinkurl{" + case + "}") if i == 0 and re.fullmatch(r"[\w./-]+", case) else (tex(case) if i == 0 else "")
            lines.append(f"{name} & {tex(r.get('quantity'))}{mark} & {g(r.get('reference'))} & "
                         f"{g(r.get('computed'))} & {g(s) if s is not None else '--'} & {num(lre, 1)} \\\\")
            n += 1
    lines += ["\\end{longtable}\\addtocounter{table}{-1}}",
              "{\\footnotesize In report: the value as the report gave it to the script. A table cell is rounded "
              "for display; a value read from a plot's data or returned by a script function carries every digit. "
              f"$^\\dagger$ ({approximate} values): the reference is the simulation's generating value or a "
              "percentage written to four decimals, not the exact answer for the data; these checks use a "
              "statistical tolerance, and their LRE measures the distance to that value.\\par}"]
    return "\n".join(lines) + "\n", n, approximate


SOFTWARE = ["SciPy", "NumPy", "statsmodels", "scikit-learn", "mpmath", "pandas", "lifelines", "PyMC", "scikit-fda",
            "PyWavelets", "scikit-image", "pybaselines", "lmfit", "vaderSentiment", "umap-learn", "shap", "stepmix",
            "Pillow", "methcomp", "R", "BayesFactor", "posterior", "loo", "forecast", "tseries", "urca", "survival",
            "MASS", "lme4", "lmerTest", "nlme", "ordinal", "cluster", "mcr", "nnet", "psych", "mice", "rpart",
            "earth", "MatchIt", "clubSandwich", "emmeans", "logistf", "tweedie", "pscl", "quantreg", "betareg",
            "glmmTMB", "statmod", "fitdistrplus", "mclust", "poLCA", "car", "sandwich", "boot", "coin", "exactRankTests"]


AMBIGUOUS = {"R", "survival", "posterior", "loo", "earth", "car", "boot", "coin", "cluster", "ordinal", "forecast",
             "sandwich", "tweedie", "mice", "psych", "shap", "Pillow"}


def version_key(v):
    return [int(x) for x in re.split(r"[.-]", v) if x.isdigit()]


def software_appendix(record_text, second_text):
    text = record_text + "\n" + second_text
    found = collections.OrderedDict()
    pat = re.compile(r"(?<![\w.-])(" + "|".join(re.escape(s) for s in SOFTWARE) + r")(?![\w-])(?: (\d+\.\d+(?:[.-]\d+)*))?")
    for m in pat.finditer(text):
        name, version = m.group(1), m.group(2)
        before = text[max(0, m.start() - 2):m.start()]
        # Names that are also ordinary words count only with a version, as
        # code (`survival`) or after "R ".
        if name in AMBIGUOUS and not version and not before.endswith("`") and not before.endswith("R "):
            continue
        entry = found.setdefault(name, collections.Counter())
        entry[version or ""] += 1
    rows = []
    for name in SOFTWARE:
        versions = found.get(name)
        if not versions:
            continue
        named = [v for v in versions if v]
        # Keep the most specific forms: drop "3.1" where "3.1-164" or "3.1.2" also appears.
        vs = sorted((v for v in named if not any(w != v and (w.startswith(v + ".") or w.startswith(v + "-")) for w in named)),
                    key=version_key)
        rows.append(f"{tex(name)} & {', '.join(vs) if vs else 'not stated'}")
    return tabular("lp{8cm}", "Software & Versions", rows,
                   "Reference software and the versions used: the independent software of "
                   "Appendix~\\ref{app:routines} and the second references of the black-box values.", "tab:software",
                   "Every package named in Appendix~\\ref{app:routines} or by the second references, with each "
                   "version stated there.", long=True)


# Runs whose environment.json predates the os and cpu fields.
PLATFORM_FALLBACK = {
    "darwin-arm64": ("macOS", "Apple silicon (arm64)"),
    "darwin-x86_64": ("macOS", "Apple silicon, x86-64 binary under Rosetta 2"),
}

def environment_table(runs):
    rows = []
    for records, summary in runs:
        env = summary["environment"]
        sha = env.get("app_sha256") or ""
        os_name, cpu = PLATFORM_FALLBACK.get(env.get("platform"), ("", ""))
        os_name, cpu = env.get("os") or os_name, env.get("cpu") or cpu
        rows.append(f"{tex(env.get('platform'))} & {tex(os_name)} & {tex(cpu)} & "
                    f"{tex(env.get('rustc', '').split(' (')[0])} & {tex(env.get('profile', ''))} & "
                    f"\\texttt{{{sha[:16]}}}")
    rr = ">{\\raggedright\\arraybackslash}"
    table = tabular(f"{rr}p{{1.9cm}}{rr}p{{2.6cm}}{rr}p{{2.8cm}}{rr}p{{1.4cm}}ll",
                    "Platform & Operating system & Processor & Compiler & Profile & SHA-256", rows,
                    "Test environments. Each platform's tests were compiled with the optimization profile "
                    "shown, and its black-box suite ran inside an application executable built with that profile, "
                    "identified by the first 16 hexadecimal digits of its SHA-256 digest.",
                    "tab:environment")
    return table.replace("\\centering\\small", "\\centering\\footnotesize\\setlength{\\tabcolsep}{4pt}", 1)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="+")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    runs = [load(r) for r in args.runs]
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    records, summary = runs[0]
    registry = json.loads((Path(args.runs[0]) / "registry.json").read_text(encoding="utf-8"))
    files = {
        "numbers.tex": numbers(runs, args.runs[0]),
        "table-layers.tex": layer_table(records),
        "table-areas.tex": crate_area_table(records, registry),
        "table-strd.tex": strd_table(records),
        "table-sweep.tex": sweep_table(records),
        "table-wilkinson.tex": wilkinson_table(records),
        "table-rng.tex": rng_table(args.runs[0]),
        "table-kinds.tex": kinds_table(registry),
        "table-platforms.tex": platform_table(runs),
        "figure-lre.tex": lre_figure(records),
        "table-environment.tex": environment_table(runs),
    }
    files["appendix-routines.tex"], n_routines = routine_appendix(registry, records)
    files["appendix-blackbox.tex"], n_cases, n_approx = blackbox_appendix(records)
    record_text = json.dumps(registry, ensure_ascii=False)
    second = Path(args.runs[0]) / "second-reference.md"
    files["table-software.tex"] = software_appendix(record_text, second.read_text(encoding="utf-8")
                                                    if second.exists() else "")
    files["numbers.tex"] += (f"\\newcommand{{\\vNAppendixRoutines}}{{{thousands(n_routines)}}}\n"
                             f"\\newcommand{{\\vNAppendixCases}}{{{thousands(n_cases)}}}\n"
                             f"\\newcommand{{\\vNApproximate}}{{{n_approx}}}\n")
    for name, text in files.items():
        (out / name).write_text(text, encoding="utf-8")
    print(f"wrote {len(files)} files to {out}")


if __name__ == "__main__":
    main()
