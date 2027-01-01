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
import contextlib
import io
import json
import math
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor

import ifcopenshell
import ifcopenshell.validate

BIMOWL = os.environ.get("BIMOWL", "target/release/bimowl")
# bimowl kind -> IFC class; openings also carry one IfcOpeningElement per door and window
CLASSES = {
    "wall": "IfcWall", "slab": "IfcSlab", "column": "IfcColumn", "beam": "IfcBeam",
    "door": "IfcDoor", "window": "IfcWindow", "space": "IfcSpace", "stair": "IfcStair",
    "railing": "IfcRailing", "ramp": "IfcRamp", "footing": "IfcFooting",
    "duct": "IfcDuctSegment", "pipe": "IfcPipeSegment", "tray": "IfcCableCarrierSegment",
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
    "footing": {"length": "Length", "volume": "NetVolume"},
    "duct": {"length": "Length", "surface": "OuterSurfaceArea"},
    "pipe": {"length": "Length", "surface": "OuterSurfaceArea"}, "tray": {"length": "Length"}, "drain": {"length": "Length"},
    "ramp": {"length": "Length", "area": "NetArea", "volume": "NetVolume"},
}
RAIN = ("GUTTER", "DOWNPIPE", "ROOFDRAIN", "OVERFLOW")
LENGTHS = {"length", "height", "perimeter"}


# what stands on the plot, by the kinds `bimowl qto --by element` gives parts of terraces
PLOT = {"wall": "IfcWall", "guard": "IfcRailing", "steps": "IfcStair", "drive": "IfcRamp", "ramp": "IfcRamp",
        "hedge": "IfcGeographicElement", "fence": "IfcRailing", "bed": "IfcGeographicElement", "light": "IfcLightFixture",
        "tree": "IfcGeographicElement"}
PLOT_NAMES = {"length": "Length", "area": "NetArea", "volume": "NetVolume", "risers": "NumberOfRiser", "plants": "Plants"}


def on_plot(e):
    """Whether a product is contained in the site, not in a storey."""
    return any(r.RelatingStructure.is_a("IfcSite") for r in getattr(e, "ContainedInStructure", ()))


def terraces(f, site):
    """Parts of terraces on the plot: class, stored quantities and, for walls, the volume the
    kernel finds, against `bimowl qto --by element` (m)."""
    import ifcopenshell.geom
    import ifcopenshell.util.element
    import ifcopenshell.util.shape
    settings = ifcopenshell.geom.settings()
    by_tag = {e.Tag: e for e in f.by_type("IfcElement") if on_plot(e)}
    counted = {x["id"] for x in site}
    land = [t for t, e in by_tag.items() if e.is_a("IfcGeographicElement") and t not in counted]
    earth = ifcopenshell.util.element.get_psets(f.by_type("IfcSite")[0], qtos_only=True)
    earth = earth.get("Bimowl_EarthQuantities", {})
    errs = []
    for t in land:  # the ground: no quantities, a body the kernel can build
        g = ifcopenshell.geom.create_shape(settings, by_tag.pop(t)).geometry
        if ifcopenshell.util.shape.get_volume(g) <= 0.0:
            errs.append(f"{t}: no volume")
    for x in site:
        name, q = x["id"], x["q"]
        if x["kind"] in ("cut", "fill"):
            if abs(earth.get(name, -1.0) - q["volume"]) > QTO_TOLERANCE:
                errs.append(f"{name}: {earth.get(name)} m3 in IFC, {q['volume']} in qto")
            continue
        e = by_tag.pop(name, None)
        if e is None or not e.is_a(PLOT[x["kind"]]):
            errs.append(f"{name}: not on the plot as {PLOT[x['kind']]}")
            continue
        got = next(iter(ifcopenshell.util.element.get_psets(e, qtos_only=True).values()), {})
        for m, v in q.items():
            if m == "count":
                continue
            w = got.get(PLOT_NAMES[m], -1.0) / (1000.0 if m in LENGTHS else 1.0)
            if abs(w - v) > QTO_TOLERANCE:
                errs.append(f"{name}: {m} {w} in IFC, {v} in qto")
        g = ifcopenshell.geom.create_shape(settings, e).geometry
        v = ifcopenshell.util.shape.get_volume(g)
        if v <= 0.0 or "volume" in q and abs(v - q["volume"]) > VOLUME_TOLERANCE * q["volume"]:
            errs.append(f"{name}: kernel volume {v:.4f}, {q.get('volume')} in qto")
    errs += [f"{t}: on the plot and not in qto" for t in by_tag]
    return errs[:5], len(site)


def of_kind(f, kind):
    """Products of a kind; a raft is a slab to IFC (BASESLAB) and a footing to us."""
    found = [e for e in f.by_type(CLASSES[kind], include_subtypes=False) if not on_plot(e)]
    if kind == "slab":
        return [e for e in found if e.PredefinedType != "BASESLAB"]
    if kind == "footing":
        return found + [e for e in f.by_type("IfcSlab") if e.PredefinedType == "BASESLAB"]
    return found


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


def lower_edges(c):
    """The upright faces one sees where a ceiling has a lower border (m2), from the outlines and
    heights of its bodies: the field, the band and with light in it a lip."""
    solids = [x for x in c.Representation.Representations[0].Items if x.is_a("IfcExtrudedAreaSolid")]
    if not 2 <= len(solids) <= 3:
        return 0.0
    def rings(x):
        a = x.SweptArea
        curves = [a.OuterCurve, *(getattr(a, "InnerCurves", None) or ())]
        return [[p.Coordinates for p in r.Points[:-1]] for r in curves]
    def pieces(r):
        return zip(r, r[1:] + r[:1])
    def near(p, q):
        return math.dist(p, q) < 1.0
    field, band, *lip = solids
    z = [x.Position.Location.Coordinates[2] for x in (field, band)]
    rim = rings(field)[0]
    # what the band shares with the field
    back = [(a, b) for r in rings(band) for a, b in pieces(r)
            if any(near(a, p) for p in rim) and any(near(b, p) for p in rim)]
    area = sum(math.dist(a, b) for a, b in back) * (z[0] - z[1])
    for x in lip:
        outer, *inner = rings(x)
        if inner:
            front = pieces(inner[0])
        else:
            (px, py), (qx, qy) = back[0]
            def off(p):
                return abs((p[0] - px) * (qy - py) - (p[1] - py) * (qx - px)) / math.dist(*back[0]) > 1.0
            front = [(a, b) for a, b in pieces(outer) if off(a) and off(b)]
        area += sum(math.dist(a, b) for a, b in front) * x.Depth
    return area / 1e6


def kernel(f, kinds):
    """Volume per kind, and the area slabs have on top, from IfcOpenShell's geometry kernel (m)."""
    import ifcopenshell.geom
    import ifcopenshell.util.shape
    settings = ifcopenshell.geom.settings()
    settings.set("use-world-coords", True)
    out = {}
    for kind in kinds:
        total, area = 0.0, 0.0
        for e in of_kind(f, kind):
            if kind == "space" and e.PredefinedType == "PARKING":
                continue  # rows of bays have an area only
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


def coverings(f, d):
    """Areas of what rooms wear, stored and (ceilings) from the kernel, against the takeoff (m2)."""
    import ifcopenshell.geom
    import ifcopenshell.util.element
    settings = ifcopenshell.geom.settings()
    rows = json.loads(subprocess.run([BIMOWL, "qto", d, "--by", "layer", "--json"],
                                     check=True, capture_output=True, text=True).stdout)["rows"]
    want, stored, body = {}, {}, {}
    for r in rows:
        # a line of light in a ceiling has metres only and no body in the IFC
        if r["on"] in ("floor", "walls", "ceiling") and "area" in r["q"]:
            key = (r["on"], r["material"])
            want[key] = want.get(key, 0.0) + r["q"]["area"]
    for c in f.by_type("IfcCovering"):
        key = (c.Name, ifcopenshell.util.element.get_material(c).Name)
        q = ifcopenshell.util.element.get_psets(c, qtos_only=True)
        q = q.get("Qto_CoveringBaseQuantities", {}).get("NetArea", 0.0)
        stored[key] = stored.get(key, 0.0) + q
        if c.Representation:
            g = ifcopenshell.geom.create_shape(settings, c).geometry
            body[key] = body.get(key, 0.0) + upper_area(g) + lower_edges(c)
        elif c.Name == "ceiling":
            body[key] = body.get(key, 0.0)
    errs = []
    for got, name in ((stored, "stored"), (body, "kernel")):
        keys = [k for k in want if name == "stored" or k[0] == "ceiling"]
        for k in sorted(set(keys) | set(got)):
            a, b = got.get(k, 0.0), want.get(k, 0.0)
            if abs(a - b) > VOLUME_TOLERANCE * max(b, 1e-9):
                errs.append(f"covering {k[1]} on {k[0]}: {a:.3f} {name}, {b:.3f} in qto")
    return errs, sum(body.values())


def runs(f):
    """The body of every duct, pipe and tray lies round its axis with the section of its type (mm)."""
    import ifcopenshell.geom
    import ifcopenshell.util.element
    import ifcopenshell.util.shape
    settings = ifcopenshell.geom.settings()  # in the coordinates of the element
    errs = []
    segments = [e for c in ("duct", "pipe", "tray") for e in f.by_type(CLASSES[c])]
    # gutters and downpipes stand upright or are open: no axis
    segments = [e for e in segments if e.ObjectType not in ("GUTTER", "DOWNPIPE")]
    for e in segments:
        psets = ifcopenshell.util.element.get_psets(ifcopenshell.util.element.get_type(e))
        said = {k: v for s in psets.values() for k, v in s.items()}
        wide = next(said[k] for k in ("NominalDiameterOrWidth", "NominalDiameter", "NominalWidth") if k in said)
        high = said.get("NominalHeight", wide)
        area = wide * high if "NominalHeight" in said else math.pi * wide ** 2 / 4
        axis = next(r for r in e.Representation.Representations if r.RepresentationIdentifier == "Axis")
        lines = [[q.Coordinates for q in l.Points] for l in axis.Items]
        long = sum(math.dist(a, b) for a, b in lines)
        g = ifcopenshell.geom.create_shape(settings, e).geometry
        ups = [a[:2] == b[:2] for a, b in lines]
        upright = all(ups)
        for i, half in enumerate((wide / 2, wide / 2, 0.0 if upright else high / 2)):
            on, v = [q[i] for l in lines for q in l], [x * 1000 for x in g.verts[i::3]]
            low, top = min(on) - min(v), max(v) - max(on)
            # water goes up to its taps: a piece upright ends flat at its top
            least = half if i == 2 and not any(ups) else 0.0
            if min(low, top) < least - 0.5 or max(low, top) > half + 0.5:
                errs.append(f"{e.Tag}: body goes {low:.1f} and {top:.1f} mm beyond its axis, not {half}")
        # a branch starts beside the piece it leaves
        part = ifcopenshell.util.shape.get_volume(g) * 1e9 / (long * area)
        if not 0.9 < part < 1.005:
            errs.append(f"{e.Tag}: {part:.3f} of the volume of its length")
        if not any(r.is_a("IfcRelAssignsToGroup") for r in e.HasAssignments):
            errs.append(f"{e.Tag}: in no system")
    return errs[:5], len(segments)


def zones(f, d):
    """One IfcZone for each home of `bimowl homes`, with its rooms and areas; the rooms of the
    kernel hold at least the net area."""
    import ifcopenshell.util.element
    homes = json.loads(subprocess.run([BIMOWL, "homes", d, "--json"],
                                      check=True, capture_output=True, text=True).stdout)["homes"]
    found = {z.Name: z for z in f.by_type("IfcZone")}
    errs = [] if len(found) == len(homes) else [f"{len(found)} zones, {len(homes)} homes"]
    for h in homes:
        z = found.get(h["id"])
        if z is None:
            errs.append(f"{h['id']}: no zone")
            continue
        rooms = {x.GlobalId for r in z.IsGroupedBy for x in r.RelatedObjects
                 if x.is_a("IfcSpace")}
        if len(rooms) < len(h["spaces"]):
            errs.append(f"{h['id']}: {len(rooms)} rooms in the zone, {len(h['spaces'])} in the home")
        got = ifcopenshell.util.element.get_psets(z).get("Bimowl_HomeQuantities", {})
        for key, name in (("net_m2", "NetFloorArea"), ("gross_m2", "GrossFloorArea")):
            if abs(got.get(name, 0.0) - h[key]) > 0.0051:
                errs.append(f"{h['id']}: {name} {got.get(name)}, {h[key]} in the model")
    return errs[:5], len(homes)


def laid(f):
    """The thickness of layered walls and slabs lies where the layer set usage says (mm)."""
    import ifcopenshell.geom
    import ifcopenshell.util.element
    settings = ifcopenshell.geom.settings()  # in the coordinates of the element
    errs, n = [], 0
    for rel in f.by_type("IfcRelAssociatesMaterial"):
        u = rel.RelatingMaterial
        if not u.is_a("IfcMaterialLayerSetUsage"):
            continue
        axis = {"AXIS2": 1, "AXIS3": 2}[u.LayerSetDirection]
        total = sum(l.LayerThickness for l in u.ForLayerSet.MaterialLayers)
        a = u.OffsetFromReferenceLine
        b = a + (total if u.DirectionSense == "POSITIVE" else -total)
        for e in rel.RelatedObjects:
            v = ifcopenshell.geom.create_shape(settings, e).geometry.verts[axis::3]
            n += 1
            # a joined end may be cut slanted, never thicker
            if abs(min(v) * 1000 - min(a, b)) > 0.1 or abs(max(v) * 1000 - max(a, b)) > 0.1:
                errs.append(f"{e.Tag}: {min(v):.4f} to {max(v):.4f} m, layers {a} to {b} mm")
    return errs[:5], n


def statuses(f, d, before):
    """`Status` of every element that has one against `bimowl works` (D-184)."""
    import ifcopenshell.util.element
    r = subprocess.run([BIMOWL, "works", d, "--json"], capture_output=True, text=True)
    if r.returncode:
        return [], ""
    part, word = ("down", "DEMOLISH") if before else ("new", "NEW")
    works = json.loads(r.stdout)[part]
    changed = {x["id"] for x in works["elements"] if x["share"] >= 1}
    changed |= {x["id"] for x in works.get("site", [])}
    errs, tally = [], {}
    for e in f.by_type("IfcElement"):
        # the ground has no property set with a status in IFC4
        if any(e.is_a(c) for c in ("IfcOpeningElement", "IfcCovering", "IfcGeographicElement")):
            continue
        sets = ifcopenshell.util.element.get_psets(e, psets_only=True)
        got = [v["Status"] for v in sets.values() if "Status" in v]
        got = [x[0] if isinstance(x, list) else x for x in got]
        want = word if e.Tag in changed else "EXISTING"
        if got != [want]:
            errs.append(f"{e.Tag}: status {got}, {want} in the model")
        tally[want] = tally.get(want, 0) + 1
    return errs[:5], ", " + " ".join(f"{k} {v}" for k, v in sorted(tally.items()))


DETAIL = []


def check_example(d, tmp):
    import ifcopenshell.util.element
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
    placed = [f.by_type(c, include_subtypes=False) for c in ("IfcFurniture", "IfcSanitaryTerminal", "IfcSpaceHeater", "IfcBoiler", "IfcFlowMeter", "IfcUnitaryEquipment", "IfcTank", "IfcElectricDistributionBoard")]
    # a manifold; the ends of water for taps are fittings too
    placed.append([e for e in f.by_type("IfcPipeFitting") if e.PredefinedType == "JUNCTION"])
    if (got := sum(map(len, placed))) != kinds.get("piece", 0):
        errs.append(f"furniture: {got} in IFC, {kinds.get('piece', 0)} in model")
    # gutters, outlets and downpipes
    rain = [e for c in ("IfcPipeSegment", "IfcWasteTerminal") for e in f.by_type(c)
            if e.ObjectType in RAIN]
    if len(rain) != kinds.get("drain", 0):
        errs.append(f"roof water: {len(rain)} in IFC, {kinds.get('drain', 0)} in model")
    want["IfcPipeSegment"] += sum(e.is_a("IfcPipeSegment") for e in rain)
    # those to radiators and taps, as long as `heat --pipes` says
    found = [e for e in f.by_type("IfcPipeSegment") if e.ObjectType == "FOUND"]
    want["IfcPipeSegment"] += len(found)
    told = json.loads(subprocess.run([BIMOWL, "heat", d, "--pipes", "--json"], check=True,
                                     capture_output=True, text=True).stdout or "[]")
    told = sum(sum(n["m"].values()) + sum(x["m"] for x in n.get("floors", [])) for n in told)
    long = sum(q["Length"] for e in found
               for q in ifcopenshell.util.element.get_psets(e, qtos_only=True).values()) / 1000
    if abs(told - long) > 0.1:
        errs.append(f"pipes that were found: {long:.2f} m in IFC, {told:.2f} told")
    # and ducts of extract, as many metres as the takeoff has
    found = [e for e in f.by_type("IfcDuctSegment") if e.ObjectType == "FOUND"]
    want["IfcDuctSegment"] += len(found)
    want["IfcSpace"] += kinds.get("parking", 0)  # rows of bays: predefined type PARKING
    want["IfcOpeningElement"] = sum(kinds.get(k, 0) for k in ("opening", "door", "window"))
    # and the holes that ducts, pipes and trays cut for themselves
    holes = json.loads(subprocess.run([BIMOWL, "services", d, "--json"], check=True,
                                     capture_output=True, text=True).stdout)
    want["IfcOpeningElement"] += sum(h["count"] for h in holes["holes"])
    for cls, n in sorted(want.items()):
        kind = next((k for k, c in CLASSES.items() if c == cls), None)
        found = of_kind(f, kind) if kind else f.by_type(cls, include_subtypes=False)
        got = len(found)
        if got != n:
            errs.append(f"{cls}: {got} in IFC, {n} in model")
    taken = json.loads(subprocess.run([BIMOWL, "qto", d, "--by", "element", "--json"],
                                      check=True, capture_output=True, text=True).stdout)
    rows = taken["rows"]
    terrs, nt = terraces(f, taken.get("site", []))
    qerrs, nq = stored_quantities(f, rows)
    zerrs, nz = zones(f, d)
    serrs, status = statuses(f, d, False)
    errs += qerrs + zerrs + serrs + terrs
    note = f", {nq} quantities" + (f", {nz} homes" if nz else "") + status
    note += f", {nt} parts of terraces" if nt else ""
    if status:  # and the building as it stood
        was = os.path.join(tmp, name + "-before.ifc")
        subprocess.run([BIMOWL, "build", d, "--before", "-o", was], check=True, capture_output=True)
        errs += issues(was)[:5]
        serrs, status = statuses(ifcopenshell.open(was), d, True)
        errs += serrs
        note += f"; before{status[1:]}"
    if stats["elements"] <= VOLUME_MAX_ELEMENTS:
        totals, counts = {}, {}
        for r in rows:
            kind = r["id"].split("/")[1]
            for m in ("volume", "area"):
                if m in r["q"]:
                    totals[(kind, m)] = totals.get((kind, m), 0.0) + r["q"][m]
                    counts[(kind, m)] = counts.get((kind, m), 0) + 1
        kinds_here = [k for k in ("wall", "slab", "column", "beam", "space", "ramp", "footing") if kinds.get(k)]
        got = kernel(f, kinds_here)
        for key, v in sorted(got.items()):
            ref = totals.get(key, 0.0)
            # each element's quantity is rounded to a litre
            rounded = 0.0005 * counts.get(key, 0)
            if abs(v - ref) > max(VOLUME_TOLERANCE * max(ref, 1e-9), rounded):
                errs.append(f"{key[0]} {key[1]}: {v:.3f} in IFC kernel, {ref:.3f} in qto")
        cerrs, ceilings = coverings(f, d)
        rerrs, _ = runs(f)
        cerrs += rerrs
        lerrs, n = laid(f)
        errs += cerrs + lerrs
        if ceilings:
            note += f", ceilings {ceilings:.3f}"
        if n:
            note += f", {n} layer usages"
        note += ", kernel " + " ".join(f"{k}.{m} {v:.3f}" for (k, m), v in sorted(got.items()))
    if errs:
        for e in errs:
            print(f"{name}: error {e}")
        return False
    print(f"{name}: ok ({stats['elements']} elements, {len(f.by_type('IfcRoot'))} rooted{note})")
    return True


def aside(d, tmp, detail):
    """`check_example` in a process of its own: (fine, what it printed)."""
    DETAIL[:] = detail
    with contextlib.redirect_stdout(io.StringIO()) as said:
        fine = check_example(d, tmp)
    return fine, said.getvalue()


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
    # a process for each model, a few at a time; what they say comes in the order given
    with tempfile.TemporaryDirectory() as tmp, ProcessPoolExecutor(min(3, os.cpu_count() or 1)) as pool:
        for fine, said in pool.map(aside, args, [tmp] * len(args), [DETAIL] * len(args)):
            print(said, end="")
            ok &= fine
    return 0 if ok and args else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
