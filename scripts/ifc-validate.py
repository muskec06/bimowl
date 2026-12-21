#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Validate bimowl IFC output with IfcOpenShell (an independent oracle, D-010).

  ifc-validate.py <example dir>...        build each with bimowl, validate, compare counts
                                          and (small models) wall/slab volumes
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
}
VOLUME_MAX_ELEMENTS = 1000  # geometry kernel volumes only on small models (time)
VOLUME_TOLERANCE = 0.005  # 0.5 %, PROJECT.md §7


def issues(path):
    log = ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(path, log, express_rules=True)
    return [s.get("message", str(s)) for s in log.statements]


def volumes(f, kinds):
    import ifcopenshell.geom
    import ifcopenshell.util.shape
    settings = ifcopenshell.geom.settings()
    settings.set("use-world-coords", True)
    out = {}
    for kind in kinds:
        total = 0.0
        for e in f.by_type(CLASSES[kind], include_subtypes=False):
            shape = ifcopenshell.geom.create_shape(settings, e)
            total += ifcopenshell.util.shape.get_volume(shape.geometry)
        out[kind] = total  # model units are mm, the kernel works in metres
    return out


def check_example(d, tmp):
    name = os.path.basename(os.path.normpath(d))
    ifc = os.path.join(tmp, name + ".ifc")
    subprocess.run([BIMOWL, "build", d, "-o", ifc], check=True, capture_output=True)
    stats = json.loads(subprocess.run([BIMOWL, "stats", d, "--json"], check=True,
                                      capture_output=True, text=True).stdout)
    errs = issues(ifc)[:5]
    f = ifcopenshell.open(ifc)
    kinds = stats["kinds"]
    want = {"IfcBuildingStorey": stats["levels"]}
    for k, cls in CLASSES.items():
        want[cls] = kinds.get(k, 0)
    want["IfcOpeningElement"] = sum(kinds.get(k, 0) for k in ("opening", "door", "window"))
    for cls, n in sorted(want.items()):
        got = len(f.by_type(cls, include_subtypes=False))
        if got != n:
            errs.append(f"{cls}: {got} in IFC, {n} in model")
    note = ""
    if stats["elements"] <= VOLUME_MAX_ELEMENTS:
        kernel = volumes(f, ["wall", "slab"])
        for k, v in kernel.items():
            ref = stats["volume_m3"].get(k, 0.0)
            if abs(v - ref) > VOLUME_TOLERANCE * max(ref, 1e-9):
                errs.append(f"{k} volume: {v:.3f} m3 in IFC, {ref:.3f} m3 in model")
        note = ", volumes " + " ".join(f"{k} {v:.3f}" for k, v in kernel.items())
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
    ok = True
    with tempfile.TemporaryDirectory() as tmp:
        for d in args:
            ok &= check_example(d, tmp)
    return 0 if ok and args else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
