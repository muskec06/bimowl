#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""What Revit's IFC importer needs and IDS cannot say (D-093, docs/REVIT.md).

Usage: revit-check.py <example dir> ...

Builds the IFC of every model and checks, after the source of the importer
(github.com/Autodesk/revit-ifc, read at a4c1b4a):
  - schema IFC4, the newest one it takes without a warning;
  - level names, grid names and GlobalIds occur once: levels and shapes are found again on a
    reload by GlobalId, grid lines by name;
  - no edge or extrusion is shorter than 0.8 mm, Revit's shortest curve;
  - every slab is itself FLOOR, ROOF or BASESLAB: a USERDEFINED one becomes a generic model,
    whatever its type says;
  - every material has a colour, or Revit paints it grey;
  - with one level higher, every GlobalId is the same as before.
It does not run Revit.
"""
import collections
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile

import ifcopenshell

BIMOWL = os.environ.get("BIMOWL", "target/release/bimowl")
SHORTEST = 0.8


def build(model, out):
    r = subprocess.run([BIMOWL, "build", model, "-o", out], capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"revit-check: build {model}: {(r.stdout + r.stderr).strip()[:300]}")
    return ifcopenshell.open(out)


def edges(f):
    for c in f.by_type("IfcPolyline"):
        p = [q.Coordinates for q in c.Points]
        yield from ((c, math.dist(a, b)) for a, b in zip(p, p[1:]))
    for c in f.by_type("IfcIndexedPolyCurve"):
        p = c.Points.CoordList
        for s in c.Segments or [(i, i + 1) for i in range(1, len(p))]:
            i = getattr(s, "wrappedValue", s)
            yield from ((c, math.dist(p[a - 1], p[b - 1])) for a, b in zip(i, i[1:]))
    yield from ((e, e.Depth) for e in f.by_type("IfcExtrudedAreaSolid"))


def ids(f):
    return {e.GlobalId for e in f.by_type("IfcRoot")}


def higher(model, tmp):
    """A copy of the model with its last `level … at …` 100 mm higher; None if there is none."""
    copy = os.path.join(tmp, "changed", os.path.basename(model.rstrip("/")))
    shutil.copytree(model, copy)
    for name in sorted(os.listdir(copy)):
        path = os.path.join(copy, name)
        if name.endswith(".bimowl"):
            text = open(path, encoding="utf-8").read()
            found = list(re.finditer(r"(?m)^level \S+ at (-?\d+)", text))
            if found:
                m = found[-1]
                text = text[:m.start(1)] + str(int(m[1]) + 100) + text[m.end(1):]
                open(path, "w", encoding="utf-8").write(text)
                return copy
    return None


def check(model, tmp):
    f = build(model, os.path.join(tmp, "a.ifc"))
    if f.schema_identifier != "IFC4":
        yield f"schema {f.schema_identifier}"
    for what, names in [("level", [s.Name for s in f.by_type("IfcBuildingStorey")]),
                        ("grid", [a.AxisTag for a in f.by_type("IfcGridAxis")]),
                        ("GlobalId", [e.GlobalId for e in f.by_type("IfcRoot")])]:
        twice = [n for n, k in collections.Counter(names).items() if k > 1]
        if twice:
            yield f"{what} {twice[0]} occurs twice"
    short = [(e, d) for e, d in edges(f) if d < SHORTEST]
    if short:
        yield f"{len(short)} edges under {SHORTEST} mm, e.g. {short[0][1]:.3f} in {short[0][0].is_a()}"
    for x in f.by_type("IfcSlab"):
        if x.PredefinedType not in ("FLOOR", "ROOF", "BASESLAB"):
            yield f"slab {x.Tag} is {x.PredefinedType}"
    for m in f.by_type("IfcMaterial"):
        styles = [s for d in m.HasRepresentation for r in d.Representations for i in r.Items for s in i.Styles]
        if not any(x.is_a("IfcSurfaceStyleShading") for s in styles for x in s.Styles):
            yield f"material {m.Name} has no colour"
    changed = higher(model, tmp)
    if changed is None:
        yield "no level to move"
        return
    g = build(changed, os.path.join(tmp, "b.ifc"))
    if [s.Elevation for s in f.by_type("IfcBuildingStorey")] == [s.Elevation for s in g.by_type("IfcBuildingStorey")]:
        yield "the change moved no storey"
    # one step more on the way to a door is a new stair; what was there keeps its id
    if ids(f) - ids(g):
        yield f"{len(ids(f) - ids(g))} GlobalIds change with the height of a level"


def main():
    bad = len(sys.argv) < 2
    for model in sys.argv[1:]:
        with tempfile.TemporaryDirectory(prefix="bimowl-revit-") as tmp:
            problems = list(check(model, tmp))
        print(f"{model}: {'ok' if not problems else 'failed'}")
        for p in problems[:5]:
            print(f"  error {p}")
        bad = bad or bool(problems)
    sys.exit(1 if bad else 0)


main()
