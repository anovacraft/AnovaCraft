#!/usr/bin/env python3
"""Build the routine registry from docs/validation.md.

Every table row in the validation record names a routine, how it is validated
(the reference kinds), the reference data, the tolerance and the tests that
check it. This script reads those rows into JSON so the summary can group the
recorded checks by routine and menu area.

    python3 -I validation/tools/registry.py docs/validation.md > registry.json

Standard library only.
"""
import json
import re
import sys

KINDS = ["Certified", "Published", "Independent software", "Exact", "Property"]
SEPARATOR = re.compile(r"^\|[-| :]+\|$")
PATH = re.compile(r"(crates/[\w./-]+?\.rs|blackbox-validation/[\w./-]+)")


def cells(line):
    # A pipe escaped as \| belongs to the cell (Markdown table syntax).
    cells = re.split(r"(?<!\\)\|", line.strip().strip("|"))
    return [c.strip().replace("\\|", "|") for c in cells]


def kinds_in(text):
    low = text.lower()
    return [k for k in KINDS if k.lower() in low]


def tests_in(row):
    found = []
    for cell in row:
        for m in PATH.finditer(cell):
            if m.group(1) not in found:
                found.append(m.group(1))
        if re.search(r"\bStRD suite\b", cell) and "crates/stat-strd/tests" not in found:
            found.append("crates/stat-strd/tests")
    return found


def parse(text):
    lines = text.split("\n")
    section, subsection = "", ""
    header = None
    routines = []
    for i, line in enumerate(lines):
        if line.startswith("## "):
            section, subsection, header = line[3:].strip(), "", None
            continue
        if line.startswith("### "):
            subsection, header = line[4:].strip(), None
            continue
        if not line.startswith("|"):
            header = None
            continue
        if SEPARATOR.match(line.strip()):
            continue
        if header is None:
            if i + 1 < len(lines) and SEPARATOR.match(lines[i + 1].strip()):
                header = [h.lower() for h in cells(line)]
            continue
        row = cells(line)
        if section in ("How to read the tables", "Keeping this document current"):
            continue
        entry = {"section": section, "subsection": subsection, "line": i + 1}
        for name, value in zip(header, row):
            entry[name] = value
        entry["routine"] = row[0]
        method = " ".join(v for k, v in entry.items() if k in ("validation", "method"))
        entry["kinds"] = kinds_in(method) or kinds_in(" ".join(row[1:2]))
        if not entry["kinds"] and section.startswith("NIST"):
            entry["kinds"] = ["Certified"]
        entry["tests"] = tests_in(row)
        routines.append(entry)
    return routines


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "docs/validation.md"
    with open(path, encoding="utf-8") as f:
        routines = parse(f.read())
    json.dump({"source": path, "routines": routines}, sys.stdout, ensure_ascii=False, indent=1)
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()
