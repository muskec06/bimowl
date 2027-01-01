"""What stands around the plot in a picture: blocks with windows, trees, street lamps, blades of
grass, and air that takes the colour of the sky with distance. Where things stand is worked out in
around.rs; the model knows none of them. Only defines functions; render.py calls them."""
import numpy

# things of the picture alone; `things` tells them from elements by this name
AROUND = "around"
airy = []


def earth(x, y):
    """Height of the ground, of one place or of many."""
    if "fall" not in around:
        return around["z"]
    ax, ay, kx, ky, low, high = around["fall"]
    return numpy.clip(around["z"] + kx * (x - ax) + ky * (y - ay), low, high)


def spread_out(name, material, box, over):
    """A flat piece on the ground, so much over it: in parts where a slope begins and ends."""
    x0, y0, x1, y1 = box
    xs, ys = [x0, x1], [y0, y1]
    if "fall" in around:
        ax, ay, kx, ky, low, high = around["fall"]
        for all, at, k in ((xs, ax, kx), (ys, ay, ky)):
            ends = [at + (z - around["z"]) / k for z in (low, high)] if k else []
            all[1:1] = sorted(v for v in ends if all[0] < v < all[1])
    for a, c in zip(xs, xs[1:]):
        for b, d in zip(ys, ys[1:]):
            # a corner on the edge of a slope belongs to both parts
            points = [(x, y, earth(x, y) + over) for x, y in ((a, b), (c, b), (c, d), (a, d))]
            stand(grown(None, name, material, points, [(0, 1, 2, 3)]))


def grown(rng, name, material, points, faces, smooth=False):
    """A mesh from arrays: corners and faces of one size."""
    mesh = bpy.data.meshes.new(name)
    faces = numpy.asarray(faces, dtype=numpy.int32)
    points = numpy.asarray(points, dtype=numpy.float32)
    n, k = faces.shape
    mesh.vertices.add(len(points))
    mesh.vertices.foreach_set("co", points.ravel())
    mesh.loops.add(n * k)
    mesh.loops.foreach_set("vertex_index", faces.ravel())
    mesh.polygons.add(n)
    mesh.polygons.foreach_set("loop_start", numpy.arange(0, n * k, k, dtype=numpy.int32))
    mesh.polygons.foreach_set("use_smooth", numpy.full(n, smooth))
    mesh.update(calc_edges=True)
    mesh.materials.append(material)
    return mesh


def stand(mesh, matrix=None, name=AROUND):
    made = bpy.data.objects.new(name, mesh)
    if matrix is not None:
        made.matrix_world = matrix
    bpy.context.scene.collection.objects.link(made)
    return made


def green(name, colour, spread):
    """Leaves and blades: some light goes through; no two quite alike."""
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Roughness"].default_value = 0.55
    shader.inputs["Specular IOR Level"].default_value = 0.3
    info, tint = nodes.new("ShaderNodeNewGeometry"), nodes.new("ShaderNodeHueSaturation")
    each, add = nodes.new("ShaderNodeObjectInfo"), nodes.new("ShaderNodeMath")
    links.new(info.outputs["Random Per Island"], add.inputs[0])
    links.new(each.outputs["Random"], add.inputs[1])
    for socket, middle, wide in (("Hue", 0.5, 0.012 * spread), ("Value", 1.0, 0.22 * spread)):
        to = nodes.new("ShaderNodeMapRange")
        to.inputs["From Max"].default_value = 2.0
        to.inputs["To Min"].default_value = middle - wide
        to.inputs["To Max"].default_value = middle + wide
        links.new(add.outputs[0], to.inputs["Value"])
        links.new(to.outputs["Result"], tint.inputs[socket])
    tint.inputs["Color"].default_value = (*colour, 1.0)
    links.new(tint.outputs[0], shader.inputs["Base Color"])
    through, mix = nodes.new("ShaderNodeBsdfTranslucent"), nodes.new("ShaderNodeMixShader")
    mix.inputs[0].default_value = 0.35
    links.new(tint.outputs[0], through.inputs["Color"])
    links.new(shader.outputs[0], mix.inputs[1])
    links.new(through.outputs[0], mix.inputs[2])
    links.new(mix.outputs[0], next(n for n in nodes if n.type == "OUTPUT_MATERIAL").inputs["Surface"])
    return material


def tube(points, radii, sides=7):
    """Corners and faces of a limb through some points."""
    corners, faces = [], []
    for k, (p, r) in enumerate(zip(points, radii)):
        ahead = Vector(points[min(k + 1, len(points) - 1)]) - Vector(points[max(k - 1, 0)])
        turn = ahead.to_track_quat("Z", "X").to_matrix()
        for i in range(sides):
            a = 2 * math.pi * i / sides
            corners.append(Vector(p) + turn @ Vector((r * math.cos(a), r * math.sin(a), 0)))
        if k:
            a, b = (k - 1) * sides, k * sides
            faces += [(a + i, a + (i + 1) % sides, b + (i + 1) % sides, b + i) for i in range(sides)]
    return corners, faces


def tree(seed, bark, leaves):
    """A young town tree one metre high: a stem, limbs, and leaves in clouds at their ends."""
    rng = numpy.random.default_rng(seed)
    corners, faces, clouds = [], [], []

    def limb(points, radii):
        at = len(corners)
        c, f = tube(points, radii)
        corners.extend(c)
        faces.extend([tuple(at + i for i in q) for q in f])

    lean = rng.uniform(-0.02, 0.02, 2)
    fork = Vector((lean[0], lean[1], 0.34))
    top = Vector((lean[0] * 2, lean[1] * 2, 0.80))
    limb([Vector((0, 0, -0.01)), fork * 0.5, fork, (fork + top) / 2, top], [0.017, 0.013, 0.011, 0.007, 0.002])
    count = 19
    for i in range(count):
        # round the stem by the golden angle, the lower ones longer
        a, up = 2.39996 * i + rng.uniform(-0.3, 0.3), i / (count - 1)
        start = fork.lerp(top, 0.75 * up)
        out = (0.30 - 0.18 * up ** 1.6) * rng.uniform(0.6, 1.1)
        end = start + Vector((out * math.cos(a), out * math.sin(a), 0.10 + 0.10 * rng.random()))
        limb([start, start.lerp(end, 0.5) + Vector((0, 0, -0.012)), end], [0.006, 0.004, 0.0015])
        clouds.append((end, 0.095 * rng.uniform(0.7, 1.25)))
        clouds.append((start.lerp(end, 0.6) + Vector((0, 0, 0.03)), 0.07))
    clouds.append((top + Vector((0, 0, 0.07)), 0.09))
    wood = grown(rng, "tree", bark, corners, faces, True)

    size = numpy.array([r ** 2 for _, r in clouds])
    which = rng.choice(len(clouds), 14000, p=size / size.sum())
    middle, radius = numpy.array([c for c, _ in clouds])[which], numpy.array([r for _, r in clouds])[which]
    way = rng.normal(size=(len(which), 3))
    way /= numpy.linalg.norm(way, axis=1)[:, None]
    # most leaves are near the light
    at = middle + way * (radius * rng.random(len(which)) ** 0.6 * 1.15)[:, None] * (1.0, 1.0, 0.75)
    face = way + rng.normal(scale=0.7, size=way.shape) + (0, 0, 0.5)
    face /= numpy.linalg.norm(face, axis=1)[:, None]
    side = numpy.cross(face, rng.normal(size=way.shape))
    side /= numpy.linalg.norm(side, axis=1)[:, None]
    long = numpy.cross(face, side)
    s = rng.uniform(0.008, 0.013, len(which))[:, None]
    points = numpy.stack([at - long * s, at + side * s * 0.6 - face * s * 0.2, at + long * s, at - side * s * 0.6 - face * s * 0.2], axis=1)
    crown = grown(rng, "tree", leaves, points.reshape(-1, 3), numpy.arange(4 * len(which)).reshape(-1, 4))
    return wood, crown


def plant(rows, first):
    """Trees at [x, y, z, height], four kinds in turn."""
    if not rows:
        return
    if "kinds" not in kept:
        bark = stuff("bark", (0.09, 0.07, 0.055), 0.95)
        leaves = green("foliage", (0.105, 0.175, 0.038), 1.0)
        kept["kinds"] = [tree(k, bark, leaves) for k in range(4)]
        airy.extend([bark, leaves])
    for i, (x, y, z, height) in enumerate(rows, first):
        size = height * (1.0 + 0.08 * math.sin(2.4 * i))
        put = Matrix.Translation((x, y, z)) @ Matrix.Rotation(2.39996 * i, 4, "Z") @ Matrix.Scale(size, 4)
        for mesh in kept["kinds"][i % 4]:
            stand(mesh, put)


kept = {}


def leafy(rng, at, face, size, material):
    """Leaves at points, about square to a way."""
    face = face + rng.normal(scale=0.6, size=face.shape)
    face /= numpy.linalg.norm(face, axis=1)[:, None]
    side = numpy.cross(face, rng.normal(size=face.shape))
    side /= numpy.linalg.norm(side, axis=1)[:, None]
    long = numpy.cross(face, side)
    s = rng.uniform(0.7 * size, 1.2 * size, len(at))[:, None]
    points = numpy.stack([at - long * s, at + side * s * 0.6, at + long * s, at - side * s * 0.6], axis=1)
    return grown(rng, "leafy", material, points.reshape(-1, 3), numpy.arange(4 * len(at)).reshape(-1, 4))


def clipped(rng, thick, high):
    """A metre of a hedge: leaves on its two sides and its top; its body stands in the model."""
    n = int(4500 * (2 * high + thick))
    which = rng.random(n) * (2 * high + thick)
    along, out = rng.uniform(-0.52, 0.52, n), numpy.abs(rng.normal(0.0, 0.02, n)) + 0.005
    top = which > 2 * high
    way = numpy.where(which < high, 1.0, -1.0)
    y = numpy.where(top, rng.uniform(-0.5, 0.5, n) * thick, way * (thick / 2 + out))
    z = numpy.where(top, high + out, rng.random(n) * high)
    face = numpy.c_[numpy.zeros(n), numpy.where(top, 0.0, way), numpy.where(top, 1.0, 0.3)]
    return [leafy(rng, numpy.c_[along, y, z], face, 0.02, kept["hedge"])]


def clumps(rng, thick, high):
    """A metre of a bed: low round shrubs of unlike size, some in flower."""
    out = []
    for k in range(max(4, int(9 * thick))):
        r = high * rng.uniform(0.38, 0.62)
        middle = numpy.array([rng.uniform(-0.45, 0.45), rng.uniform(-0.5, 0.5) * max(thick - 0.3, 0.05), r * 0.75])
        n = int(2600 * r)
        way = rng.normal(size=(n, 3))
        way /= numpy.linalg.norm(way, axis=1)[:, None]
        way[:, 2] = numpy.abs(way[:, 2]) * 1.1 - 0.35
        at = middle + way * r * rng.uniform(0.55, 1.0, n)[:, None]
        at[:, 2] = numpy.maximum(at[:, 2], 0.03)
        out.append(leafy(rng, at, way, 0.022, kept["shrubs"]))
        if k % 3 == 0:
            top = rng.choice(n, n // 9)
            out.append(leafy(rng, at[top] + way[top] * 0.03, way[top] + (0, 0, 0.6), 0.013, kept["bloom"]))
    return out


def bedded(rows):
    """Hedges and beds by the metre: [x, y, z, long, thick, high, runs east, is a hedge]."""
    if not rows:
        return
    kept["hedge"] = green("hedge leaves", (0.07, 0.125, 0.03), 0.9)
    kept["shrubs"] = green("shrub leaves", (0.12, 0.19, 0.06), 1.4)
    kept["bloom"] = stuff("bloom", (0.45, 0.33, 0.62), 0.7)
    for thing in [o for o in bpy.data.objects if o.name.startswith("site/space/plants.")]:
        if thing.data and thing.data.materials[0].name != "shrubs":
            continue
        bpy.data.objects.remove(thing)
    made = {}
    for i, (x, y, z, long, thick, high, flat, hedge) in enumerate(rows):
        key = (thick, high, hedge, i % 3)
        if key not in made:
            made[key] = (clipped if hedge else clumps)(numpy.random.default_rng(len(made)), thick, high)
        turn = (0.0 if flat else math.pi / 2) + (math.pi if i % 2 else 0.0)
        put = Matrix.Translation((x, y, z)) @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Diagonal((long, 1.0, 1.0, 1.0))
        for mesh in made[key]:
            stand(mesh, put)


def within(x, y, ring):
    """Which points are inside a ring."""
    odd = numpy.zeros(len(x), dtype=bool)
    for (ax, ay), (bx, by) in zip(ring, ring[1:] + ring[:1]):
        if ay != by:
            odd ^= ((ay > y) != (by > y)) & (x < (bx - ax) * (y - ay) / (by - ay) + ax)
    return odd


def mown(lawns, eyes):
    """Tufts of grass round every camera, fewer and larger with distance."""
    rng = numpy.random.default_rng(1)
    blades = green("blades", (0.135, 0.20, 0.05), 0.8)
    tufts = bpy.data.collections.new("tufts")
    for _ in range(6):
        n = 22
        foot = numpy.c_[rng.normal(scale=0.035, size=(n, 2)), numpy.zeros(n)]
        turn, high = rng.uniform(0, 2 * math.pi, n), rng.uniform(0.022, 0.042, n)[:, None]
        out = numpy.c_[numpy.cos(turn), numpy.sin(turn), numpy.zeros(n)]
        side = numpy.c_[-out[:, 1], out[:, 0], out[:, 2]] * 0.0022
        bend = out * rng.uniform(0.1, 0.7, n)[:, None] * high
        up = numpy.array([0, 0, 1.0])
        knee, tip = foot + bend * 0.35 + up * high * 0.6, foot + bend + up * high
        points = numpy.stack([foot - side, foot + side, knee + side * 0.8, knee - side * 0.8, tip + side * 0.15, tip - side * 0.15], axis=1)
        faces = [[6 * k + i for i in q] for k in range(n) for q in ((0, 1, 2, 3), (3, 2, 4, 5))]
        tufts.objects.link(bpy.data.objects.new(AROUND, grown(rng, "tuft", blades, points.reshape(-1, 3), faces)))
    places = []
    share = min(1.0, 3.0 / len(eyes))
    for z, ring, cut, *lies in lawns:
        for ex, ey in eyes:
            # even to 6 m, then thinner with the square of the distance
            n = int(260000 * share)
            u = rng.random(n)
            r = numpy.where(u < 0.25, 6.0 * numpy.sqrt(u / 0.25), 6.0 * numpy.exp((u - 0.25) / 0.75 * math.log(45 / 6.0)))
            a = rng.uniform(0, 2 * math.pi, n)
            x, y = ex + r * numpy.cos(a), ey + r * numpy.sin(a)
            ok = within(x, y, ring)
            for hole in cut:
                ok &= ~within(x, y, hole)
            size = numpy.maximum(1.0, r / 6.0) ** 0.45 * rng.uniform(0.8, 1.2, n)
            places.append(numpy.c_[x, y, earth(x, y) + z - around["z"] if lies else numpy.full(n, z), size][ok])
    places = numpy.concatenate(places) if places else []
    if not len(places):
        return
    mesh = bpy.data.meshes.new("lawn")
    mesh.vertices.add(len(places))
    mesh.vertices.foreach_set("co", places[:, :3].astype(numpy.float32).ravel())
    mesh.attributes.new("size", "FLOAT", "POINT").data.foreach_set("value", places[:, 3].astype(numpy.float32))
    mesh.attributes.new("turn", "FLOAT", "POINT").data.foreach_set("value", rng.uniform(0, 6.283, len(places)).astype(numpy.float32))
    group = bpy.data.node_groups.new("lawn", "GeometryNodeTree")
    group.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    group.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    new, link = group.nodes.new, group.links.new
    start, end, put = new("NodeGroupInput"), new("NodeGroupOutput"), new("GeometryNodeInstanceOnPoints")
    each, turn = new("GeometryNodeCollectionInfo"), new("ShaderNodeCombineXYZ")
    each.inputs["Collection"].default_value = tufts
    each.inputs["Separate Children"].default_value = True
    put.inputs["Pick Instance"].default_value = True
    for name, to in (("size", put.inputs["Scale"]), ("turn", turn.inputs["Z"])):
        read = new("GeometryNodeInputNamedAttribute")
        read.data_type = "FLOAT"
        read.inputs["Name"].default_value = name
        link(read.outputs["Attribute"], to)
    link(turn.outputs[0], put.inputs["Rotation"])
    link(start.outputs[0], put.inputs["Points"])
    link(each.outputs[0], put.inputs["Instance"])
    link(put.outputs[0], end.inputs[0])
    lawn = stand(mesh)
    blown = lawn.modifiers.new("lawn", "NODES")
    blown.node_group = group
    # `things` asks one tuft after the other, and the ground below says as much
    blown.show_viewport = False


TONES = [(0.62, 0.58, 0.52), (0.55, 0.50, 0.43), (0.66, 0.64, 0.60), (0.42, 0.24, 0.17), (0.50, 0.47, 0.44), (0.60, 0.52, 0.40)]
ROOFS = [(0.27, 0.10, 0.06), (0.10, 0.10, 0.11), (0.22, 0.12, 0.08)]


def town(rows):
    """Blocks and houses as one mesh: the material draws the windows, one to every metre of its
    texture coordinates; a corner in colour says what the wall is painted with."""
    points, faces, uvs, tones = [], [], [], []

    def face(corners, uv, tone):
        at = len(points)
        points.extend(corners)
        faces.append(tuple(range(at, at + len(corners))))
        uvs.extend(uv)
        tones.extend([(*tone, 1.0)] * len(corners))

    none = (0.02, 0.02)
    for k, (x0, y0, x1, y1, high, pitched) in enumerate(rows):
        z = earth((x0 + x1) / 2, (y0 + y1) / 2) - 0.2
        # down to the ground where it is lowest
        deep = z + 0.2 - min(earth(x, y) for x, y in ((x0, y0), (x1, y1)))
        tone = TONES[int(chance(k, 1) * len(TONES))]
        ring = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
        storeys = max(1, round(high / 3.0))
        for i in range(4):
            (ax, ay), (bx, by) = ring[i], ring[(i + 1) % 4]
            n = max(1, round(math.hypot(bx - ax, by - ay) / 3.3))
            u = 40 * (4 * (k % 200) + i)
            face(
                [(ax, ay, z), (bx, by, z), (bx, by, z + high), (ax, ay, z + high)],
                [(u, 0), (u + n, 0), (u + n, storeys), (u, storeys)],
                tone,
            )
            if deep > 0.01:
                face([(ax, ay, z - deep), (bx, by, z - deep), (bx, by, z), (ax, ay, z)], [none] * 4, tone)
        if not pitched:
            # a kerb round the roof, and what stands on it
            face([(*q, z + high) for q in ring], [none] * 4, (0.30, 0.30, 0.30))
            w, d = (x1 - x0) * 0.2, (y1 - y0) * 0.2
            a, b, c, e = x0 + 1.6 * w, y0 + 2 * d, x1 - 1.9 * w, y1 - 1.4 * d
            hut = [(a, b), (c, b), (c, e), (a, e)]
            for i in range(4):
                p, q = hut[i], hut[(i + 1) % 4]
                face([(*p, z + high), (*q, z + high), (*q, z + high + 2.6), (*p, z + high + 2.6)], [none] * 4, tone)
            face([(*q, z + high + 2.6) for q in hut], [none] * 4, (0.30, 0.30, 0.30))
            continue
        roof = ROOFS[int(chance(k, 2) * len(ROOFS))]
        over, z = 0.4, z + high
        if x1 - x0 >= y1 - y0:
            m, up = (y0 + y1) / 2, (y1 - y0) * 0.36
            a, b = (x0, m, z + up), (x1, m, z + up)
            low = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
        else:
            m, up = (x0 + x1) / 2, (x1 - x0) * 0.36
            a, b = (m, y0, z + up), (m, y1, z + up)
            low = [(x1, y0), (x1, y1), (x0, y1), (x0, y0)]
        p = [(*q, z) for q in low]
        face([p[0], p[1], b, a], [none] * 4, roof)
        face([p[2], p[3], a, b], [none] * 4, roof)
        face([p[1], p[2], b], [none] * 3, tone)
        face([p[3], p[0], a], [none] * 3, tone)
    if not faces:
        return
    mesh = bpy.data.meshes.new("town")
    mesh.from_pydata(points, [], faces)
    mesh.uv_layers.new(name="UVMap").data.foreach_set("uv", [v for uv in uvs for v in uv])
    mesh.color_attributes.new("tone", "FLOAT_COLOR", "CORNER").data.foreach_set("color", [v for t in tones for v in t])
    mesh.materials.append(windows())
    stand(mesh)


def windows():
    """Painted walls with a window in every unit square, dark by day; some are lit."""
    material = bpy.data.materials.new("town")
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")

    def scalar(operation, *values):
        node = nodes.new("ShaderNodeMath")
        node.operation = operation
        for socket, value in zip(node.inputs, values):
            if isinstance(value, (int, float)):
                socket.default_value = value
            else:
                links.new(value, socket)
        return node.outputs[0]

    uv, split = nodes.new("ShaderNodeUVMap"), nodes.new("ShaderNodeSeparateXYZ")
    links.new(uv.outputs[0], split.inputs[0])
    half = []
    for axis, middle, wide in ((0, 0.5, 0.21), (1, 0.53, 0.26)):
        part = scalar("FRACT", split.outputs[axis])
        half.append(scalar("LESS_THAN", scalar("ABSOLUTE", scalar("SUBTRACT", part, middle)), wide))
    hole = scalar("MULTIPLY", *half)
    cell, noise = nodes.new("ShaderNodeCombineXYZ"), nodes.new("ShaderNodeTexWhiteNoise")
    for axis in (0, 1):
        links.new(scalar("FLOOR", split.outputs[axis]), cell.inputs[axis])
    links.new(cell.outputs[0], noise.inputs["Vector"])
    tone, mix = nodes.new("ShaderNodeVertexColor"), nodes.new("ShaderNodeMix")
    tone.layer_name = "tone"
    mix.data_type = "RGBA"
    colours = [s for s in mix.inputs if s.type == "RGBA"]
    links.new(hole, mix.inputs[0])
    links.new(tone.outputs["Color"], colours[0])
    colours[1].default_value = (0.03, 0.036, 0.045, 1.0)
    links.new(next(s for s in mix.outputs if s.type == "RGBA"), shader.inputs["Base Color"])
    links.new(scalar("SUBTRACT", 0.9, scalar("MULTIPLY", hole, 0.78)), shader.inputs["Roughness"])
    power = nodes.new("ShaderNodeValue")
    lit = scalar("MULTIPLY", hole, scalar("GREATER_THAN", noise.outputs["Value"], 0.62))
    # not all lamps are as bright as the next
    lit = scalar("MULTIPLY", lit, scalar("ADD", 0.35, scalar("FRACT", scalar("MULTIPLY", noise.outputs["Value"], 17.0))))
    links.new(scalar("MULTIPLY", lit, power.outputs[0]), shader.inputs["Emission Strength"])
    shader.inputs["Emission Color"].default_value = (1.0, 0.60, 0.28, 1.0)
    shining.append((power.outputs[0], 0.05))
    airy.append(material)
    return material


def neighbour(row, number):
    """A block of the model close by: its windows lie in the wall, with a frame and a sill."""
    x0, y0, x1, y1, high, _ = row
    wall = stuff("neighbour", (0.60, 0.56, 0.50), 0.9)
    glass = stuff("dark pane", (0.02, 0.025, 0.03), 0.06)
    lit = bpy.data.materials.get("lit pane")
    if lit is None:
        lit = stuff("lit pane", (0.05, 0.04, 0.03), 0.1)
        socket = principled(lit).inputs
        socket["Emission Color"].default_value = (1.0, 0.62, 0.30, 1.0)
        shining.append((socket["Emission Strength"], 0.05))
        airy.extend([wall, glass, lit])
    points, faces, which = [], [], []

    def quad(corners, material):
        at = len(points)
        points.extend(corners)
        faces.append((at, at + 1, at + 2, at + 3))
        which.append(material)

    z = earth((x0 + x1) / 2, (y0 + y1) / 2) - 0.3
    foot = z - min(earth(x, y) for x, y in ((x0, y0), (x1, y1)))
    foot = 0.3 + max(0.0, foot + 0.3)
    storeys = max(1, round(high / 3.1))
    v = high / storeys
    ring = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    for i in range(4):
        (ax, ay), (bx, by) = ring[i], ring[(i + 1) % 4]
        length = math.hypot(bx - ax, by - ay)
        dx, dy = (bx - ax) / length, (by - ay) / length
        n = max(1, round(length / 3.4))
        u = length / n

        def at(s, t, deep=0.0):
            return ax + dx * s - dy * deep, ay + dy * s + dx * deep, z + 0.3 + t

        quad([at(0, -foot), at(length, -foot), at(length, 0), at(0, 0)], 0)
        for c in range(n):
            for r in range(storeys):
                s0, s1, t0, t1 = c * u, (c + 1) * u, r * v, (r + 1) * v
                p0, p1, q0, q1 = s0 + 0.27 * u, s1 - 0.27 * u, t0 + 0.28 * v, t1 - 0.18 * v
                outer = [(s0, t0), (s1, t0), (s1, t1), (s0, t1)]
                hole = [(p0, q0), (p1, q0), (p1, q1), (p0, q1)]
                for e in range(4):
                    f = (e + 1) % 4
                    quad([at(*outer[e]), at(*outer[f]), at(*hole[f]), at(*hole[e])], 0)
                    quad([at(*hole[e]), at(*hole[f]), at(*hole[f], 0.18), at(*hole[e], 0.18)], 0)
                shines = chance(number * 7 + i, c, r) > 0.62
                quad([at(*q, 0.18) for q in hole], 2 if shines else 1)
                # a frame round it and a post in the middle
                m, e = (p0 + p1) / 2, 0.06
                low, up = q0 + e, q1 - e
                for a, b, c_, d in ((p0, p0 + e, low, up), (p1 - e, p1, low, up), (m - e / 2, m + e / 2, low, up), (p0, p1, q0, q0 + e), (p0, p1, q1 - e, q1)):
                    quad([at(a, c_, 0.13), at(b, c_, 0.13), at(b, d, 0.13), at(a, d, 0.13)], 3)
    quad([(*q, z + 0.3 + high) for q in ring], 0)
    mesh = bpy.data.meshes.new("neighbour")
    mesh.from_pydata(points, [], faces)
    for material in (wall, glass, lit, stuff("window frame", (0.75, 0.75, 0.73), 0.5)):
        mesh.materials.append(material)
    mesh.polygons.foreach_set("material_index", which)
    stand(mesh)


def posts(rows):
    """Street lamps: a pole, an arm, a flat head that shines down after sunset."""
    if not rows:
        return
    steel, face = stuff("post", (0.05, 0.055, 0.06), 0.45, 0.6), stuff("post lamp", (0.8, 0.8, 0.8), 0.4)
    principled(face).inputs["Emission Color"].default_value = (1.0, 0.68, 0.38, 1.0)
    corners, faces = tube([(0, 0, -0.3), (0, 0, 3.0), (0, 0, 6.6), (0, 0.25, 7.0), (0, 1.5, 7.15)], [0.08, 0.065, 0.05, 0.045, 0.035], 10)
    pole = grown(None, "post", steel, corners, faces, True)
    head = [(x, y, z) for z in (7.12, 7.22) for x, y in ((-0.14, 1.3), (0.14, 1.3), (0.14, 2.0), (-0.14, 2.0))]
    head = grown(None, "post", steel, head, [(4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)])
    under = grown(None, "post", face, [(-0.12, 1.32, 7.115), (-0.12, 1.98, 7.115), (0.12, 1.98, 7.115), (0.12, 1.32, 7.115)], [(0, 1, 2, 3)])
    shining.append((principled(face).inputs["Emission Strength"], 1.6))
    light = bpy.data.lights.new("post", "SPOT")
    light.color, light.spot_size, light.spot_blend, light.shadow_soft_size = (1.0, 0.68, 0.38), math.radians(140), 0.8, 0.12
    for x, y, turn in rows:
        put = Matrix.Translation((x, y, earth(x, y))) @ Matrix.Rotation(math.radians(turn), 4, "Z")
        for mesh in (pole, head, under):
            stand(mesh, put)
        lamp = stand(light, put @ Matrix.Translation((0, 1.65, 7.05)))
        lamps.append((lamp, light, "energy", 22.0))


def roads(rows):
    """The streets of the model go on to where one no longer sees them."""
    for look, (x0, y0, x1, y1) in rows:
        material = bpy.data.materials.get(look)
        if material:
            spread_out("road", material, (x0, y0, x1, y1), -0.1)


def surround():
    """Everything of around.rs."""
    for thing in list(bpy.data.objects):
        if thing.name in {name for name, _ in around["dressed"]}:
            bpy.data.objects.remove(thing)
    land = bpy.data.objects.get("site/space/around")
    if land:
        if around["green"] and bpy.data.materials.get("grass"):
            land.data.materials[0] = bpy.data.materials["grass"]
        # seen from above the land of the model has an end
        all = [land.matrix_world @ v.co for v in land.data.vertices]
        (x0, x1), (y0, y1) = ((min(v[i] for v in all), max(v[i] for v in all)) for i in (0, 1))
        z, f = max(v.z for v in all), 9000.0
        rings = [(x0 - f, y0 - f, x1 + f, y0), (x0 - f, y1, x1 + f, y1 + f), (x0 - f, y0, x0, y1), (x1, y0, x1 + f, y1)]
        top = around["fall"][5] if "fall" in around else around["z"]
        for box in rings:
            spread_out("land", land.data.materials[0], box, z - top)
    town(around["blocks"])
    for k, (_, row) in enumerate(around["dressed"]):
        neighbour(row, k)
    plant(around["trees"], 100)
    posts(around["posts"])
    roads(around["roads"])
    if around["lawns"]:
        mown(around["lawns"], around["eyes"])
    airy.extend(m for m in (bpy.data.materials.get(n) for n in ("earth", "grass", "asphalt", "paving")) if m)


def air():
    """A group of nodes with the sky just over the horizon the way one looks; `light` keeps it as
    the world is. Materials take that colour with distance, seen by the camera only."""
    group = bpy.data.node_groups.new("air", "ShaderNodeTree")
    group.interface.new_socket("Shader", in_out="INPUT", socket_type="NodeSocketShader")
    group.interface.new_socket("Shader", in_out="OUTPUT", socket_type="NodeSocketShader")
    new, link = group.nodes.new, group.links.new
    start, end, mix = new("NodeGroupInput"), new("NodeGroupOutput"), new("ShaderNodeMixShader")
    look, flat, back = new("ShaderNodeNewGeometry"), new("ShaderNodeVectorMath"), new("ShaderNodeVectorMath")
    flat.operation, back.operation = "MULTIPLY", "ADD"
    flat.inputs[1].default_value, back.inputs[1].default_value = (-1.0, -1.0, 0.0), (0.0, 0.0, 0.035)
    link(look.outputs["Incoming"], flat.inputs[0])
    link(flat.outputs[0], back.inputs[0])
    sky, turned, photo, glow = new("ShaderNodeTexSky"), new("ShaderNodeMapping"), new("ShaderNodeTexEnvironment"), new("ShaderNodeEmission")
    sky.sky_type, sky.sun_disc = "NISHITA", False
    link(back.outputs[0], sky.inputs[0])
    link(back.outputs[0], turned.inputs["Vector"])
    link(turned.outputs[0], photo.inputs["Vector"])
    ray, far = new("ShaderNodeLightPath"), new("ShaderNodeCameraData")

    def scalar(operation, a, b):
        node = new("ShaderNodeMath")
        node.operation = operation
        for socket, value in zip(node.inputs, (a, b)):
            if isinstance(value, float):
                socket.default_value = value
            else:
                link(value, socket)
        return node.outputs[0]

    # clear air near by: the square makes it start behind the first trees
    away = scalar("DIVIDE", far.outputs["View Distance"], float(around["clear"]))
    away = scalar("DIVIDE", scalar("MULTIPLY", away, away), scalar("ADD", 1.0, away))
    thick = scalar("SUBTRACT", 1.0, scalar("EXPONENT", scalar("MULTIPLY", away, -1.0), 0.0))
    link(scalar("MULTIPLY", thick, ray.outputs["Is Camera Ray"]), mix.inputs[0])
    link(start.outputs[0], mix.inputs[1])
    link(glow.outputs[0], mix.inputs[2])
    link(mix.outputs[0], end.inputs[0])
    for material in airy:
        nodes, links = material.node_tree.nodes, material.node_tree.links
        out = next(n for n in nodes if n.type == "OUTPUT_MATERIAL")
        through = nodes.new("ShaderNodeGroup")
        through.node_tree = group
        links.new(out.inputs["Surface"].links[0].from_socket, through.inputs[0])
        links.new(through.outputs[0], out.inputs["Surface"])
        # air and far windows are looked at; as lamps they would cost much and light nothing
        material.cycles.emission_sampling = "NONE"
    return sky, turned, photo, glow, group
