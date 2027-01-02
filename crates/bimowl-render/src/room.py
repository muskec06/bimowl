# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Rooms in a picture: full cushions, cloth in folds, leaves, boards and joints, and small things
people leave about. The model knows a sofa as five blocks; what is added here is only in the
picture, as the lamps are. Runs before render.py in the same script and only defines functions."""
import math

import bpy
from mathutils import Matrix, Vector


bulbs = []


def chance(*what):
    """From 0 to 1, looks like chance and is not."""
    x = math.sin(sum(v * k for v, k in zip(what, (12.9898, 78.233, 37.719, 4.581)))) * 43758.5453
    return x - math.floor(x)


def linear(c):
    """The light behind a colour value of a screen."""
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def stuff(name, colour=None, rough=0.9, metal=0.0):
    """The material of that name, or the one the style has for it; made if the model has none."""
    worn = ((job["room"] or {}).get("wear") or {}).get(name)
    if worn:
        name, red, green, blue, rough, metal = worn
        colour = [linear(c) for c in (red, green, blue)]
    material = bpy.data.materials.get(name)
    if material is None:
        material = bpy.data.materials.new(name)
        material.use_nodes = True
        shader = next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        shader.inputs["Base Color"].default_value = (*(colour or (0.5, 0.5, 0.5)), 1.0)
        shader.inputs["Roughness"].default_value = rough
        shader.inputs["Metallic"].default_value = metal
    return material


def body(put, points, faces, material, smooth=True):
    """A mesh in the place `put`."""
    mesh = bpy.data.meshes.new("dress")
    mesh.from_pydata([put @ Vector(p) for p in points], [], faces)
    mesh.materials.append(material)
    mesh.polygons.foreach_set("use_smooth", [smooth] * len(mesh.polygons))
    made = bpy.data.objects.new("dress", mesh)
    bpy.context.scene.collection.objects.link(made)
    return made


def soft(put, x, y, z, material, radius=0.05, puff=0.01, top=None, seed=0.0, steps=14):
    """A block of upholstery: round edges, a little full in the middle, a little uneven."""
    half = [(b - a) / 2 for a, b in (x, y, z)]
    middle = [(b + a) / 2 for a, b in (x, y, z)]
    radius = min(radius, *(0.48 * h * 2 for h in half))
    # more lines near the edges, where it is round
    line = [math.sin((i / steps - 0.5) * math.pi) for i in range(steps + 1)]
    number, points, faces = {}, [], []

    def at(key):
        if key not in number:
            p = [line[k] * h for k, h in zip(key, half)]
            core = [max(min(v, h - radius), radius - h) for v, h in zip(p, half)]
            out = Vector([a - b for a, b in zip(p, core)])
            out.normalize()
            q = [c + o * radius for c, o in zip(core, out)]
            u = [line[k] for k in key]
            for i in range(3):
                j, k = (i + 1) % 3, (i + 2) % 3
                much = top if i == 2 and u[2] > 0 and top is not None else puff
                q[i] += much * u[i] ** 3 * (1 - u[j] ** 2) * (1 - u[k] ** 2)
            wave = math.sin(9 * q[0] + 5 * seed) * math.sin(8 * q[1] + 3 * seed + 1) * math.sin(7 * q[2] + seed)
            q = [v + 0.006 * wave * o for v, o in zip(q, out)]
            number[key] = len(points)
            points.append([a + b for a, b in zip(q, middle)])
        return number[key]

    for i in range(3):
        for side in (0, steps):
            for a in range(steps):
                for b in range(steps):
                    ring = []
                    for da, db in ((0, 0), (1, 0), (1, 1), (0, 1)):
                        key = [0, 0, 0]
                        key[i], key[(i + 1) % 3], key[(i + 2) % 3] = side, a + da, b + db
                        ring.append(at(tuple(key)))
                    faces.append(ring if side else ring[::-1])
    return body(put, points, faces, material)


def pillow(put, size, thick, material, seed):
    """A loose cushion: two sheets sewn at the edge, drawn in between the corners."""
    n, points, faces = 20, [], []
    line = [math.sin((i / n - 0.5) * math.pi) for i in range(n + 1)]
    for side in (-1, 1):
        for v in line:
            for u in line:
                full = ((1 - u * u) * (1 - v * v)) ** 0.42
                crease = 0.004 * math.sin(9 * u + seed) * math.sin(7 * v + 2 * seed) * full
                x, z = size / 2 * u * (1 - 0.07 * (1 - v * v)), size / 2 * v * (1 - 0.07 * (1 - u * u))
                points.append((x, side * (thick / 2 * full + crease), z))
    for k in (0, 1):
        for j in range(n):
            for i in range(n):
                a = k * (n + 1) ** 2 + j * (n + 1) + i
                ring = (a, a + 1, a + n + 2, a + n + 1)
                faces.append(ring if k else ring[::-1])
    return body(put, points, faces, material)


def turned(put, profile, material, steps=48):
    """What a lathe makes of a line of (radius, height)."""
    points = [
        (r * math.cos(math.tau * i / steps), r * math.sin(math.tau * i / steps), z)
        for r, z in profile
        for i in range(steps)
    ]
    faces = [
        (j * steps + i, j * steps + (i + 1) % steps, (j + 1) * steps + (i + 1) % steps, (j + 1) * steps + i)
        for j in range(len(profile) - 1)
        for i in range(steps)
    ]
    return body(put, points, faces, material)


def block(put, x, y, z, material):
    points = [(a, b, c) for c in z for b in y for a in x]
    faces = [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)]
    return body(put, points, faces, material, False)


def place(piece):
    """From the axes of a piece (right, out of the wall, up) to the world."""
    (x, y, z), (fx, fy) = piece["at"], piece["front"]
    turn = Matrix(((fy, fx, 0), (-fx, fy, 0), (0, 0, 1))).to_4x4()
    return Matrix.Translation((x, y, z)) @ turn


def strip(piece, names):
    """Takes the parts of these materials off the plain piece, which may share its mesh."""
    plain = bpy.data.objects.get(piece["name"])
    if plain is None:
        return
    plain.data = plain.data.copy()
    numbers = {i for i, m in enumerate(plain.data.materials) if m and m.name in names}
    import bmesh

    work = bmesh.new()
    work.from_mesh(plain.data)
    gone = [f for f in work.faces if f.material_index in numbers]
    bmesh.ops.delete(work, geom=gone, context="FACES")
    work.to_mesh(plain.data)
    work.free()


def cloth(material):
    """Threads, and the soft light at the edge that fibres give."""
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = next((n for n in nodes if n.type == "BSDF_PRINCIPLED"), None)
    if shader is None or nodes.get("threads"):
        return
    threads, spots, bump = (nodes.new(f"ShaderNode{k}") for k in ("TexNoise", "TexNoise", "Bump"))
    where, tone, mix = (nodes.new(f"ShaderNode{k}") for k in ("NewGeometry", "MapRange", "VectorMath"))
    threads.name = "threads"
    threads.inputs["Scale"].default_value = 260.0
    spots.inputs["Scale"].default_value = 90.0
    for noise in (threads, spots):
        links.new(where.outputs["Position"], noise.inputs["Vector"])
    bump.inputs["Strength"].default_value = 0.6
    bump.inputs["Distance"].default_value = 0.004
    links.new(threads.outputs["Fac"], bump.inputs["Height"])
    links.new(bump.outputs["Normal"], shader.inputs["Normal"])
    # yarn is not dyed evenly
    tone.inputs["From Min"].default_value, tone.inputs["From Max"].default_value = 0.3, 0.7
    tone.inputs["To Min"].default_value, tone.inputs["To Max"].default_value = 0.88, 1.08
    links.new(spots.outputs["Fac"], tone.inputs["Value"])
    mix.operation = "SCALE"
    slot = shader.inputs["Base Color"]
    if slot.is_linked:
        links.new(slot.links[0].from_socket, mix.inputs[0])
    else:
        mix.inputs[0].default_value = slot.default_value[:3]
    links.new(tone.outputs["Result"], mix.inputs["Scale"])
    links.new(mix.outputs[0], slot)
    shader.inputs["Sheen Weight"].default_value = 0.25


def laid(material, size, gap, shade, stagger, relief):
    """Boards or tiles: `size` in metres, each a little lighter or darker, with a joint between."""
    material = material.copy()
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    where, bricks = nodes.new("ShaderNodeNewGeometry"), nodes.new("ShaderNodeTexBrick")
    # walls are laid in the direction they run
    flat, split, along = (nodes.new(f"ShaderNode{k}") for k in ("CombineXYZ", "SeparateXYZ", "Math"))
    face, pick = nodes.new("ShaderNodeSeparateXYZ"), nodes.new("ShaderNodeMix")
    links.new(where.outputs["Position"], split.inputs[0])
    links.new(where.outputs["Normal"], face.inputs[0])
    level = nodes.new("ShaderNodeMath")
    level.operation = "ABSOLUTE"
    links.new(face.outputs[2], level.inputs[0])
    along.operation = "ADD"
    links.new(split.outputs[0], along.inputs[0])
    links.new(split.outputs[1], along.inputs[1])
    pick.data_type = "VECTOR"
    upright = nodes.new("ShaderNodeCombineXYZ")
    links.new(along.outputs[0], upright.inputs[0])
    links.new(split.outputs[2], upright.inputs[1])
    links.new(split.outputs[0], flat.inputs[0])
    links.new(split.outputs[1], flat.inputs[1])
    ends = [s for s in pick.inputs if s.type == "VECTOR" and s.enabled]
    links.new(level.outputs[0], pick.inputs[0])
    links.new(upright.outputs[0], ends[0])
    links.new(flat.outputs[0], ends[1])
    links.new(next(s for s in pick.outputs if s.type == "VECTOR" and s.enabled), bricks.inputs["Vector"])
    bricks.offset, bricks.offset_frequency = stagger, 2
    bricks.inputs["Scale"].default_value = 1.0
    bricks.inputs["Brick Width"].default_value, bricks.inputs["Row Height"].default_value = size
    bricks.inputs["Mortar Size"].default_value = gap
    bricks.inputs["Mortar Smooth"].default_value = 0.1
    for name, value in (("Color1", 1.0 - shade), ("Color2", 1.0 + shade), ("Mortar", 0.35 if stagger else 0.62)):
        bricks.inputs[name].default_value = (value, value, value, 1.0)
    slot, mix = shader.inputs["Base Color"], nodes.new("ShaderNodeVectorMath")
    mix.operation = "MULTIPLY"
    if slot.is_linked:
        links.new(slot.links[0].from_socket, mix.inputs[0])
    else:
        mix.inputs[0].default_value = slot.default_value[:3]
    links.new(bricks.outputs["Color"], mix.inputs[1])
    links.new(mix.outputs[0], slot)
    bump = nodes.new("ShaderNodeBump")
    bump.invert = True
    bump.inputs["Distance"].default_value = relief
    links.new(bricks.outputs["Fac"], bump.inputs["Height"])
    slot = shader.inputs["Normal"]
    if slot.is_linked:
        links.new(slot.links[0].from_socket, bump.inputs["Normal"])
    links.new(bump.outputs["Normal"], slot)
    return material


def lay(boards, tiles):
    """Boards and tiles where rooms wear them; the same wood on a door stays whole."""
    made = {}
    for thing in bpy.data.objects:
        if thing.type != "MESH" or "/space/" not in thing.name:
            continue
        for slot in thing.material_slots:
            name = slot.material.name if slot.material else ""
            if name in boards:
                how = ((1.9, 0.16), 0.0015, 0.13, 0.37, 0.001)
            elif name in tiles:
                how = ((0.6, 0.6), 0.003, 0.02, 0.0, 0.002)
            else:
                continue
            if name not in made:
                made[name] = laid(slot.material, *how)
            slot.link = "OBJECT"
            slot.material = made[name]


def leaf(put, way, lean, length, wide, stem, material):
    """A leaf on its stem, bowed down by its own weight and folded along the middle."""
    n, points, faces = 12, [], []
    c, s = math.cos(way), math.sin(way)
    out, up, tilt = 0.0, 0.0, lean
    step = (length + stem) / n
    for i in range(n + 1):
        far = i * step
        t = max(0.0, (far - stem) / length)
        half = max(0.004, wide * math.sin(math.pi * min(t, 0.985) ** 0.8) ** 0.8) if t > 0 else 0.004
        for side in (-1, 0, 1):
            rise = 0.28 * half * abs(side)
            points.append((c * out - s * side * half, s * out + c * side * half, up + rise))
        out, up = out + step * math.sin(tilt), up + step * math.cos(tilt)
        tilt += (0.05 + 0.10 * t) * (0.6 + lean)
    for i in range(n):
        for k in (0, 1):
            a = 3 * i + k
            faces.append((a, a + 1, a + 4, a + 3))
    return body(put, points, faces, material)


def leaves(put, height, reach, count, material, seed):
    for i in range(count):
        k = (i + 0.5) / count
        size = height * (0.95 - 0.45 * k) * (0.9 + 0.2 * chance(i, seed))
        length = size * 0.5
        lean = 0.08 + 0.55 * k
        way = 2.39996 * i + seed
        wide = min(0.12, length * 0.24)
        spot = put @ Matrix.Translation((0.03 * math.cos(way), 0.03 * math.sin(way), 0.0))
        leaf(spot, way, lean * min(1.0, reach / 0.25), length, wide, size - length, material)


def curtain(put, x, y, z, material, seed):
    """Folds pinned evenly at the rail and looser towards the floor."""
    wide, rows = x[1] - x[0], 14
    n = max(24, int(wide / 0.006))
    middle, deep = (y[0] + y[1]) / 2, (y[1] - y[0]) / 2
    points, faces = [], []
    for j in range(rows + 1):
        t = j / rows
        flare = 1.0 + 0.10 * (1 - t) ** 2
        for i in range(n + 1):
            u = i / n - 0.5
            at = u * wide
            turn = math.tau * at / 0.085
            turn += (1 - t) * (1.1 * math.sin(7 * at + seed) + 0.6 * math.sin(17 * at + 2 * seed))
            size = deep * (0.42 + 0.40 * (1 - t)) * (0.8 + 0.35 * math.sin(11 * at + 3 * seed))
            points.append((
                (x[0] + x[1]) / 2 + at * flare,
                middle + size * math.sin(turn),
                z[0] + (z[1] - z[0]) * t,
            ))
    for j in range(rows):
        for i in range(n):
            a = j * (n + 1) + i
            faces.append((a, a + 1, a + n + 2, a + n + 1))
    body(put, points, faces, material)


def books(put, x, z, deep, tall, seed):
    """Books on a board from `x[0]` to `x[1]`, some of them lying."""
    covers = [(0.62, 0.58, 0.50), (0.20, 0.24, 0.27), (0.42, 0.17, 0.09), (0.75, 0.72, 0.66), (0.17, 0.22, 0.16)]
    at, i = x[0], 0
    while at < x[1] - 0.05:
        i += 1
        thick = 0.018 + 0.026 * chance(i, seed, 1)
        high = min(tall - 0.02, 0.20 + 0.09 * chance(i, seed, 2))
        which = int(5 * chance(i, seed, 3))
        block(put, (at, at + thick), (0.03, min(deep - 0.02, 0.17 + 0.05 * chance(i, seed, 4))), (z, z + high),
              stuff(f"cover {which}", covers[which], 0.6))
        at += thick + 0.001


def lying(put, z, size, turn, material):
    """A closed book on a table: cover and pages."""
    spot = put @ Matrix.Translation((0, 0, z)) @ Matrix.Rotation(turn, 4, "Z")
    (w, d), h = size, 0.028
    for low, high in ((0, 0.003), (h - 0.003, h)):
        block(spot, (-w / 2, w / 2), (-d / 2, d / 2), (low, high), material)
    block(spot, (-w / 2, w / 2 - 0.006), (-d / 2 + 0.005, d / 2 - 0.005), (0.003, h - 0.003),
          stuff("pages", (0.80, 0.76, 0.67)))
    return z + h


def throw(put, half, y, z, low, material):
    """A blanket over the foot of a bed, hanging down on both sides."""
    across, rows, points, faces = 60, 14, [], []
    reach = half + 0.035 + (z - low)
    for j in range(rows + 1):
        for i in range(across + 1):
            s = -reach + 2 * reach * i / across
            v = j / rows
            over = max(0.0, abs(s) - half)
            fold = 0.012 * math.sin(23 * v + 2.0 * math.sin(3 * s)) * min(1.0, 0.25 + over * 5)
            side = math.copysign(half + 0.03 + fold, s) if over else s
            down = max(0.0, over - 0.03)
            # round over the edge
            bend = 0.02 * (1 - min(1.0, max(0.0, abs(s) - half + 0.06) / 0.09))
            points.append((side, y[0] + (y[1] - y[0]) * v + 0.02 * math.sin(3 * s), z + bend - down + 0.3 * abs(fold)))
    for j in range(rows):
        for i in range(across):
            a = j * (across + 1) + i
            faces.append((a, a + 1, a + across + 2, a + across + 1))
    made = body(put, points, faces, material)
    thick = made.modifiers.new("thick", "SOLIDIFY")
    thick.thickness = 0.012
    smooth = made.modifiers.new("smooth", "SUBSURF")
    smooth.levels = smooth.render_levels = 1


def vase(put, z, high, material):
    line = [(0.0, 0.0), (0.45, 0.0), (0.72, 0.15), (0.80, 0.38), (0.62, 0.68), (0.34, 0.86), (0.36, 1.0), (0.30, 0.99), (0.26, 0.86)]
    turned(put @ Matrix.Translation((0, 0, z)), [(r * high * 0.42, h * high) for r, h in line], material)


def wall_behind(put, x, z, deep):
    """Whether a wall is behind a piece there, not a window or a door."""
    scene = bpy.context.scene
    graph = bpy.context.evaluated_depsgraph_get()
    start = put @ Vector((x, deep + 0.05, z))
    back = put.to_3x3() @ Vector((0, -1, 0))
    hit, at, _, _, thing, _ = scene.ray_cast(graph, start, back)
    return hit and (at - start).length < deep + 0.12 and "/window/" not in thing.name and "/door/" not in thing.name


def on_table(put, w, d, h, clay):
    """Books and a vase on a low table, a bowl on a high one."""
    if h < 0.6:
        spot = put @ Matrix.Translation((0.12 * w, d * 0.42, 0))
        z = lying(spot, h, (0.30, 0.23), 0.35, stuff("cover 2", (0.42, 0.17, 0.09), 0.6))
        lying(spot, z, (0.25, 0.19), 0.12, stuff("cover 3", (0.75, 0.72, 0.66), 0.6))
        vase(put @ Matrix.Translation((-0.2 * w, d * 0.6, 0)), h, 0.22, clay())
        return
    spot = put @ Matrix.Translation((0.0, d / 2, h))
    line = [(0, 0.01), (0.5, 0.0), (0.55, 0.02), (1.0, 0.36), (0.96, 0.36), (0.5, 0.06), (0, 0.05)]
    turned(spot, [(a * 0.16, b * 0.16) for a, b in line], clay())


def dress(piece, bare):
    """The better look of one piece; `bare` leaves out what the model does not say."""
    put, shape, blocks = place(piece), piece["shape"], piece["blocks"]
    (w, d, h), seed = piece["size"], 10 * chance(*piece["at"][:2])
    half = w / 2
    clay = lambda: stuff("clay", (0.41, 0.12, 0.055))
    if shape in ("sofa", "corner-sofa", "armchair", "chair", "office-chair", "bed"):
        names = {b[0] for b in blocks if b[0] in piece["soft"]}
        if not names:
            return
        strip(piece, names)
        for i, (name, x0, x1, y0, y1, z0, z1) in enumerate(b for b in blocks if b[0] in names):
            material = bpy.data.materials[name]
            shader = next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
            # leather is smooth
            if shader.inputs["Roughness"].default_value > 0.7:
                cloth(material)
            wide, deep, high = x1 - x0, y1 - y0, z1 - z0
            # a hair apart, so that a seam shows
            x, y, z = (x0 + 0.002, x1 - 0.002), (y0 + 0.002, y1 - 0.002), (z0, z1)
            if min(wide, deep) > 0.35 and 0.09 < high < 0.35 and shape != "chair":
                soft(put, x, y, z, material, 0.045, 0.012, 0.04, seed + i, 18)
            elif min(wide, deep) > 0.35 and high <= 0.09:
                # a cover follows what is under it
                soft(put, x, y, (z0 - 0.02, z1 + 0.01), material, 0.03, 0.01, 0.025, seed + i, 24)
            else:
                soft(put, x, y, z, material, 0.045 if min(wide, deep, high) > 0.1 else 0.018, 0.006, None, seed + i)
        if bare:
            return
        if shape == "sofa" and w > 1.5:
            seat = max((b for b in blocks if b[6] < 0.7 * h and b[3] > 0.05), key=lambda b: b[6])[6]
            back = min(b[4] for b in blocks if b[6] > 0.95 * h)
            inner = half - 0.2
            for x, size, turn, name, colour in (
                (-inner + 0.20, 0.44, 0.22, "cushion", (0.60, 0.54, 0.44)),
                (-inner + 0.54, 0.38, -0.12, "accent", (0.30, 0.10, 0.045)),
                (inner - 0.20, 0.42, -0.25, "cushion", None),
            ):
                spot = put @ Matrix.Translation((x, back + 0.10, seat + 0.02 + size / 2))
                spot = spot @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Rotation(0.28, 4, "X")
                material = stuff(name, colour)
                cloth(material)
                pillow(spot, size, 0.17, material, seed + x)
        if shape == "bed":
            top = max(b[6] for b in blocks if b[3] > 0.5)
            material = stuff("throw", (0.26, 0.13, 0.07))
            cloth(material)
            throw(put, half, (d - 0.75, d - 0.22), top + 0.022, top - 0.24, material)
    elif shape == "rug":
        cloth(bpy.data.materials[blocks[0][0]])
    elif shape == "curtain":
        strip(piece, {blocks[0][0]})
        if blocks[0][0] != "sheer":
            sheer(bpy.data.materials[blocks[0][0]])
        for i, (name, x0, x1, y0, y1, z0, z1) in enumerate(b for b in blocks if b[0] == blocks[0][0]):
            curtain(put, (x0, x1), (0.02, d - 0.01), (z0, z1), bpy.data.materials[name], seed + i)
    elif shape == "plant":
        strip(piece, {b[0] for b in blocks})
        spot = put @ Matrix.Translation((0, d / 2, 0))
        r, pot = min(half, d / 2), min(0.32 * h, 0.42)
        line = [(0, 0), (0.44, 0), (0.62, 0.97), (0.62, 1), (0.57, 1), (0.55, 0.9), (0, 0.9)]
        turned(spot, [(a * r, b * pot) for a, b in line], clay())
        turned(spot, [(0.0, 0.92 * pot), (0.555 * r, 0.915 * pot)], stuff("earth", (0.05, 0.035, 0.025)))
        green = stuff("leaf")
        leaves(spot @ Matrix.Translation((0, 0, 0.9 * pot)), h - 0.9 * pot, r, 22, green, seed)
    elif shape in ("round-table", "floor-lamp", "pendant"):
        # what is round, with more sides than the model has
        names = {b[0] for b in blocks if b[2] - b[1] > 0.7 * w}
        strip(piece, names)
        for name, x0, x1, y0, y1, z0, z1 in (b for b in blocks if b[0] in names):
            r, spot = (x1 - x0) / 2, put @ Matrix.Translation((0, (y0 + y1) / 2, 0))
            material = bpy.data.materials[name]
            if shape == "round-table" or z1 - z0 < 0.05:
                e = min(0.008, (z1 - z0) / 3)
                line = [(0, z0), (r - e, z0), (r, z0 + e), (r, z1 - e), (r - 0.3 * e, z1 - 0.3 * e), (r - e, z1), (0, z1)]
            else:
                line = [(r, z0), (0.86 * r, z1)]
                # the bulb: the cloth glows, and light falls out above and below
                bulbs.append(spot @ Vector((0, 0, (z0 + z1) / 2)))
            turned(spot, line, material, 96)
        if shape == "round-table" and not bare:
            on_table(put, w, d, h, clay)
    elif bare:
        return
    elif shape == "coffee-table" or shape == "table":
        on_table(put, w, d, h, clay)
    elif shape == "lowboard":
        vase(put @ Matrix.Translation((half - 0.25, d / 2, 0)), h, 0.30, stuff("pottery", (0.62, 0.57, 0.49), 0.7))
        lying(put @ Matrix.Translation((half - 0.62, d / 2, 0)), h, (0.28, 0.21), 0.1, stuff("cover 1", (0.20, 0.24, 0.27), 0.6))
    elif shape == "shelf":
        boards = sorted({b[6] for b in blocks if b[2] - b[1] > 0.9 * (w - 0.05) and b[6] - b[5] < 0.05})
        for i, (low, high) in enumerate(zip(boards, boards[1:])):
            a, b = -half + 0.03, half - 0.03
            if i % 2:
                a += (b - a) * 0.35
            else:
                b -= (b - a) * (0.25 + 0.2 * chance(i, seed))
            books(put, (a, b), low, d, high - low - 0.02, seed + i)
    elif shape == "desk":
        black = stuff("screen", (0.012, 0.012, 0.014), 0.25)
        # at a counter one works behind its ledge
        spot = put @ Matrix.Translation((0, d * 0.26, h) if h <= 1.0 else (0, min(d * 0.4, 0.35) + 0.06, 0.74))
        # who sits at a desk looks at its back
        block(spot, (-0.31, 0.31), (0, 0.018), (0.13, 0.49), black)
        block(spot, (-0.03, 0.03), (-0.03, 0.0), (0.0, 0.3), black)
        block(spot, (-0.12, 0.12), (-0.09, 0.09), (0.0, 0.008), black)
        block(spot, (-0.21, 0.21), (0.27, 0.40), (0.0, 0.014), stuff("keys", (0.55, 0.55, 0.55), 0.5))
        lying(spot @ Matrix.Translation((half - 0.28, 0.12, 0)), 0, (0.21, 0.29), -0.1, stuff("cover 4", (0.17, 0.22, 0.16), 0.6))
    elif shape == "basin":
        steel = stuff("tap", (0.6, 0.6, 0.6), 0.2, 1.0)
        block(put, (-0.018, 0.018), (0.05, 0.09), (h, h + 0.17), steel)
        block(put, (-0.016, 0.016), (0.05, 0.20), (h + 0.145, h + 0.17), steel)
        size = min(half, 0.45)
        spots = [(x, z) for x in (-size, 0, size) for z in (h + 0.3, h + 0.7, h + 1.05)]
        if all(wall_behind(put, x, z, d) for x, z in spots):
            low, high = h + 0.28, h + 1.08
            block(put, (-size, size), (0.02, 0.03), (low, high), stuff("mirror", (0.9, 0.9, 0.9), 0.02, 1.0))
            # light all round behind it
            edge = 0.012
            block(put, (-size - edge, size + edge), (0.004, 0.012), (low - edge, high + edge), stuff("glow"))


def portals():
    """Tells Cycles where the light of the sky comes in: less noise for the same time."""
    for thing in [o for o in bpy.data.objects if "/window/" in o.name]:
        corners = [thing.matrix_world @ Vector(c) for c in thing.bound_box]
        low = Vector([min(c[i] for c in corners) for i in range(3)])
        high = Vector([max(c[i] for c in corners) for i in range(3)])
        size, thin = high - low, 0 if high.x - low.x < high.y - low.y else 1
        for way in (-1, 1):
            light = bpy.data.lights.new("portal", "AREA")
            light.shape, light.size, light.size_y = "RECTANGLE", size[1 - thin], size.z
            light.cycles.is_portal = True
            gate = bpy.data.objects.new("portal", light)
            out = Vector((0, 0, 0))
            out[thin] = way
            gate.rotation_mode = "QUATERNION"
            gate.rotation_quaternion = (-out).to_track_quat("Z", "Y")
            gate.location = (low + high) / 2 + out * (size[thin] / 2 + 0.02)
            bpy.context.scene.collection.objects.link(gate)


