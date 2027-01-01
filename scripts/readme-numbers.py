#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Writes the example numbers in README.md from `bimowl stats --json` (CLAUDE.md: honest claims).

Usage: python3 scripts/readme-numbers.py [--check | --times]
  --check  exit 1 if README.md is out of date instead of writing it (times are not looked at)
  --times  also measure how long tower-30 and flats-40 take, with target/release/bimowl
"""
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
START, END = "<!-- numbers:start -->", "<!-- numbers:end -->"
EXAMPLES = ["house", "office", "residential-6", "courtyard", "podium-tower", "round-tower", "school", "bend", "villa", "timber-house", "tower-30"]


LARGE = ["examples/tower-30", "tests/fixtures/flats-40"]
T0, T1 = "<!-- times:start -->", "<!-- times:end -->"


def stats(path):
    out = subprocess.run(
        ["cargo", "run", "-q", "-p", "bimowl-cli", "--", "stats", path, "--json"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout
    return json.loads(out)


def table():
    rows = ["| Example | Levels | Elements | Source lines (files) | Largest kinds |",
            "| --- | ---: | ---: | ---: | --- |"]
    for name in EXAMPLES:
        s = stats(f"examples/{name}")
        kinds = sorted(s["kinds"].items(), key=lambda kv: -kv[1])[:3]
        top = ", ".join(f"{n:,} {k}s" for k, n in kinds)
        rows.append(f"| [{name}](examples/{name}) | {s['levels']} | {s['elements']:,} | "
                    f"{s['source_lines']} ({s['files']}) | {top} |")
    return "\n".join(rows)


def once(args):
    """(seconds, MB) of one run."""
    start = time.perf_counter()
    p = subprocess.Popen([ROOT / "target/release/bimowl", *args], cwd=ROOT,
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    _, status, used = os.wait4(p.pid, 0)
    took = time.perf_counter() - start
    if status:
        sys.exit(f"failed: bimowl {' '.join(args)}")
    return took, used.ru_maxrss / 1024


def times():
    """The best of three runs, on whatever machine this is."""
    rows = ["| Model | Elements | Source lines | `check` | `build` (IFC) | `qto` | `clash` | `draw --all` | Most memory |",
            "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
    for path in LARGE:
        s = stats(path)
        with tempfile.TemporaryDirectory() as out:
            runs = [["check", path], ["build", path, "-o", f"{out}/m.ifc"], ["qto", path], ["clash", path],
                    ["draw", path, "--all", "-o", f"{out}/d"]]
            got = [min(once(r) for _ in range(3)) for r in runs]
        cells = " | ".join(f"{t:.2f} s" for t, _ in got)
        rows.append(f"| {path.split('/')[-1]} | {s['elements']:,} | {s['source_lines']} | {cells} | "
                    f"{max(m for _, m in got):.0f} MB |")
    model = next((x.split(":")[1].strip() for x in open("/proc/cpuinfo") if x.startswith("model name")), "one core")
    return "\n".join(rows) + f"\n\nOne thread, {model}, the best of three."


def main():
    readme = ROOT / "README.md"
    text = readme.read_text(encoding="utf-8")
    a, b = text.index(START) + len(START), text.index(END)
    new = text[:a] + "\n" + table() + "\n" + text[b:]
    if "--times" in sys.argv:
        a, b = new.index(T0) + len(T0), new.index(T1)
        new = new[:a] + "\n" + times() + "\n" + new[b:]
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
