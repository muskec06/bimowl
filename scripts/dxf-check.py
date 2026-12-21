#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Audit the DXF plans of the examples with ezdxf (MIT, out of process, D-043).

Usage: dxf-check.py <example dir> ...

Draws every level of each example with target/release/bimowl (or $BIMOWL) `draw --all --dxf`
into a temporary directory.  For every file: ezdxf reads it, recover reports no errors and no
fixes, the auditor reports none either, the version is AC1015, the layer table is exactly the
drawing layers, and the model space holds one entity per primitive (the count `bimowl draw`
printed).  One summary line per example.
"""
import os
import re
import subprocess
import sys
import tempfile

import ezdxf
from ezdxf import recover

LAYERS = {
    "0", "Defpoints", "S-GRID", "S-SLAB-EDGE", "A-WALL", "A-WALL-HATCH", "A-WALL-PRJ", "S-COLS",
    "S-COLS-HATCH", "S-SLAB", "S-SLAB-HATCH", "A-DOOR", "A-GLAZ", "A-STAIR", "A-HRAL", "A-AREA", "A-LEVEL", "A-ANNO", "A-DIMS",
}


def check(path, expected):
    problems = []
    try:
        doc = ezdxf.readfile(path)
    except Exception as e:  # noqa: BLE001 - any read failure is a finding
        return [f"read: {e}"]
    _, fixes = recover.readfile(path)
    if fixes.has_errors or fixes.has_fixes:
        problems += [f"recover: {m.message}" for m in fixes.errors + fixes.fixes]
    auditor = doc.audit()
    problems += [f"audit error: {e.message}" for e in auditor.errors]
    problems += [f"audit fix: {f.message}" for f in auditor.fixes]
    if doc.dxfversion != "AC1015":
        problems.append(f"version {doc.dxfversion}, expected AC1015")
    declared = {layer.dxf.name for layer in doc.layers}
    if declared != LAYERS:
        problems.append(f"layers {sorted(declared ^ LAYERS)} differ")
    msp = list(doc.modelspace())
    used = {e.dxf.layer for e in msp}
    if not used <= declared:
        problems.append(f"undeclared layers {sorted(used - declared)}")
    if len(msp) != expected:
        problems.append(f"{len(msp)} entities, expected {expected}")
    for e in msp:
        if e.dxftype() == "DIMENSION" and e.get_geometry_block() is None:
            problems.append(f"dimension {e.dxf.handle} without block")
            break
    return problems


BIMOWL = os.environ.get(
    "BIMOWL", os.path.join(os.path.dirname(__file__), "..", "target", "release", "bimowl")
)
WROTE = re.compile(r"^wrote (.+\.dxf): ([\d,]+) primitives")


def main(args):
    if not args:
        print("usage: dxf-check.py <example dir> ...", file=sys.stderr)
        return 2
    bad = 0
    for example in args:
        with tempfile.TemporaryDirectory() as tmp:
            run = subprocess.run(
                [BIMOWL, "draw", example, "--all", "--dxf", "-o", tmp],
                capture_output=True, text=True, check=False,
            )
            files = [(m[1], int(m[2].replace(",", ""))) for m in map(WROTE.match, run.stdout.splitlines()) if m]
            if run.returncode != 0 or not files:
                bad += 1
                print(f"{example}: draw failed\n  {run.stdout.strip()[-300:]}{run.stderr.strip()[-300:]}")
                continue
            failed = 0
            for path, n in files:
                problems = check(path, n)
                if problems:
                    failed += 1
                    print(f"{os.path.basename(path)}: {len(problems)} problems")
                    for p in problems[:10]:
                        print(f"  {p}")
            entities = sum(n for _, n in files)
            status = "ok" if not failed else f"{failed} files with problems"
            print(f"{example}: {len(files)} DXF files, {entities} entities, {status}")
            bad += bool(failed)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
