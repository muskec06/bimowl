#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Import check on IFC files bimowl did not write.

    foreign-ifc.py [--keep DIR]

Writes a small two-storey building with IfcOpenShell's authoring API (typed and layered
walls, mapped type geometry, steel profiles, breps and tessellations, clipped walls, leaning
extrusions, openings that stick out, a turned site), once in metres and once in millimetres. bimowl reads it, and the
volume of every element it read is compared with IfcOpenShell's geometry kernel. Prints what
was read, skipped and why; exit 1 on an import error, a volume more than 0.5 % off, or an
element that is lost without a warning. Needs `ifcopenshell` (pinned in CI).
"""
import json
import math
import os
import pathlib
import re
import subprocess
import sys
import tempfile

import ifcopenshell
import ifcopenshell.api
import ifcopenshell.geom
import ifcopenshell.util.element
import ifcopenshell.util.shape
import numpy as np

BIMOWL = os.environ.get("BIMOWL", "target/release/bimowl")
LIMIT = 0.005
KINDS = {"wall": "IfcWall", "slab": "IfcSlab", "column": "IfcColumn", "beam": "IfcBeam",
         "space": "IfcSpace"}
OTHERS = {"door": "IfcDoor", "window": "IfcWindow", "stair": "IfcStair"}
call = ifcopenshell.api.run


def matrix(x=0.0, y=0.0, z=0.0, turn=0.0):
    """Placement at x, y, z (m), turned about the vertical by `turn` degrees."""
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    return np.array([[c, -s, 0, x], [s, c, 0, y], [0, 0, 1, z], [0, 0, 0, 1.0]])


def lying(x, y, z):
    """Local z along world x, local y up: a beam from its profile."""
    return np.array([[0, 0, 1, x], [1, 0, 0, y], [0, 1, 0, z], [0, 0, 0, 1.0]])


class Building:
    def __init__(self, prefix):
        f = self.f = call("project.create_file", version="IFC4")
        self.project = call("root.create_entity", f, ifc_class="IfcProject", name="Foreign")
        length = call("unit.add_si_unit", f, unit_type="LENGTHUNIT", prefix=prefix)
        call("unit.assign_unit", f, units=[length])
        model = call("context.add_context", f, context_type="Model")
        self.body = call("context.add_context", f, context_type="Model",
                         context_identifier="Body", target_view="MODEL_VIEW", parent=model)
        self.per_metre = 1.0 if prefix is None else 1000.0
        site = self.entity("IfcSite", "Site")
        house = self.entity("IfcBuilding", "Office")
        self.storeys = [self.entity("IfcBuildingStorey", n) for n in ("Ground", "First")]
        for whole, part in ((self.project, [site]), (site, [house]), (house, self.storeys)):
            call("aggregate.assign_object", f, relating_object=whole, products=part)
        for part, at in ((site, matrix(120, 45, 0, 30)), (house, matrix(120, 45, 0, 30)),
                         (self.storeys[0], matrix(120, 45, 0, 30)),
                         (self.storeys[1], matrix(120, 45, 3, 30))):
            call("geometry.edit_object_placement", f, product=part, matrix=at)
        self.site = matrix(120, 45, 0, 30)

    def entity(self, cls, name):
        return call("root.create_entity", self.f, ifc_class=cls, name=name)

    def place(self, e, storey, at, rep=None):
        """Puts `e` in a storey at `at` (relative to the turned site)."""
        f = self.f
        if rep is not None:
            call("geometry.assign_representation", f, product=e, representation=rep)
        if e.is_a("IfcSpace"):
            call("aggregate.assign_object", f, relating_object=self.storeys[storey], products=[e])
        elif not e.is_a("IfcOpeningElement"):
            call("spatial.assign_container", f, relating_structure=self.storeys[storey],
                 products=[e])
        call("geometry.edit_object_placement", f, product=e, matrix=self.site @ at)
        return e

    def material(self, name):
        return call("material.add_material", self.f, name=name)

    def layered_type(self, cls, name, layers):
        f = self.f
        t = self.entity(cls, name)
        s = call("material.add_material_set", f, name=name, set_type="IfcMaterialLayerSet")
        for material, thickness in layers:
            layer = call("material.add_layer", f, layer_set=s, material=self.material(material))
            call("material.edit_layer", f, layer=layer,
                 attributes={"LayerThickness": thickness * self.per_metre})
        call("material.assign_material", f, products=[t], material=s)
        return t

    def solid(self, outline, depth):
        """Extruded slab-like body."""
        return call("geometry.add_slab_representation", self.f, context=self.body, depth=depth,
                    polyline=outline)

    def box_mesh(self, w, d, h):
        v = [(x, y, z) for z in (0.0, h) for x, y in ((0.0, 0.0), (w, 0.0), (w, d), (0.0, d))]
        faces = [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]]
        return call("geometry.add_mesh_representation", self.f, context=self.body, vertices=[v],
                    faces=[faces], force_faceted_brep=True)

    def wall(self, t, name, storey, x, y, turn, length, height=2.8, thickness=0.2, clip=None):
        rep = call("geometry.add_wall_representation", self.f, context=self.body, length=length,
                   height=height, thickness=thickness, clippings=clip)
        w = self.place(self.entity("IfcWall", name), storey, matrix(x, y, 3 * storey, turn), rep)
        call("type.assign_type", self.f, related_objects=[w], relating_type=t)
        return w

    def hole(self, host, storey, at, rep, name="Opening"):
        o = self.place(self.entity("IfcOpeningElement", name), storey, at, rep)
        call("feature.add_feature", self.f, feature=o, element=host)
        return o


def write(path, prefix):
    b = Building(prefix)
    f, u = b.f, b.per_metre
    outer = b.layered_type("IfcWallType", "Ext 200", [("Plaster", 0.02), ("Brick", 0.18)])
    inner = b.layered_type("IfcWallType", "Int 100", [("Gypsum", 0.1)])
    door_t, window_t = b.entity("IfcDoorType", "D90"), b.entity("IfcWindowType", "W120")
    call("geometry.assign_representation", f, product=door_t, representation=call(
        "geometry.add_door_representation", f, context=b.body, overall_height=2.1,
        overall_width=0.9))
    call("geometry.assign_representation", f, product=window_t, representation=call(
        "geometry.add_window_representation", f, context=b.body, overall_height=1.2,
        overall_width=1.2))
    round_t, steel_t = b.entity("IfcColumnType", "D300"), b.entity("IfcColumnType", "HEB200")
    circle = f.create_entity("IfcCircleProfileDef", "AREA", "D300", None, 0.15 * u)
    heb = f.create_entity("IfcIShapeProfileDef", "AREA", "HEB200", None, 0.2 * u, 0.2 * u,
                          0.009 * u, 0.015 * u, None, None, None)
    rect = f.create_entity("IfcRectangleProfileDef", "AREA", "250x400", None, 0.25 * u, 0.4 * u)
    for t, profile in ((round_t, circle), (steel_t, heb)):
        call("geometry.assign_representation", f, product=t, representation=call(
            "geometry.add_profile_representation", f, context=b.body, profile=profile, depth=2.8))
    chair_t = b.entity("IfcFurnitureType", "Chair")
    call("geometry.assign_representation", f, product=chair_t,
         representation=b.box_mesh(0.5, 0.5, 0.9))

    for s in (0, 1):
        z = 3.0 * s
        # outer walls; on the first floor the east one is cut at 2 m
        level = [{"type": "IfcBooleanClippingResult", "operand_type": "IfcHalfSpaceSolid",
                  "matrix": [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 2.0], [0, 0, 0, 1]]}]
        south = b.wall(outer, "South", s, 0, 0, 0, 10)
        b.wall(outer, "North", s, 0, 7.8, 0, 10)
        # a lean-to end: cut by a plane that falls along the wall
        slope = np.array([[0.96, 0, 0.28, 3.8], [0, 1, 0, 0], [-0.28, 0, 0.96, 2.0],
                          [0, 0, 0, 1.0]]).tolist()
        lean = [{"type": "IfcBooleanClippingResult", "operand_type": "IfcHalfSpaceSolid",
                 "matrix": slope}]
        b.wall(outer, "West", s, 0.2, 0.2, 90, 7.6, clip=lean if s else None)
        b.wall(outer, "East", s, 10, 0.2, 90, 7.6, clip=level if s else None)
        partition = b.wall(inner, "Partition", s, 0.2, 4, 0, 9.6, thickness=0.1)
        # door: opening as a vertical box that sticks out of the wall on both sides
        o = b.hole(partition, s, matrix(2, 3.9, z), call(
            "geometry.add_wall_representation", f, context=b.body, length=0.9, height=2.1,
            thickness=0.3))
        d = b.place(b.entity("IfcDoor", "Door"), s, matrix(2, 4, z))
        d.OverallHeight, d.OverallWidth = 2.1 * u, 0.9 * u
        call("type.assign_type", f, related_objects=[d], relating_type=door_t)
        call("feature.add_filling", f, opening=o, element=d)
        # windows: opening profile pushed sideways through the wall
        for i, x in enumerate((1.5, 6.5)):
            side = f.create_entity("IfcRectangleProfileDef", "AREA", None, None, 1.2 * u, 1.2 * u)
            at = np.array([[1, 0, 0, x + 0.6], [0, 0, 1, -0.1], [0, 1, 0, z + 1.5], [0, 0, 0, 1.0]])
            # x right, y up, z into the wall: left-handed columns are avoided by mirroring x
            at[:, 0] *= -1
            at[0, 0] = -1.0
            o = b.hole(south, s, at, call("geometry.add_profile_representation", f,
                                          context=b.body, profile=side, depth=0.4))
            w = b.place(b.entity("IfcWindow", f"Window {i + 1}"), s, matrix(x, 0, z + 0.9))
            w.OverallHeight, w.OverallWidth = 1.2 * u, 1.2 * u
            call("type.assign_type", f, related_objects=[w], relating_type=window_t)
            call("feature.add_filling", f, opening=o, element=w)
        slab = b.place(b.entity("IfcSlab", "Floor"), s, matrix(0, 0, z - 0.2),
                       b.solid([(0, 0), (10, 0), (10, 8), (0, 8), (0, 0)], 0.2))
        if s:
            b.hole(slab, s, matrix(7, 5, z - 0.5),
                   b.solid([(0, 0), (2, 0), (2, 2), (0, 2), (0, 0)], 1.0), "Stair well")
        for i, (x, t) in enumerate(((3, round_t), (6, round_t), (8, steel_t))):
            c = b.place(b.entity("IfcColumn", f"C{i + 1}"), s, matrix(x, 2, z))
            call("type.assign_type", f, related_objects=[c], relating_type=t)
        for name, profile, y in (("Beam", rect, 2.0), ("Steel beam", heb, 6.0)):
            b.place(b.entity("IfcBeam", name), s, lying(0.2, y, z + 2.6), call(
                "geometry.add_profile_representation", f, context=b.body, profile=profile,
                depth=9.6))
        room = b.place(b.entity("IfcSpace", f"Room {s}"), s, matrix(0.2, 0.2, z),
                       b.solid([(0, 0), (9.6, 0), (9.6, 3.8), (0, 3.8), (0, 0)], 2.6))
        room.LongName = "office"
        chair = b.place(b.entity("IfcFurniture", "Chair"), s, matrix(4, 5, z))
        call("type.assign_type", f, related_objects=[chair], relating_type=chair_t)
    # every parametric profile bimowl knows, standing and lying, outside the building; 100 m
    # long, so that quantities printed to 0.001 m3 show a wrong corner radius
    def profile(cls, *sizes):
        a = f.create_entity(cls, "AREA", cls[3:-10], None)
        for i, v in enumerate(sizes):
            a[3 + i] = v * u
        return a
    for i, p in enumerate((
            profile("IfcIShapeProfileDef", 0.2, 0.2, 0.009, 0.015, 0.018),
            profile("IfcTShapeProfileDef", 0.2, 0.15, 0.01, 0.015, 0.012),
            profile("IfcUShapeProfileDef", 0.2, 0.08, 0.009, 0.0115, 0.0115),
            profile("IfcLShapeProfileDef", 0.15, 0.1, 0.012, 0.012),
            profile("IfcRectangleHollowProfileDef", 0.2, 0.1, 0.01, 0.01, 0.02),
            profile("IfcCircleHollowProfileDef", 0.1, 0.01),
            profile("IfcRoundedRectangleProfileDef", 0.4, 0.3, 0.05),
            circle)):
        solid = lambda: call("geometry.add_profile_representation", f, context=b.body,
                             profile=p, depth=100.0)
        b.place(b.entity("IfcColumn", f"P{i}"), 0, matrix(20, i, 0, 15), solid())
        b.place(b.entity("IfcBeam", f"P{i}"), 0, lying(24, i, 1), solid())

    # a gable drawn in elevation and pushed through its thickness
    def points(cls, *p):
        return f.create_entity(cls, tuple(f.create_entity(
            "IfcCartesianPoint", tuple(float(c) * u for c in q)) for q in p))
    def body(item, kind="SweptSolid"):
        return f.create_entity("IfcShapeRepresentation", b.body, "Body", kind, (item,))
    def axes(o, z=None, x=None):
        d = [f.create_entity("IfcDirection", tuple(map(float, v))) if v else None for v in (z, x)]
        return f.create_entity("IfcAxis2Placement3D", f.create_entity(
            "IfcCartesianPoint", tuple(float(c) * u for c in o)), *d)
    up = f.create_entity("IfcDirection", (0.0, 0.0, 1.0))
    outline = points("IfcPolyline", (0, 0), (6, 0), (6, 3), (3, 4.5), (0, 3), (0, 0))
    b.place(b.entity("IfcWall", "Gable"), 0, matrix(0, 12, 0), body(f.create_entity(
        "IfcExtrudedAreaSolid", f.create_entity("IfcArbitraryClosedProfileDef", "AREA", None,
                                                outline),
        axes((0, 0, 0), (0, -1, 0), (1, 0, 0)), up, 0.25 * u)))
    # a wall under a roof that covers only part of it: bounded half space
    whole = f.create_entity("IfcExtrudedAreaSolid", f.create_entity(
        "IfcArbitraryClosedProfileDef", "AREA", None,
        points("IfcPolyline", (0, 0), (6, 0), (6, 0.2), (0, 0.2), (0, 0))),
        axes((0, 0, 0)), up, 3.0 * u)
    roof = f.create_entity("IfcPolygonalBoundedHalfSpace", f.create_entity(
        "IfcPlane", axes((2, 0, 3), (0.3, 0, 1), (1, 0, -0.3))), False, axes((0, 0, 0)),
        points("IfcPolyline", (3, -1), (5, -1), (5, 1), (3, 1), (3, -1)))
    b.place(b.entity("IfcWall", "Under roof"), 0, matrix(0, 14, 0), body(f.create_entity(
        "IfcBooleanClippingResult", "DIFFERENCE", whole, roof), "Clipping"))
    # rounded plan with an arc
    pts = f.create_entity("IfcCartesianPointList2D", tuple(
        (float(x) * u, float(y) * u) for x, y in ((0, 0), (4, 0), (6, 2), (4, 4), (0, 4))))
    curve = f.create_entity("IfcIndexedPolyCurve", pts, (
        f.create_entity("IfcLineIndex", (1, 2)), f.create_entity("IfcArcIndex", (2, 3, 4)),
        f.create_entity("IfcLineIndex", (4, 5, 1))), False)
    b.place(b.entity("IfcSlab", "Terrace"), 0, matrix(12, 0, 0), body(f.create_entity(
        "IfcExtrudedAreaSolid", f.create_entity("IfcArbitraryClosedProfileDef", "AREA", None,
                                                curve), axes((0, 0, 0)), up, 0.2 * u)))

    # faceted solids: brep, polygons, triangles; and extrusions that lean
    def mesh(vertices, faces, brep=False):
        return call("geometry.add_mesh_representation", f, context=b.body, vertices=[vertices],
                    faces=[faces], force_faceted_brep=brep)

    def extruded(outline, w):
        """Mesh of an outline in the xz plane, w deep."""
        n = len(outline)
        v = [(x, y, z) for y in (0.0, w) for x, z in outline]
        sides = [[(i + 1) % n, i, i + n, (i + 1) % n + n] for i in range(n)]
        return v, [list(range(n)), list(range(2 * n - 1, n - 1, -1)), *sides]
    steps = [(0.0, 0.0)]
    for i in range(15):  # 15 risers of 0.2 m, a sloped underside
        steps += [(0.28 * i, 0.2 * (i + 1)), (0.28 * (i + 1), 0.2 * (i + 1))]
    steps += [(4.2, 2.7), (0.35, 0.0)]
    b.place(b.entity("IfcStair", "Stair"), 0, matrix(5, 5, 0),
            mesh(*extruded(steps, 1.2), brep=True))
    pent = [(0, 0), (4, 0), (4, 2), (2, 3.2), (0, 2)]
    b.place(b.entity("IfcWall", "Brep gable"), 0, matrix(0, 16, 0), mesh(*extruded(pent, 0.3), True))
    v, faces = extruded(pent, 0.3)
    b.place(b.entity("IfcWall", "Polygon gable"), 0, matrix(6, 16, 0), mesh(v, faces))
    triangles = f.create_entity("IfcTriangulatedFaceSet", f.create_entity(
        "IfcCartesianPointList3D", tuple(tuple(float(c) * u for c in p) for p in v)),
        CoordIndex=tuple((q[0] + 1, q[i] + 1, q[i + 1] + 1)
                         for q in faces for i in range(1, len(q) - 1)))
    b.place(b.entity("IfcWall", "Triangle gable"), 0, matrix(12, 16, 0),
            body(triangles, "Tessellation"))
    cone = [(0.4 * math.cos(math.tau * i / 24), 0.4 * math.sin(math.tau * i / 24), 0.0)
            for i in range(24)]
    cone += [(x / 2, y / 2, 3.0) for x, y, _ in cone]
    b.place(b.entity("IfcColumn", "Cone"), 0, matrix(18, 16, 0), mesh(cone, [
        list(range(23, -1, -1)), list(range(24, 48)),
        *([i, (i + 1) % 24, (i + 1) % 24 + 24, i + 24] for i in range(24))]))
    b.place(b.entity("IfcSlab", "Pitched roof"), 1, matrix(0, 0, 6), call(
        "geometry.add_slab_representation", f, context=b.body, depth=0.25,
        x_angle=math.radians(30), polyline=[(0, 0), (10, 0), (10, 5), (0, 5), (0, 0)]))
    lean = np.array([[1, 0, 0, 20], [0, 0.8, 0.6, 16], [0, -0.6, 0.8, 0], [0, 0, 0, 1.0]])
    b.place(b.entity("IfcColumn", "Raking"), 0, lean, call(
        "geometry.add_profile_representation", f, context=b.body, profile=rect, depth=4.0))
    f.write(str(path))
    return f


def run(*args):
    r = subprocess.run([BIMOWL, *args], capture_output=True, text=True)
    return r.stdout, r.returncode


def volumes(f, cls):
    """Volume (m3) of every element of a class, net of openings, by GlobalId."""
    settings = ifcopenshell.geom.settings()
    out = {}
    for e in f.by_type(cls):
        shape = ifcopenshell.geom.create_shape(settings, e)
        out[e.GlobalId] = ifcopenshell.util.shape.get_volume(shape.geometry)
    return out


def check(path, f):
    text, code = run("import", str(path), "--stats")
    print(text.replace(str(path), path.name).rstrip())
    if code:
        return 1
    bad = 0
    shown = json.loads(run("show", str(path), "*", "--json")[0])["elements"]
    read = {}
    for e in shown:
        read[e["block"].split()[1]] = e
    warned = {m[2]: int(m[1]) for m in re.finditer(r"W0601 (\d+) (IFC\w+)", text)}
    for kind, cls in {**KINDS, **OTHERS}.items():
        there = {e.GlobalId for e in f.by_type(cls)}
        lost = there - read.keys()
        if len(lost) != warned.get(cls.upper(), 0):
            bad += 1
            print(f"error {kind}: {len(lost)} not read, {warned.get(cls.upper(), 0)} reported")
        if kind == "stair":  # no volume in its quantities: the total of the import summary
            m = re.search(r"^  stair +\d+ +([\d.]+) m3", text, re.M)
            ours, v = float(m[1]) if m else 0.0, sum(volumes(f, cls).values())
            if abs(ours - v) > max(LIMIT * v, 0.0005):
                bad += 1
                print(f"error stairs: volume {ours} m3, kernel {v:.3f} m3")
        worst, n = 0.0, 0
        for guid, v in (volumes(f, cls) if kind in KINDS else {}).items():
            if guid not in read:
                continue
            m = re.search(r"volume ([\d.,]+) m3", read[guid]["quantities"])
            ours = float(m[1].replace(",", ""))
            # quantities are printed to 0.001 m3
            diff = max(abs(ours - v) - 0.0005, 0.0) / v
            worst, n = max(worst, diff), n + 1
            if diff > LIMIT:
                bad += 1
                print(f"error {read[guid]['id']}: volume {ours} m3, kernel {v:.3f} m3")
        note = f", {n} volumes within {worst * 100:.2f} % of the kernel" if n else ""
        print(f"  {kind:<8} read {len(there) - len(lost)} of {len(there)}{note}")
    return bad


def main():
    keep = sys.argv[2] if sys.argv[1:2] == ["--keep"] else None
    bad = 0
    with tempfile.TemporaryDirectory() as tmp:
        out = pathlib.Path(keep or tmp)
        out.mkdir(parents=True, exist_ok=True)
        for name, prefix in (("foreign-m", None), ("foreign-mm", "MILLI")):
            path = out / f"{name}.ifc"
            bad += check(path, write(path, prefix))
    print(f"foreign: {'ok' if not bad else str(bad) + ' errors'}")
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
