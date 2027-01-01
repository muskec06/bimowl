#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Quantities from a model against those from its own re-imported IFC (docs/PROJECT.md §7).

    ifc-roundtrip.py examples/*/        prints one line per example and kind; exit 1 when a
                                        measure of any type differs by more than 0.5 %

The IFC is read by our own importer; IfcOpenShell checks the same file in ifc-validate.py.
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile

BIMOWL = os.environ.get("BIMOWL", "target/release/bimowl")
LIMIT = 0.5  # per cent
# measures that do not come back
KNOWN = {
    # a cheek of a dormer ends in a point: the body read is a little shorter than its line
    ("dormers", "wall", "W15"): ["length", "height"],
    # a room under a slope is read as high as it is on the average
    ("dormers", "space", "living"): ["high_area"],
    ("dormers", "space", "bath"): ["high_area"],
    ("timber-house", "space", "bath"): ["high_area"],
    ("timber-house", "space", "bedroom"): ["high_area"],
    ("timber-house", "space", "hall"): ["high_area"],
    # cables go over the doors and up the walls by the heights of these rooms
    ("timber-house", "cable", "lights"): ["length"],
    ("timber-house", "cable", "machines"): ["length"],
    ("timber-house", "cable", "sockets"): ["length"],
    # the faces of domes and vaults: the area read is that on the plan
    ("hall", "slab", "V15"): ["area"],
    ("skylights", "slab", "V20"): ["area"],
    # what blades cover: the walls read are the blades
    ("hall", "wall", "FINS"): ["length", "gross_side_area", "net_side_area", "mullion_length"],
    ("hall", "wall", "LV"): ["length", "gross_side_area", "net_side_area", "mullion_length"],
}


def run(*args):
    r = subprocess.run([BIMOWL, *args], capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"bimowl {' '.join(args)}: {r.stdout[-400:]}{r.stderr[-400:]}")
    return r.stdout


def takeoff(path):
    """{(kind, type): {measure: value}} of `bimowl qto --json`."""
    out = run("qto", path, "--json")
    out = json.loads(out)
    rows = {(r["kind"], r["type"]): r["q"] for r in out["rows"]}
    # terraces, which are on the plot
    rows.update({(r["kind"], r["type"]): r["q"] for r in out.get("site", [])})
    # layers of walls and slabs; what rooms wear is not in the import yet
    for r in json.loads(run("qto", path, "--by", "layer", "--json"))["rows"]:
        if r["on"] in ("wall", "slab"):
            rows["layer", f"{r['material']} on {r['on']}"] = r["q"]
    return rows


def main():
    bad = 0
    print(f"{'example':<14}{'kind':<9}{'types':>6}  largest difference per measure, %")
    with tempfile.TemporaryDirectory() as tmp:
        for d in sys.argv[1:]:
            name = pathlib.Path(d).name
            ifc = f"{tmp}/{name}.ifc"
            run("build", d, "-o", ifc)
            ours, back = takeoff(d), takeoff(ifc)
            for key in sorted(ours.keys() ^ back.keys()):
                bad += 1
                print(f"error {name}: {'/'.join(key)} is only on one side")
            for kind in dict.fromkeys(k for k, _ in ours):
                worst, types = {}, 0
                for key, q in ours.items():
                    if key[0] != kind or key not in back:
                        continue
                    types += 1
                    for m, v in q.items():
                        # a curtain wall comes back as one glass wall
                        if kind == "wall" and m in ("glass_area", "mullion_length"):
                            continue
                        if m in KNOWN.get((name, *key), ()):
                            continue
                        w = back[key].get(m)
                        diff = 100.0 if w is None else abs(v - w) / max(abs(v), 1e-9) * 100
                        worst[m] = max(worst.get(m, 0.0), diff)
                        if diff > LIMIT:
                            bad += 1
                            print(f"error {name}: {'/'.join(key)} {m}: {v} became {w}")
                cells = " ".join(f"{m} {x:.3f}" for m, x in worst.items())
                print(f"{name:<14}{kind:<9}{types:>6}  {cells}")
    print(f"roundtrip: {'ok' if not bad else str(bad) + ' differences'} (limit {LIMIT} %)")
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
