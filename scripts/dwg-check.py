#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Plans as DWG through LibreDWG and back (D-091).

Usage: dwg-check.py <example dir> ...

`bimowl draw --all` writes every drawing as DXF and, through dxf2dwg of LibreDWG, as DWG; dwg2dxf
turns the DWG into a DXF again.  Both DXF files must hold the same entities: layer, kind, place,
text, dimension, hatch and element id.  dxf2dwg must have nothing to say about our DXF.  This shows
that nothing is lost on the way; it does not show that AutoCAD opens the DWG.
"""
import collections
import glob
import logging
import os
import subprocess
import sys
import tempfile

import ezdxf

BIMOWL = os.environ.get("BIMOWL", "target/release/bimowl")
CACHE = os.environ.get("XDG_CACHE_HOME") or os.path.expanduser("~/.cache")
LIBREDWG = os.environ.get("LIBREDWG", os.path.join(CACHE, "bimowl/libredwg"))


def flat(p, digits=2):
    return tuple(round(float(x), digits) for x in tuple(p)[:2])


def what(e):
    """Layer, kind, the values that make the entity, and its element id."""
    d, kind = e.dxf, e.dxftype()
    if kind == "LINE":
        v = (flat(d.start), flat(d.end))
    elif kind == "LWPOLYLINE":
        v = (e.closed, tuple(tuple(round(x, 3) for x in p) for p in e.get_points("xyb")))
    elif kind == "TEXT":
        v = (flat(d.insert), d.text, round(d.height, 2), round(d.rotation, 2))
    elif kind == "CIRCLE":
        v = (flat(d.center), round(d.radius, 2))
    elif kind == "ARC":
        v = (flat(d.center), *(round(x, 2) for x in (d.radius, d.start_angle, d.end_angle)))
    elif kind == "DIMENSION":
        v = (flat(d.defpoint), flat(d.defpoint2), flat(d.defpoint3), round(d.angle, 2), d.text)
    elif kind == "HATCH":
        v = (d.pattern_name, d.solid_fill, tuple(flat(q, 1) for p in e.paths for q in p.vertices))
    else:
        raise SystemExit(f"dwg-check: does not know {kind}")
    owner = tuple(map(str, e.get_xdata("BIMOWL"))) if e.has_xdata("BIMOWL") else ()
    return d.layer, kind, v, owner


def entities(path):
    return collections.Counter(map(what, ezdxf.readfile(path).modelspace()))


def run(*args):
    r = subprocess.run(args, capture_output=True, text=True, errors="replace")
    return r.returncode, r.stdout, r.stderr


def check(model, tmp):
    problems, total = [], 0
    dxf2dwg = os.path.join(LIBREDWG, "dxf2dwg")
    draw = [BIMOWL, "draw", model, "--all", "-o", tmp]
    for how in (["--dxf"], ["--dwg", "--converter", dxf2dwg]):
        code, out, err = run(*draw, *how)
        if code:
            return [f"draw {how[0]}: {(out + err).strip()}"], 0, 0
    files = sorted(glob.glob(os.path.join(tmp, "*.dxf")))
    for dxf in files:
        name, dwg, back = os.path.basename(dxf)[:-4], dxf[:-4] + ".dwg", dxf[:-4] + ".back"
        code, _, said = run(dxf2dwg, "-v1", "-y", "-o", dxf[:-4] + ".again", dxf)
        said = [x for x in said.splitlines() if "ERROR" in x or "Warning" in x]
        if code or said:
            problems.append(f"{name}: dxf2dwg says {said[:1]}")
        if open(dwg, "rb").read(6) != b"AC1015":
            problems.append(f"{name}: not an R2000 DWG")
            continue
        run(os.path.join(LIBREDWG, "dwg2dxf"), "-y", "-o", back, dwg)
        a, b = entities(dxf), entities(back)
        total += sum(a.values())
        if a != b:
            lost, new = a - b, b - a
            problems.append(f"{name}: {sum(lost.values())} entities changed, e.g. {next(iter(lost or new))}"[:300])
    return problems, len(files), total


def main():
    models = sys.argv[1:]
    # what dwg2dxf writes around the entities is not ours to judge
    logging.getLogger("ezdxf").setLevel(logging.CRITICAL)
    bad = not models
    for model in models:
        with tempfile.TemporaryDirectory(prefix="bimowl-dwg-") as tmp:
            problems, files, total = check(model, tmp)
        print(f"{model}: {files} DWG files, {total} entities, {'ok' if not problems else 'failed'}")
        for p in problems[:5]:
            print(f"  error {p}")
        bad = bad or bool(problems)
    sys.exit(1 if bad else 0)


main()
