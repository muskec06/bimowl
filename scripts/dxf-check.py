#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Audit the DXF plans of the examples with ezdxf (MIT, out of process, D-043).

Usage: dxf-check.py <example dir> ...

Draws every level of each example with target/release/bimowl (or $BIMOWL) `draw --all --dxf`
into a temporary directory.  For every file: ezdxf reads it, recover reports no errors and no
fixes, the auditor reports none either; the raw file, before ezdxf completes it, has the plot
styles, classes and handles AutoCAD asks for; the version is AC1015, the layer table is exactly the
drawing layers and that of the title block, and the model space holds one entity per primitive (the
count `bimowl draw` printed) beside border and title block.  One summary line per example.
"""
import os
import re
import subprocess
import sys
import tempfile

import ezdxf
from ezdxf import recover

BLOCK = "A-ANNO-TTLB"  # border, title block and cover
LAYERS = {
    "0", "Defpoints", "C-PROP", "C-SETB", "C-ROAD", "C-BLDG", "L-PVMT", "L-WALL", "L-POOL", "L-TREE", "L-FURN", "L-LITE", "A-OVHD", "A-BGND", "S-GRID", "S-SLAB-EDGE", "A-WALL", "A-WALL-HATCH", "A-WALL-PRJ", "S-COLS",
    "A-WALL-LAYR", "A-CLNG", "S-COLS-HATCH", "S-SLAB", "S-SLAB-HATCH", "S-FNDN", "S-FNDN-HATCH", "M-HOTW-SUPP", "M-HOTW-RETN", "P-DOMW-COLD", "P-DOMW-HOTW", "P-SANR-PIPE", "M-HVAC-EXHS", "M-HVAC-SPLY", "M-HVAC-RETN", "A-DOOR", "A-GLAZ", "A-OPNG", "A-STAIR", "A-LIFT", "A-HRAL", "A-PRKG", "A-FURN", "P-FIXT", "M-DUCT", "P-PIPE", "P-STRM", "E-TRAY", "A-AREA", "A-LEVEL", "A-ANNO", "A-DIMS",
    BLOCK,
}

ROOMS = {"A-WALL-PATT", "P-DOMW", "P-SANR", "E-POWR", "E-LITE", "E-LITE-SWCH", "E-DATA", "A-PRKG-WAYS", "A-PRKG-NONE", "A-ACCS-WAYS", "A-ACCS-TURN", "A-ACCS-NONE"}  # joints of tiles, points for fitters, the way of a car
WORKS = {"A-DEMO", "A-DEMO-HATCH", "A-NEWW", "A-NEWW-HATCH", "P-PIPE-EXST"}


def raw(path):
    """What AutoCAD needs and ezdxf quietly adds when it reads a file (D-077)."""
    data = open(path, "rb").read()
    problems = [] if data.isascii() else ["not ASCII: R2000 text is not Unicode"]
    lines = data.decode("utf-8", "replace").split("\n")
    records, seed = [], None
    for code, value in zip(lines[0::2], lines[1::2]):
        code, value = int(code), value.strip()
        if code == 0:
            records.append((value, []))
        elif records:
            records[-1][1].append((code, value))
    handles = {}
    for kind, tags in records:
        own = 105 if kind == "DIMSTYLE" else 5
        if kind == "SECTION" and (2, "HEADER") in tags:
            seed = next(v for (c, v), (_, n) in zip(tags[1:], tags) if n == "$HANDSEED")
            continue
        for h in [v for c, v in tags if c == own]:
            if h in handles:
                problems.append(f"handle {h} twice")
            handles[h] = (kind, tags)
    if max(int(h, 16) for h in handles) >= int(seed, 16):
        problems.append("$HANDSEED is not above every handle")
    for kind, tags in records:
        for c, v in tags:
            if c in (330, 340, 350, 360, 390) and v != "0" and v not in handles:
                problems.append(f"{kind}: {c} points to {v}, which does not exist")
    root = next(t for k, t in records if k == "DICTIONARY")
    named = {root[i][1]: root[i + 1][1] for i in range(len(root) - 1) if root[i][0] == 3}
    kind, tags = handles.get(named.get("ACAD_PLOTSTYLENAME"), (None, []))
    normal = dict(tags).get(340)
    if kind != "ACDBDICTIONARYWDFLT" or handles.get(normal, ("",))[0] != "ACDBPLACEHOLDER":
        problems.append("no plot style names (ACAD_PLOTSTYLENAME)")
    for kind, tags in records:
        if kind == "LAYER" and (normal is None or dict(tags).get(390) != normal):
            problems.append(f"layer {dict(tags)[2]} without plot style (390)")
    classes = {dict(t).get(1) for k, t in records if k == "CLASS"}
    for k in {"ACDBDICTIONARYWDFLT", "ACDBPLACEHOLDER", "LAYOUT"} - classes:
        problems.append(f"no CLASS {k}")
    return problems


def check(path, expected):
    problems = raw(path)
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
    if declared - WORKS - ROOMS != LAYERS:  # only a drawing of works or of a room has those
        problems.append(f"layers {sorted(declared - WORKS - ROOMS ^ LAYERS)} differ")
    msp = list(doc.modelspace())
    used = {e.dxf.layer for e in msp}
    if not used <= declared:
        problems.append(f"undeclared layers {sorted(used - declared)}")
    own = sum(e.dxf.layer != BLOCK for e in msp)
    if own != expected:
        problems.append(f"{own} entities, expected {expected}")
    if len(msp) - own < 5:
        problems.append("no title block")
    for e in msp:
        if e.dxftype() == "DIMENSION" and e.get_geometry_block() is None:
            problems.append(f"dimension {e.dxf.handle} without block")
            break
    return problems


BIMOWL = os.environ.get(
    "BIMOWL", os.path.join(os.path.dirname(__file__), "..", "target", "release", "bimowl")
)
WROTE = re.compile(r"^wrote (.+\.dxf): ([\d,]+) (primitives|drawings)")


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
            files = [(m[1], 0 if m[3] == "drawings" else int(m[2].replace(",", ""))) for m in map(WROTE.match, run.stdout.splitlines()) if m]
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
