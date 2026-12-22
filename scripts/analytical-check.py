#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Check `bimowl build --analytical` with IfcOpenShell (an independent reader, D-010).

  analytical-check.py <example dir>...

For each model: the IFC is valid (schema and EXPRESS rules); every node belongs to a member and
has a way to a fixed node; members start and end at nodes they are connected to; the loads of
every case add up to the take-down of `bimowl structure --loads`; the CSV tables say the same as
the IFC. One line per model; exit 1 on any failure. This is no structural analysis (D-009).
"""
import csv
import json
import os
import subprocess
import sys
import tempfile

import ifcopenshell
import ifcopenshell.validate

BIMOWL = os.environ.get("BIMOWL", "target/release/bimowl")
CASES = ("own", "dead", "live")


def close(a, b):
    return abs(a - b) <= max(0.2, 1e-5 * abs(b))


def ring_area(loop):
    """Area of a polygon in space, m2 (length of half the sum of the cross products)."""
    pts = [p.Coordinates for p in loop.Polygon]
    n = [0.0, 0.0, 0.0]
    for a, b in zip(pts, pts[1:] + pts[:1]):
        for i in range(3):
            j, k = (i + 1) % 3, (i + 2) % 3
            n[i] += a[j] * b[k] - a[k] * b[j]
    return sum(v * v for v in n) ** 0.5 / 2e6


def size(on):
    """What a load on a member is multiplied with: 1, length in m, or area in m2."""
    if on.is_a("IfcStructuralPointConnection"):
        return 1.0
    item = on.Representation.Representations[0].Items[0]
    if on.is_a("IfcStructuralCurveMember"):
        a, b = (v.VertexGeometry.Coordinates for v in (item.EdgeStart, item.EdgeEnd))
        return sum((x - y) ** 2 for x, y in zip(a, b)) ** 0.5 / 1000
    return sum(ring_area(b.Bound) * (1 if b.is_a("IfcFaceOuterBound") else -1)
               for b in item.Bounds)


def loose(f, skip=None):
    """Names of the nodes without a way to a fixed node; `skip` leaves out one member."""
    near = {n.id(): [] for n in f.by_type("IfcStructuralPointConnection")}
    of = {}
    for r in f.by_type("IfcRelConnectsStructuralMember"):
        if r.RelatingStructuralMember == skip:
            continue
        near[r.RelatedStructuralConnection.id()].append(r.RelatingStructuralMember.id())
        of.setdefault(r.RelatingStructuralMember.id(), []).append(r.RelatedStructuralConnection.id())
    todo = [n.id() for n in f.by_type("IfcStructuralPointConnection") if n.AppliedCondition]
    seen, used = set(todo), set()
    while todo:
        for m in near[todo.pop()]:
            if m not in used:
                used.add(m)
                new = [n for n in of[m] if n not in seen]
                seen.update(new)
                todo += new
    return [f.by_id(n).Name for n in near if n not in seen or not near[n]]


def check(model, tmp):
    out = os.path.join(tmp, "a.ifc")
    subprocess.run([BIMOWL, "build", model, "-o", os.path.join(tmp, "b.ifc"), "--analytical", out],
                   check=True, capture_output=True)
    errors = []
    log = ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(out, log, express_rules=True)
    errors += [s.get("message", str(s)) for s in log.statements][:3]
    f = ifcopenshell.open(out)
    errors += [f"no way to the ground: {n}" for n in loose(f)[:3]]

    # the ends of every curve member are vertices of nodes it is connected to
    vertex = {n.id(): n.Representation.Representations[0].Items[0].id()
              for n in f.by_type("IfcStructuralPointConnection")}
    held = {}
    for r in f.by_type("IfcRelConnectsStructuralMember"):
        held.setdefault(r.RelatingStructuralMember.id(), set()).add(
            vertex[r.RelatedStructuralConnection.id()])
    curves = f.by_type("IfcStructuralCurveMember")
    for m in curves:
        e = m.Representation.Representations[0].Items[0]
        if {e.EdgeStart.id(), e.EdgeEnd.id()} != held.get(m.id()) or size(m) < 0.001:
            errors.append(f"{m.Name}: ends are not its nodes")
    # the check itself notices a missing member: without its columns the ground is cut off
    if curves and len(loose(f, skip=curves[0])) < len(loose(f)):
        errors.append("self-test failed")

    on = {r.RelatedStructuralActivity.id(): r.RelatingElement
          for r in f.by_type("IfcRelConnectsStructuralActivity")}
    total = json.loads(subprocess.run([BIMOWL, "structure", model, "--loads", "--json"],
                                      check=True, capture_output=True, text=True).stdout)
    tables = {}
    for t in ("nodes", "members", "surfaces", "loads"):
        with open(out[:-4] + f"-{t}.csv", newline="") as h:
            tables[t] = list(csv.DictReader(h))
    ifc = dict.fromkeys(CASES, 0.0)
    for r in f.by_type("IfcRelAssignsToGroup"):
        if not r.RelatingGroup.is_a("IfcStructuralLoadCase"):
            continue
        for a in r.RelatedObjects:
            q = a.AppliedLoad
            force = getattr(q, "ForceZ", None) or getattr(q, "LinearForceZ", None) \
                or getattr(q, "PlanarForceZ", None)
            ifc[r.RelatingGroup.Name] -= force * size(on[a.id()])
    for case in CASES:
        want = total["total"][case] - total["lost"][case]
        table = sum(float(r["total_kN"]) for r in tables["loads"] if r["case"] == case)
        if not close(ifc[case], want) or not close(table, want):
            errors.append(f"{case}: IFC {ifc[case]:.1f}, CSV {table:.1f}, take-down {want:.1f} kN")
    for t, cls in (("nodes", "IfcStructuralPointConnection"), ("members", "IfcStructuralCurveMember"),
                   ("surfaces", "IfcStructuralSurfaceMember")):
        key = t[:-1]
        if {r[key] for r in tables[t]} != {e.Name for e in f.by_type(cls)}:
            errors.append(f"{t}: CSV and IFC differ")
    count = ", ".join(f"{len(v)} {k}" for k, v in tables.items() if k != "loads")
    return errors, f"{count}, {sum(ifc.values()):.0f} kN"


def main(models):
    if not models:
        print(__doc__)
        return 2
    bad = 0
    for m in models:
        with tempfile.TemporaryDirectory() as tmp:
            errors, text = check(m, tmp)
        print(f"{m}: {'error' if errors else 'ok'}: {text}")
        for e in errors[:8]:
            print(f"  error {e}")
        bad += bool(errors)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
