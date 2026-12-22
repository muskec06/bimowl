#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Validate bimowl IFC output with IfcOpenShell (an independent oracle, D-010).

  ifc-validate.py <example dir>...        build each with bimowl, validate, compare counts,
                                          the stored base quantities with `bimowl qto`, and
                                          (small models) kernel volumes and slab areas
  ifc-validate.py --detail high <example dir>...   the same with window and door frames
  ifc-validate.py --expect-invalid <ifc>  pass only if the file is NOT valid (fixture test)

One line per file; exit 1 on any failure. Needs `ifcopenshell` (pinned in CI).
"""
import json
import os
import subprocess
import sys
import tempfile

import ifcopenshell
import ifcopenshell.validate

BIMOWL = os.environ.get("BIMOWL", "target/release/bimowl")
# bimowl kind -> IFC class; openings also carry one IfcOpeningElement per door and window
CLASSES = {
    "wall": "IfcWall", "slab": "IfcSlab", "column": "IfcColumn", "beam": "IfcBeam",
    "door": "IfcDoor", "window": "IfcWindow", "space": "IfcSpace", "stair": "IfcStair",
    "railing": "IfcRailing", "ramp": "IfcRamp",
}
VOLUME_MAX_ELEMENTS = 1000  # geometry kernel volumes only on small models (time)
VOLUME_TOLERANCE = 0.005  # 0.5 %, PROJECT.md §7
QTO_TOLERANCE = 0.0006  # qto JSON is rounded to 0.001
# bimowl measure -> base quantity name per kind (lengths are stored in mm)
QTO_NAMES = {
    "wall": {"length": "Length", "height": "Height", "gross_side_area": "GrossSideArea",
             "net_side_area": "NetSideArea", "volume": "NetVolume"},
    "slab": {"area": "NetArea", "perimeter": "Perimeter", "volume": "NetVolume"},
    "column": {"length": "Length", "volume": "NetVolume"},
    "beam": {"length": "Length", "volume": "NetVolume"},
    "door": {"area": "Area"}, "window": {"area": "Area"},
    "space": {"area": "GrossFloorArea", "perimeter": "GrossPerimeter", "volume": "GrossVolume"},
    "stair": {"length": "Length", "risers": "NumberOfRiser"}, "railing": {"length": "Length"},
    "parking": {"area": "GrossFloorArea"},
    "ramp": {"length": "Length", "area": "NetArea", "volume": "NetVolume"},
}
LENGTHS = {"length", "height", "perimeter"}


def issues(path):
    log = ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(path, log, express_rules=True)
    return [s.get("message", str(s)) for s in log.statements]


def upper_area(g):
    """Area of the faces that look up: the footprint of a flat slab, more for one that falls."""
    v, area = g.verts, 0.0
    for i in range(0, len(g.faces), 3):
        a, b, c = (v[3 * k:3 * k + 3] for k in g.faces[i:i + 3])
        p, q = [b[k] - a[k] for k in range(3)], [c[k] - a[k] for k in range(3)]
        n = (p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0])
        size = sum(x * x for x in n) ** 0.5
        if size > 0 and n[2] > 1e-6 * size:
            area += size / 2
    return area


def kernel(f, kinds):
    """Volume per kind, and the area slabs have on top, from IfcOpenShell's geometry kernel (m)."""
    import ifcopenshell.geom
    import ifcopenshell.util.shape
    settings = ifcopenshell.geom.settings()
    settings.set("use-world-coords", True)
    out = {}
    for kind in kinds:
        total, area = 0.0, 0.0
        for e in f.by_type(CLASSES[kind], include_subtypes=False):
            g = ifcopenshell.geom.create_shape(settings, e).geometry
            total += ifcopenshell.util.shape.get_volume(g)
            if kind == "slab":
                area += upper_area(g)
        out[(kind, "volume")] = total
        if kind == "slab":
            out[(kind, "area")] = area
    return out


def products(f):
    """Element ID -> product: elements by Tag, spaces by storey and name."""
    out = {e.Tag: e for e in f.by_type("IfcElement") if getattr(e, "Tag", None)}
    for sp in f.by_type("IfcSpace"):
        storey = sp.Decomposes[0].RelatingObject.Name if sp.Decomposes else ""
        kind = "parking" if sp.PredefinedType == "PARKING" else "space"
        out[f"{storey}/{kind}/{sp.Name}"] = sp
    return out


def stored_quantities(f, rows):
    """Differences between the Qto sets in the file and `bimowl qto --by element`."""
    import ifcopenshell.util.element
    errs, n = [], 0
    by_id = products(f)
    for r in rows:
        kind = r["id"].split("/")[1]
        names = QTO_NAMES.get(kind)
        if not names:
            continue
        e = by_id.get(r["id"])
        if e is None:
            errs.append(f"{r['id']}: not in IFC")
            continue
        sets = ifcopenshell.util.element.get_psets(e, qtos_only=True)
        q = next(iter(sets.values()), {})
        for m, v in r["q"].items():
            if m not in names:
                continue
            got = q.get(names[m])
            if got is None:
                errs.append(f"{r['id']}: no {names[m]}")
                continue
            got = got / 1000.0 if m in LENGTHS else got
            n += 1
            if abs(got - v) > QTO_TOLERANCE:
                errs.append(f"{r['id']}: {names[m]} {got} in IFC, {v} in qto")
    return errs[:5], n


DETAIL = []


def check_example(d, tmp):
    name = os.path.basename(os.path.normpath(d))
    ifc = os.path.join(tmp, name + ".ifc")
    subprocess.run([BIMOWL, "build", d, "-o", ifc, *DETAIL], check=True, capture_output=True)
    stats = json.loads(subprocess.run([BIMOWL, "stats", d, "--json"], check=True,
                                      capture_output=True, text=True).stdout)
    errs = issues(ifc)[:5]
    f = ifcopenshell.open(ifc)
    kinds = stats["kinds"]
    want = {"IfcBuildingStorey": stats["levels"]}
    for k, cls in CLASSES.items():
        want[cls] = kinds.get(k, 0)
    want["IfcSpace"] += kinds.get("parking", 0)  # rows of bays: predefined type PARKING
    want["IfcOpeningElement"] = sum(kinds.get(k, 0) for k in ("opening", "door", "window"))
    for cls, n in sorted(want.items()):
        got = len(f.by_type(cls, include_subtypes=False))
        if got != n:
            errs.append(f"{cls}: {got} in IFC, {n} in model")
    rows = json.loads(subprocess.run([BIMOWL, "qto", d, "--by", "element", "--json"],
                                     check=True, capture_output=True, text=True).stdout)["rows"]
    qerrs, nq = stored_quantities(f, rows)
    errs += qerrs
    note = f", {nq} quantities"
    if stats["elements"] <= VOLUME_MAX_ELEMENTS:
        totals = {}
        for r in rows:
            kind = r["id"].split("/")[1]
            for m in ("volume", "area"):
                if m in r["q"]:
                    totals[(kind, m)] = totals.get((kind, m), 0.0) + r["q"][m]
        kinds_here = [k for k in ("wall", "slab", "column", "beam", "space", "ramp") if kinds.get(k)]
        got = kernel(f, kinds_here)
        for key, v in sorted(got.items()):
            ref = totals.get(key, 0.0)
            if abs(v - ref) > VOLUME_TOLERANCE * max(ref, 1e-9):
                errs.append(f"{key[0]} {key[1]}: {v:.3f} in IFC kernel, {ref:.3f} in qto")
        note += ", kernel " + " ".join(f"{k}.{m} {v:.3f}" for (k, m), v in sorted(got.items()))
    if errs:
        for e in errs:
            print(f"{name}: error {e}")
        return False
    print(f"{name}: ok ({stats['elements']} elements, {len(f.by_type('IfcRoot'))} rooted{note})")
    return True


def main(args):
    if args[:1] == ["--expect-invalid"]:
        bad = [p for p in args[1:] if not issues(p)]
        for p in bad:
            print(f"{p}: error validates, but should not")
        for p in set(args[1:]) - set(bad):
            print(f"{p}: ok (invalid as expected)")
        return 1 if bad or not args[1:] else 0
    if args[:1] == ["--detail"]:
        DETAIL[:] = args[:2]
        args = args[2:]
    ok = True
    with tempfile.TemporaryDirectory() as tmp:
        for d in args:
            ok &= check_example(d, tmp)
    return 0 if ok and args else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
