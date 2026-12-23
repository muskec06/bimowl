# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
# A level from above. Runs after render.py in the same script: the model is loaded, its materials are
# made, and there were no frames to render. The job is written by crates/bimowl-render/src/plan.rs.
import bmesh  # noqa: E402

plan = job["plan"]
CUT, FLOOR = plan["cut"], plan["floor"]
EXPOSURE = 0.1


def cut():
    """Everything above the height of the plan goes; furniture stays whole, and a ramp as its lines
    on the plan do."""
    sill = matt((0.78, 0.77, 0.75))
    for thing in [o for o in bpy.data.objects if o.type == "MESH"]:
        kind = thing.name.split("/")[1:2]
        if kind == ["door"]:
            # an open door is drawn on the sheet
            bpy.data.objects.remove(thing)
            continue
        if kind in (["piece"], ["ramp"]):
            continue
        if kind == ["wall"]:
            # below the cut one sees a wall in its windows only: a sill
            thing.data.materials.clear()
            thing.data.materials.append(sill)
        shape = bmesh.new()
        shape.from_mesh(thing.data)
        shape.transform(thing.matrix_world)
        bmesh.ops.remove_doubles(shape, verts=shape.verts, dist=1e-5)
        everything = shape.verts[:] + shape.edges[:] + shape.faces[:]
        done = bmesh.ops.bisect_plane(
            shape, geom=everything, plane_co=(0, 0, CUT), plane_no=(0, 0, 1), clear_outer=True
        )
        if kind != ["wall"] and kind != ["column"]:
            edges = [e for e in done["geom_cut"] if isinstance(e, bmesh.types.BMEdge)]
            bmesh.ops.triangle_fill(shape, use_beauty=True, edges=edges)
        mesh = thing.data.copy()
        shape.to_mesh(mesh)
        shape.free()
        thing.data = mesh
        thing.parent = None
        thing.matrix_world = Matrix.Identity(4)


def flat(rings, height, material):
    """A face with holes, seen from above."""
    curve = bpy.data.curves.new("flat", "CURVE")
    curve.dimensions, curve.fill_mode = "2D", "BOTH"
    for ring in rings:
        line = curve.splines.new("POLY")
        line.points.add(len(ring) - 1)
        for point, (x, y) in zip(line.points, ring):
            point.co = (x, y, 0, 1)
        line.use_cyclic_u = True
    curve.materials.append(material)
    put = bpy.data.objects.new("flat", curve)
    put.location.z = height
    scene.collection.objects.link(put)
    return put


def glow(colour):
    """A colour that no light changes."""
    material = bpy.data.materials.new("glow")
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    nodes.clear()
    out, light = nodes.new("ShaderNodeOutputMaterial"), nodes.new("ShaderNodeEmission")
    # as bright as the exposure of the picture makes white again
    light.inputs["Strength"].default_value = 2.0**-EXPOSURE
    light.inputs["Color"].default_value = (*colour, 1)
    links.new(light.outputs[0], out.inputs["Surface"])
    return material


def matt(colour):
    material = bpy.data.materials.new("floor")
    material.use_nodes = True
    shader = principled(material)
    shader.inputs["Base Color"].default_value = (*colour, 1)
    shader.inputs["Roughness"].default_value = 0.9
    return material


def lay():
    """The floors of the plan, in their colour or material, and the tops of what is cut."""
    known = {}
    packs = {look["name"]: look for look in job["patterns"]}
    for floor in plan["floors"]:
        key = (floor["stuff"], tuple(floor["colour"]))
        if key not in known:
            known[key] = matt(floor["colour"])
            if floor["stuff"] in packs:
                surface(known[key], packs[floor["stuff"]])
        flat([floor["ring"], *floor["holes"]], FLOOR + floor["above"], known[key])
    tops = {c: glow(c) for c in sorted({tuple(top["colour"]) for top in plan["tops"]})}
    for top in plan["tops"]:
        # over a ramp or a cupboard too; there is no perspective, so the height does not show
        put = flat([top["ring"]], CUT + 20.0, tops[tuple(top["colour"])])
        for ray in ("diffuse", "glossy", "transmission", "volume_scatter", "shadow"):
            setattr(put, f"visible_{ray}", False)


def seen():
    """The level in soft daylight from the upper left, as shadows fall on the drawn plan."""
    x0, y0, x1, y1 = plan["corners"]
    eye = camera.data
    eye.type, eye.ortho_scale = "ORTHO", x1 - x0
    eye.clip_start, eye.clip_end = 0.01, 200.0
    camera.location = ((x0 + x1) / 2, (y0 + y1) / 2, CUT + 50.0)
    links.remove(background.inputs[0].links[0])
    background.inputs[0].default_value = (1.0, 0.985, 0.96, 1)
    background.inputs[1].default_value = 0.62
    sun.hide_render = False
    lamp.energy, lamp.angle, lamp.color = 1.5, 0.14, (1.0, 0.97, 0.92)
    sun.rotation_quaternion = Vector((-0.38, 0.5, 1.0)).to_track_quat("Z", "Y")
    view.view_transform, view.look = "Standard", "None"
    view.use_white_balance = False
    view.exposure = EXPOSURE
    _, _, width, height = plan["place"]
    sharp = plan["sharp"]
    render.resolution_x, render.resolution_y = int(width * sharp), int(height * sharp)
    # open to the sky and all of it matt: half the rays of a room are enough
    cycles.samples, cycles.adaptive_threshold = job["samples"] // 2, 2 * job["noise"]
    render.film_transparent = True
    render.image_settings.color_mode = "RGBA"
    render.filepath = plan["out"]
    bpy.ops.render.render(write_still=True)


def pixels(name):
    image = bpy.data.images.load(name)
    image.colorspace_settings.name = "Non-Color"
    image.alpha_mode = "CHANNEL_PACKED"
    values = numpy.empty(len(image.pixels), dtype=numpy.float32)
    image.pixels.foreach_get(values)
    return values.reshape(image.size[1], image.size[0], 4)


def pairs(points):
    return [(points[i], points[(i + 1) % len(points)]) for i in range(len(points))]


def size(points):
    """Twice the area of a ring; the sign is the way it goes round."""
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in pairs(points))


def paint(base, rings, colour, cover=1.0):
    """Fills rings, in pixels with y down. A place is inside when the rings go round it, however
    often: strokes of a letter overlap in the font, and holes go round the other way."""
    edges = [(a, b) for r in rings for a, b in pairs(r) if a[1] != b[1]]
    if not edges:
        return
    rows, columns = base.shape[:2]
    top = max(math.floor(min(min(a[1], b[1]) for a, b in edges)), 0)
    low = min(math.ceil(max(max(a[1], b[1]) for a, b in edges)), rows)
    fine = 5
    for row in range(top, low):
        line = numpy.zeros(columns + 1, dtype=numpy.float32)
        for k in range(fine):
            y = row + (k + 0.5) / fine
            hits = []
            for (ax, ay), (bx, by) in edges:
                if (ay <= y) != (by <= y):
                    hits.append((ax + (y - ay) * (bx - ax) / (by - ay), 1 if by > ay else -1))
            hits.sort()
            turns = 0
            for i, (x, way) in enumerate(hits):
                if turns == 0:
                    start = x
                turns += way
                if turns == 0:
                    x0, x1 = max(start, 0.0), min(x, columns)
                    if x1 <= x0:
                        continue
                    i0, i1 = int(x0), int(x1)
                    if i0 == i1:
                        line[i0] += x1 - x0
                    else:
                        line[i0] += i0 + 1 - x0
                        line[i0 + 1 : i1] += 1.0
                        line[i1] += x1 - i1
        part = numpy.minimum(line[:columns, None] / fine, 1.0) * cover
        base[row, :, :3] = colour * part + base[row, :, :3] * (1 - part)


def stroke(points, width, closed):
    """A line as one box for each of its parts, all going round the same way."""
    out = []
    for (ax, ay), (bx, by) in pairs(points) if closed else zip(points, points[1:]):
        length = math.hypot(bx - ax, by - ay)
        if length < 1e-9:
            continue
        # a little longer, so that corners are closed
        ux, uy = (bx - ax) / length * width / 2, (by - ay) / length * width / 2
        ax, ay, bx, by = ax - ux * 0.5, ay - uy * 0.5, bx + ux * 0.5, by + uy * 0.5
        box = [(ax - uy, ay + ux), (bx - uy, by + ux), (bx + uy, by - ux), (ax + uy, ay - ux)]
        out.append(box if size(box) > 0 else box[::-1])
    return out


def bend(a, b):
    """Points of a curve between two of its knots, without the last."""
    p = [a.co, a.handle_right, b.handle_left, b.co]
    for i in range(6):
        t = i / 6
        k = ((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t**3)
        yield tuple(sum(c * q[axis] for c, q in zip(k, p)) for axis in (0, 1))


def letters(mark, font):
    """The outlines of a text in mm of paper."""
    text = bpy.data.curves.new("text", "FONT")
    text.body, text.size = mark["text"], 1.0
    if font:
        text.font = font
    text.align_x = {0: "LEFT", 1: "RIGHT"}.get(mark["side"], "CENTER")
    put = bpy.data.objects.new("text", text)
    scene.collection.objects.link(put)
    bpy.context.view_layer.update()
    lines = put.to_curve(bpy.context.evaluated_depsgraph_get()).splines
    height, (x, y) = mark["height"], mark["at"]
    turn = math.radians(mark["turn"])
    cos, sin = math.cos(turn), math.sin(turn)
    rings = []
    for line in lines:
        # capitals of Inter are 0.727 of its size high: their middle is the middle of the text
        ring = [
            (u * height, (0.364 - v) * height)
            for a, b in pairs(line.bezier_points)
            for u, v in bend(a, b)
        ]
        rings.append([(x + u * cos - v * sin, y + u * sin + v * cos) for u, v in ring])
    put.to_curve_clear()
    bpy.data.objects.remove(put)
    if rings and size(max(rings, key=lambda r: abs(size(r)))) < 0:
        rings = [r[::-1] for r in rings]
    if mark["bold"]:
        # the one weight of the font, drawn a little fatter
        rings += [box for r in rings for box in stroke(r, 0.05 * height, True)]
    return rings


def sheet():
    """Picture and marks on the paper."""

    def screen(colour):
        curve = [12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055 for v in colour]
        return numpy.array(curve, dtype=numpy.float32)

    sharp = plan["sharp"]
    width, height = (v * sharp for v in plan["size"])
    base = numpy.ones((height, width, 4), dtype=numpy.float32)
    base[..., :3] = screen(plan["paper"])
    x, y, w, h = (int(v) * sharp for v in plan["place"])
    high = pixels(plan["out"])[::-1]
    low = base[y : y + h, x : x + w]
    low[..., :3] = high[..., :3] * high[..., 3:4] + low[..., :3] * (1 - high[..., 3:4])
    name = os.path.join(bpy.utils.system_resource("DATAFILES", path="fonts"), "Inter.woff2")
    font = bpy.data.fonts.load(name) if os.path.exists(name) else None

    def put(rings, colour, cover=1.0):
        paint(base, [[(x * sharp, y * sharp) for x, y in r] for r in rings], screen(colour), cover)

    for mark in plan["marks"]:
        if "area" in mark:
            put([mark["area"]], mark["colour"], mark["cover"])
            if mark["edge"]:
                put(stroke(mark["area"], mark["edge"]["width"], True), mark["edge"]["colour"])
        elif "line" in mark:
            put(stroke(mark["line"], mark["width"], False), mark["colour"])
        else:
            put(letters(mark, font), mark["colour"])
    image = bpy.data.images.new("sheet", width, height, alpha=False)
    image.colorspace_settings.name = "Non-Color"
    image.pixels.foreach_set(base[::-1].ravel())
    image.file_format, image.filepath_raw = "PNG", plan["sheet"]
    image.save()


if not plan["again"]:
    cut()
    lay()
    seen()
    if "things" in job:
        things(job["things"])
if plan["sheet"]:
    sheet()
