#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Writes the example numbers in README.md from `bimowl stats --json` (CLAUDE.md: honest claims).

Usage: python3 scripts/readme-numbers.py [--check]
  --check  exit 1 if README.md is out of date instead of writing it
"""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
START, END = "<!-- numbers:start -->", "<!-- numbers:end -->"
EXAMPLES = ["house", "office", "residential-6", "courtyard", "podium-tower", "round-tower", "school", "bend", "villa", "tower-30"]


def stats(name):
    out = subprocess.run(
        ["cargo", "run", "-q", "-p", "bimowl-cli", "--", "stats", f"examples/{name}", "--json"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout
    return json.loads(out)


def table():
    rows = ["| Example | Levels | Elements | Source lines (files) | Largest kinds |",
            "| --- | ---: | ---: | ---: | --- |"]
    for name in EXAMPLES:
        s = stats(name)
        kinds = sorted(s["kinds"].items(), key=lambda kv: -kv[1])[:3]
        top = ", ".join(f"{n:,} {k}s" for k, n in kinds)
        rows.append(f"| [{name}](examples/{name}) | {s['levels']} | {s['elements']:,} | "
                    f"{s['source_lines']} ({s['files']}) | {top} |")
    return "\n".join(rows)


def main():
    readme = ROOT / "README.md"
    text = readme.read_text(encoding="utf-8")
    a, b = text.index(START) + len(START), text.index(END)
    new = text[:a] + "\n" + table() + "\n" + text[b:]
    if "--check" in sys.argv:
        if new != text:
            print("readme: example numbers are out of date; run python3 scripts/readme-numbers.py")
            sys.exit(1)
        print("readme: ok")
    else:
        readme.write_text(new, encoding="utf-8")
        print("readme: written")


if __name__ == "__main__":
    main()
