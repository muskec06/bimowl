#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Progress summary: completed steps per phase (from docs/STATUS.md) and test count.

Usage: python3 scripts/progress.py [--no-tests]
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ROW = re.compile(r"^\|\s*\[([^\]]+)\]\([^)]*\)\s*\|\s*([^|]+?)\s*\|\s*([^|]*?)\s*\|\s*$")
PHASE = re.compile(r"^## (Phase \d+)\b")
RESULT = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed")


def steps():
    phase = None
    out = []
    for line in (ROOT / "docs/STATUS.md").read_text(encoding="utf-8").splitlines():
        m = PHASE.match(line)
        if m:
            phase = m.group(1)
            continue
        m = ROW.match(line)
        if m and phase:
            out.append((phase, m.group(1), m.group(2).lower(), m.group(3)))
    return out


def test_count():
    try:
        r = subprocess.run(
            ["cargo", "test", "--workspace", "--quiet"],
            cwd=ROOT, capture_output=True, text=True, timeout=900,
        )
    except (OSError, subprocess.TimeoutExpired) as e:
        return f"unavailable ({e.__class__.__name__})"
    passed = failed = 0
    for line in r.stdout.splitlines():
        m = RESULT.match(line)
        if m:
            passed += int(m.group(1))
            failed += int(m.group(2))
    return f"{passed}/{passed + failed} passed"


def main():
    phases = {}
    for phase, name, state, _commit in steps():
        p = phases.setdefault(phase, {"done": 0, "total": 0, "current": None})
        p["total"] += 1
        if state.startswith("done"):
            p["done"] += 1
        elif p["current"] is None:
            p["current"] = f"{name} ({state})"
    for phase, p in phases.items():
        nxt = f", next: {p['current']}" if p["current"] else ""
        print(f"{phase}: {p['done']}/{p['total']} steps done{nxt}")
    if "--no-tests" not in sys.argv:
        print(f"tests: {test_count()}")


if __name__ == "__main__":
    main()
