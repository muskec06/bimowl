# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Runs inside Blender: blender --background --factory-startup --python render.py -- job.json

The job is written by crates/bimowl-render/src/lib.rs; lengths are metres, z is up."""
import json
import math
import os
import re
import sys
import time
import zipfile

import bpy
import numpy
from mathutils import Matrix, Vector

job = json.load(open(sys.argv[sys.argv.index("--") + 1], encoding="utf-8"))
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=job["glb"])
scene = bpy.context.scene


def pane(material, colour):
    """Thin architectural glass: light goes straight through, the surface mirrors the sky."""
    tree = material.node_tree
    tree.nodes.clear()
    new = tree.nodes.new
    out, mix = new("ShaderNodeOutputMaterial"), new("ShaderNodeMixShader")
    clear, gloss = new("ShaderNodeBsdfTransparent"), new("ShaderNodeBsdfGlossy")
    fresnel = new("ShaderNodeFresnel")
    # the node inverts the index on the back of a face, which would mirror everything there
    # as inside a block of glass; a pane reflects the same from both sides
    side, index = new("ShaderNodeNewGeometry"), new("ShaderNodeMapRange")
    index.inputs["To Min"].default_value = 1.6
    index.inputs["To Max"].default_value = 1 / 1.6
    tree.links.new(side.outputs["Backfacing"], index.inputs["Value"])
    tree.links.new(index.outputs["Result"], fresnel.inputs["IOR"])
    # half way between the colour and white: a pane has two faces
    tint = [math.sqrt(0.35 + 0.65 * c) for c in colour]
    clear.inputs["Color"].default_value = (*tint, 1)
    gloss.inputs["Roughness"].default_value = 0.0
    tree.links.new(fresnel.outputs[0], mix.inputs[0])
    tree.links.new(clear.outputs[0], mix.inputs[1])
    tree.links.new(gloss.outputs[0], mix.inputs[2])
    tree.links.new(mix.outputs[0], out.inputs["Surface"])


for look in job["glass"]:
    material = bpy.data.materials.get(look["name"])
    if material:
        pane(material, look["colour"])

def picture(pack, what, colour):
    """`*_<what>.jpg` of a texture pack as an image, or None."""
    with zipfile.ZipFile(pack) as z:
        for entry in z.namelist():
            if entry.endswith(f"_{what}.jpg"):
                base = os.path.basename(pack)[:-4]
                path = os.path.join(os.path.dirname(job["glb"]), f"{base}-{what}.jpg")
                with open(path, "wb") as f:
                    f.write(z.read(entry))
                image = bpy.data.images.load(path, check_existing=True)
                image.colorspace_settings.name = "sRGB" if colour else "Non-Color"
                return image


def mean(image):
    """Mean colour in linear light."""
    values = numpy.empty(len(image.pixels), dtype=numpy.float32)
    image.pixels.foreach_get(values)
    values = values.reshape(-1, image.channels)[:, :3]
    if image.colorspace_settings.name == "sRGB":
        low = values <= 0.04045
        values = numpy.where(low, values / 12.92, ((values + 0.055) / 1.055) ** 2.4)
    return [max(float(v), 0.01) for v in values.mean(axis=0)]


def surface(material, look):
    """The pattern of a pack in real size, on whatever way a face looks; the colour of the look
    stays the mean colour."""
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    place, scale = nodes.new("ShaderNodeNewGeometry"), nodes.new("ShaderNodeVectorMath")
    width, height = look["size"]
    scale.operation = "MULTIPLY"
    scale.inputs[1].default_value = (1 / width, 1 / width, 1 / height)
    links.new(place.outputs["Position"], scale.inputs[0])

    def sample(what, colour=False):
        image = picture(look["pack"], what, colour)
        if image is None:
            return None, None
        node = nodes.new("ShaderNodeTexImage")
        node.image = image
        node.projection = "BOX"
        links.new(scale.outputs[0], node.inputs["Vector"])
        return node, image

    def maths(operation, a, b):
        node = nodes.new("ShaderNodeVectorMath")
        node.operation = operation
        links.new(a, node.inputs[0])
        if isinstance(b, tuple):
            node.inputs[1].default_value = b
        else:
            links.new(b, node.inputs[1])
        return node.outputs[0]

    node, image = sample("Color", True)
    if node:
        tint = tuple(c / m for c, m in zip(look["colour"], mean(image)))
        colour = maths("MULTIPLY", node.outputs["Color"], tint)
        # the wall of a room is painted: the clouds of a facade would look like damp
        calm = 0.2 if look["painted"] and job["room"] else 1.0
        if calm < 1.0:
            colour = maths("MULTIPLY", colour, (calm,) * 3)
            colour = maths("ADD", colour, tuple(c * (1 - calm) for c in look["colour"]))
        if look["joints"]:
            # mortar is the grey part of the picture: it keeps its own colour
            parts, brick = nodes.new("ShaderNodeSeparateColor"), nodes.new("ShaderNodeMapRange")
            parts.mode = "HSV"
            links.new(node.outputs["Color"], parts.inputs[0])
            brick.inputs["From Min"].default_value = 0.4
            brick.inputs["From Max"].default_value = 0.7
            links.new(parts.outputs[1], brick.inputs["Value"])
            mix = nodes.new("ShaderNodeMix")
            mix.data_type = "VECTOR"
            links.new(brick.outputs["Result"], mix.inputs[0])
            vectors = [s for s in mix.inputs if s.type == "VECTOR" and s.enabled]
            links.new(node.outputs["Color"], vectors[0])
            links.new(colour, vectors[1])
            colour = next(s for s in mix.outputs if s.type == "VECTOR" and s.enabled)
        # slow changes over some metres, so that the repeats of the pattern show less
        noise, soft = nodes.new("ShaderNodeTexNoise"), nodes.new("ShaderNodeMapRange")
        noise.inputs["Scale"].default_value = 0.35
        soft.inputs["To Min"].default_value, soft.inputs["To Max"].default_value = 1 - 0.1 * calm, 1 + 0.1 * calm
        links.new(place.outputs["Position"], noise.inputs["Vector"])
        links.new(noise.outputs["Fac"], soft.inputs["Value"])
        colour = maths("MULTIPLY", colour, soft.outputs["Result"])
        links.new(colour, shader.inputs["Base Color"])
    node, image = sample("Roughness")
    if node:
        rough = maths("MULTIPLY", node.outputs["Color"], (look["rough"] / mean(image)[0],) * 3)
        links.new(rough, shader.inputs["Roughness"])
    node, _ = sample("Displacement")
    if node:
        bump = nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value = 0.5
        bump.inputs["Distance"].default_value = 0.01
        links.new(node.outputs["Color"], bump.inputs["Height"])
        links.new(bump.outputs["Normal"], shader.inputs["Normal"])


for look in job["patterns"]:
    material = bpy.data.materials.get(look["name"])
    if material:
        surface(material, look)

def jointed(material, look):
    """Boards, panels or sheets: a line at every joint, upright ones where a multiple of their width
    along the face is, level ones by the way up it, as in the elevations; no two boards are quite alike."""
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    place = nodes.new("ShaderNodeNewGeometry")

    def vector(operation, a, b):
        node = nodes.new("ShaderNodeVectorMath")
        node.operation = operation
        for k, v in enumerate((a, b)):
            if isinstance(v, tuple):
                node.inputs[k].default_value = v
            elif v is not None:
                links.new(v, node.inputs[k])
        return node.outputs["Value" if operation == "DOT_PRODUCT" else "Vector"]

    def maths(operation, a, b=0.0, c=0.0):
        node = nodes.new("ShaderNodeMath")
        node.operation = operation
        for k, v in enumerate((a, b, c)):
            if isinstance(v, float):
                node.inputs[k].default_value = v
            else:
                links.new(v, node.inputs[k])
        return node.outputs[0]

    normal = place.outputs["True Normal"]
    level = vector("NORMALIZE", vector("CROSS_PRODUCT", (0.0, 0.0, 1.0), normal), None)
    along = vector("DOT_PRODUCT", place.outputs["Position"], level)
    height = vector("DOT_PRODUCT", place.outputs["Position"], vector("CROSS_PRODUCT", normal, level))
    # a face that lies flat has no upright
    stands = maths("LESS_THAN", maths("ABSOLUTE", vector("DOT_PRODUCT", normal, (0.0, 0.0, 1.0))), 0.995)
    half = 0.02 if look["seam"] else 0.006
    lines, which = None, None
    for at, size in ((along, look["wide"]), (height, look["high"])):
        if not size:
            continue
        away = maths("PINGPONG", at, size / 2)
        soft = nodes.new("ShaderNodeMapRange")
        soft.interpolation_type = "SMOOTHSTEP"
        soft.inputs["From Min"].default_value, soft.inputs["From Max"].default_value = half * 0.4, half
        soft.inputs["To Min"].default_value, soft.inputs["To Max"].default_value = 1.0, 0.0
        links.new(away, soft.inputs["Value"])
        line = soft.outputs["Result"]
        lines = line if lines is None else maths("MAXIMUM", lines, line)
        number = maths("FLOOR", maths("DIVIDE", at, float(size)))
        which = number if which is None else maths("ADD", maths("MULTIPLY", which, 57.0), number)
    lines = maths("MULTIPLY", lines, stands)
    chance = nodes.new("ShaderNodeTexWhiteNoise")
    chance.noise_dimensions = "1D"
    links.new(which, chance.inputs["W"])
    spread = 0.34 if look["wood"] else 0.07
    own = maths("MULTIPLY_ADD", chance.outputs["Value"], spread, 1.0 - spread / 2)
    dark = maths("MULTIPLY", own, maths("MULTIPLY_ADD", lines, -0.35 if look["seam"] else -0.75, 1.0))
    base = shader.inputs["Base Color"]
    tint = nodes.new("ShaderNodeVectorMath")
    tint.operation = "SCALE"
    if base.links:
        links.new(base.links[0].from_socket, tint.inputs[0])
    else:
        tint.inputs[0].default_value = tuple(base.default_value)[:3]
    links.new(dark, tint.inputs["Scale"])
    links.new(tint.outputs[0], base)
    bump = nodes.new("ShaderNodeBump")
    bump.invert = not look["seam"]
    bump.inputs["Strength"].default_value = 0.8
    bump.inputs["Distance"].default_value = 0.025 if look["seam"] else 0.012
    links.new(lines, bump.inputs["Height"])
    face = shader.inputs["Normal"]
    if face.links:
        links.new(face.links[0].from_socket, bump.inputs["Normal"])
    links.new(bump.outputs["Normal"], face)


for look in job["joints"]:
    material = bpy.data.materials.get(look["name"])
    if material and material.node_tree:
        jointed(material, look)

def principled(material):
    return next((n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)


def edge(material):
    """Edges rounded by a centimetre in the light only: they shine as real ones do."""
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = principled(material)
    if shader:
        soft = nodes.new("ShaderNodeBevel")
        soft.samples = 4
        soft.inputs["Radius"].default_value = 0.01
        bump = next((n for n in nodes if n.type == "BUMP"), None)
        links.new(soft.outputs[0], (bump or shader).inputs["Normal"])


# a room is looked at from inside: no edge there shines enough to be worth the time
for name in [] if job["room"] else job["edges"]:
    material = bpy.data.materials.get(name)
    if material:
        edge(material)

def sheer(material):
    """Thin cloth: half of the light goes through and spreads."""
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = principled(material)
    if any(n.type == "BSDF_TRANSLUCENT" for n in nodes):
        return
    through, mix = nodes.new("ShaderNodeBsdfTranslucent"), nodes.new("ShaderNodeMixShader")
    through.inputs["Color"].default_value = shader.inputs["Base Color"].default_value
    links.new(shader.outputs[0], mix.inputs[1])
    links.new(through.outputs[0], mix.inputs[2])
    out = next(n for n in nodes if n.type == "OUTPUT_MATERIAL")
    links.new(mix.outputs[0], out.inputs["Surface"])


if bpy.data.materials.get("sheer"):
    sheer(bpy.data.materials["sheer"])

shining = []
# a strip of light is small and bright, a shade large and mild
for name, power in (("light", 1.0), ("shade", 0.035 if job["room"] else 0.22), ("glow", 0.6)):
    material = stuff(name) if name == "glow" and job["room"] else bpy.data.materials.get(name)
    if material:
        socket = principled(material).inputs
        socket["Emission Color"].default_value = (1.0, 0.62, 0.32, 1.0)
        shining.append((socket["Emission Strength"], power))

rain = []


def rained(material):
    """Darker and smoother after rain, with a puddle here and there; `rain` says how much."""
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = principled(material)
    if not shader:
        return
    wet = nodes.new("ShaderNodeValue")
    rain.append(wet.outputs[0])

    def scalar(operation, *values):
        node = nodes.new("ShaderNodeMath")
        node.operation = operation
        node.use_clamp = True
        for socket, value in zip(node.inputs, values):
            if isinstance(value, float):
                socket.default_value = value
            else:
                links.new(value, socket)
        return node.outputs[0]

    place, noise = nodes.new("ShaderNodeNewGeometry"), nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 0.16
    noise.inputs["Detail"].default_value = 4.0
    links.new(place.outputs["Position"], noise.inputs["Vector"])
    # the noise lies around a half: only its peaks are puddles
    pool = scalar("MULTIPLY", scalar("SUBTRACT", noise.outputs[0], 0.60), 12.0)
    pool = scalar("MULTIPLY", pool, wet.outputs[0])
    # far away they run together and look like a sea
    far = nodes.new("ShaderNodeCameraData")
    near = scalar("SUBTRACT", 1.0, scalar("DIVIDE", far.outputs["View Distance"], 35.0))
    pool = scalar("MULTIPLY", pool, scalar("MULTIPLY", near, 2.0))
    slot = shader.inputs["Roughness"]
    dry = slot.links[0].from_socket if slot.is_linked else slot.default_value
    damp = scalar("MULTIPLY", dry, scalar("SUBTRACT", 1.0, scalar("MULTIPLY", wet.outputs[0], 0.35)))
    rough = scalar("MULTIPLY", damp, scalar("SUBTRACT", 1.0, scalar("MULTIPLY", pool, 0.92)))
    links.new(rough, slot)
    slot = shader.inputs["Base Color"]
    colour = nodes.new("ShaderNodeVectorMath")
    colour.operation = "SCALE"
    if slot.is_linked:
        links.new(slot.links[0].from_socket, colour.inputs[0])
    else:
        colour.inputs[0].default_value = slot.default_value[:3]
    links.new(scalar("SUBTRACT", 1.0, scalar("MULTIPLY", wet.outputs[0], 0.45)), colour.inputs["Scale"])
    links.new(colour.outputs[0], slot)


if any(frame["wet"] for frame in job["frames"]):
    for name in ("asphalt", "paving", "earth"):
        material = bpy.data.materials.get(name)
        if material:
            rained(material)

lamps = []


def shine(rows):
    """The lamps of the model by what they give; the GLB has their bodies."""
    for x, y, z, _, _, lumens, wide in rows:
        light = bpy.data.lights.new("own", "AREA" if wide else "SPOT")
        light.color = (1.0, 0.74, 0.50)
        if wide:
            # all of it goes down; the energy of a spot is that of a whole ball
            light.shape, light.size, power = "DISK", min(wide, 0.6), lumens * 0.00085
        else:
            light.spot_size, light.spot_blend = math.radians(105), 0.9
            light.shadow_soft_size, power = 0.04, lumens * 0.0043
        put = bpy.data.objects.new("own", light)
        put.location = (x, y, z)
        # nobody sees the light itself, only its lamp
        put.visible_camera = False
        scene.collection.objects.link(put)
        lamps.append((put, light, "energy", power))


def spots(rows):
    """The small lamps of a room looked at from inside: a spot in a ring in the ceiling."""
    for x, y, z, *_ in rows:
        ring = Matrix.Translation((x, y, z + 0.012))
        turned(ring, [(0.052, 0.004), (0.052, 0.0), (0.040, 0.0), (0.036, 0.006)], stuff("ring", (0.7, 0.7, 0.68), 0.5))
        face = turned(ring, [(0.037, 0.005), (0.0, 0.005)], stuff("spot"))
        light = bpy.data.lights.new("spot", "SPOT")
        light.color, light.spot_size, light.spot_blend = (1.0, 0.74, 0.50), math.radians(105), 0.9
        light.shadow_soft_size = 0.04
        put = bpy.data.objects.new("spot", light)
        put.location = (x, y, z - 0.01)
        scene.collection.objects.link(put)
        lamps.append((put, light, "energy", 2.6))
    shader = principled(stuff("spot"))
    shader.inputs["Emission Color"].default_value = (1.0, 0.74, 0.50, 1.0)
    if rows:
        lamps.append((face, shader.inputs["Emission Strength"], "default_value", 0.5))


def hang(rows, small, warm):
    """Lamps of one kind as one mesh; they only shine down."""
    if not rows:
        return
    # a small one has a third of the area and stands alone in its room: brighter
    half, power = ((0.12, 0.12), 6.0) if small else ((0.6, 0.08), 1.0)
    x, y = half
    corners = [
        (r[0] + a * x, r[1] + b * y, r[2])
        for r in rows
        for a, b in ((-1, -1), (-1, 1), (1, 1), (1, -1))
    ]
    mesh = bpy.data.meshes.new("lamps")
    mesh.from_pydata(corners, [], [tuple(range(i, i + 4)) for i in range(0, len(corners), 4)])
    material = bpy.data.materials.new("lamp")
    material.use_nodes = True
    shader = principled(material)
    shader.inputs["Emission Color"].default_value = (1.0, *((0.62, 0.30) if warm else (0.80, 0.58)), 1.0)
    mesh.materials.append(material)
    put = bpy.data.objects.new("lamps", mesh)
    scene.collection.objects.link(put)
    lamps.append((put, shader.inputs["Emission Strength"], "default_value", power))


room = job["room"]
for small in (0, 1):
    if small and room:
        spots([r for r in job["lamps"] if r[3] and not r[5]])
        shine([r for r in job["lamps"] if r[5]])
        continue
    for warm in (0, 1):
        hang([r for r in job["lamps"] if (r[3], r[4]) == (small, warm)], small, warm)


def outdoors(rows):
    """The lamps of the garden: a post shines all round, a spot up into its tree, one at a door down, and
    those of a pool into its water."""
    glow = principled(stuff("garden lamp"))
    glow.inputs["Emission Color"].default_value = (1.0, 0.74, 0.50, 1.0)
    faces = []
    for x, y, z, dx, dy, dz, lumens, kind in rows:
        way = Vector((dx, dy, dz))
        post, tree, pool = kind == 0, kind == 1, kind == 2
        light = bpy.data.lights.new("garden", "POINT" if post else "SPOT")
        light.color = (0.75, 0.93, 1.0) if pool else (1.0, 0.74, 0.50)
        light.shadow_soft_size = 0.05
        if post:
            power = lumens * 0.004
        else:
            light.spot_size = math.radians(150 if pool else 70 if tree else 120)
            light.spot_blend, power = 0.8, lumens * (0.04 if tree else 0.0043)
        put = bpy.data.objects.new("garden", light)
        put.location = Vector((x, y, z)) + (Vector() if post else way * 0.03)
        put.rotation_euler = way.to_track_quat("-Z", "Y").to_euler()
        put.visible_camera = False
        scene.collection.objects.link(put)
        lamps.append((put, light, "energy", power))
        if post:
            # its glass under the cap; the light is inside and has to come out
            ring = Matrix.Translation((x, y, z))
            face = turned(ring, [(0.036, -0.036), (0.036, 0.036)], stuff("garden lamp"))
            face.visible_shadow = False
            faces.append(face)
    if faces:
        lamps.append((faces[0], glow.inputs["Emission Strength"], "default_value", 3.0))


outdoors(job["garden"])


def product(thing):
    """A file of the user's own in place of the plain pieces, all sharing its meshes: its back to the
    wall, in the middle, on the floor. Its size stays that of the file."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=thing["file"])
    model = [o for o in bpy.data.objects if o not in before]
    # its front is +z in the file, which Blender turns to -y; pieces look to +y
    turn = Matrix.Rotation(math.radians(180 + thing["turn"]), 4, "Z") @ Matrix.Scale(thing["scale"], 4)
    bpy.context.view_layer.update()
    parts = [(o, turn @ o.matrix_world) for o in model if o.type == "MESH"]
    corners = [m @ Vector(c) for o, m in parts for c in o.bound_box]
    if not corners:
        return
    low, high = ([f(c[i] for c in corners) for i in range(3)] for f in (min, max))
    up = thing["top"] - high[2] if thing["top"] else -low[2]
    back = (low[0] + high[0]) / -2, -low[1], up
    for piece in thing["pieces"]:
        put = place(piece) @ Matrix.Translation(back)
        plain = bpy.data.objects.get(piece["name"])
        if plain:
            bpy.data.objects.remove(plain)
        for part, m in parts:
            copy = part.copy()
            copy.name = piece["name"]
            copy.parent = None
            copy.matrix_world = put @ m
            scene.collection.objects.link(copy)
    for o in model:
        bpy.data.objects.remove(o)


for thing in job["products"]:
    product(thing)
# what ends flush with the top of a floor must not show in it
for thing in bpy.data.objects:
    if "/beam/" in thing.name or "/column/" in thing.name or "/wall/" in thing.name:
        thing.location.z -= 0.002
# better than the plain ones of the model
for thing in [o for o in bpy.data.objects if o.name.startswith("site/space/tree.")]:
    bpy.data.objects.remove(thing)
around = job["around"]
plant(job["trees"], 0)
bedded(job["planted"])
if around:
    surround()

if room:
    lay(set(room["boards"]), set(room["tiles"]))
    for piece in room["pieces"]:
        before = set(bpy.data.objects)
        dress(piece, room["bare"])
        for made in set(bpy.data.objects) - before:
            made.name = piece["name"]
    portals()
    for at in bulbs:
        light = bpy.data.lights.new("bulb", "POINT")
        light.color, light.shadow_soft_size = (1.0, 0.70, 0.44), 0.04
        put = bpy.data.objects.new("bulb", light)
        put.location = at
        scene.collection.objects.link(put)
        lamps.append((put, light, "energy", 0.4))

camera = bpy.data.objects.new("shot", bpy.data.cameras.new("shot"))
camera.data.sensor_fit = "HORIZONTAL"
camera.data.sensor_width = 36.0
camera.data.clip_start, camera.data.clip_end = 0.05, 5000.0
scene.collection.objects.link(camera)
scene.camera = camera

world = bpy.data.worlds.new("sky")
world.use_nodes = True
scene.world = world
nodes, links = world.node_tree.nodes, world.node_tree.links
sky = nodes.new("ShaderNodeTexSky")
sky.sky_type = "NISHITA"
sky.sun_disc = False
background = nodes["Background"]
links.new(sky.outputs[0], background.inputs[0])
seen = nodes.new("ShaderNodeMapRange")
links.new(nodes.new("ShaderNodeLightPath").outputs["Is Camera Ray"], seen.inputs["Value"])
if room:
    links.new(seen.outputs["Result"], background.inputs["Strength"])
where, turned = nodes.new("ShaderNodeTexCoord"), nodes.new("ShaderNodeMapping")
ahead = where.outputs["Generated"]
if around:
    # as high as air() looks: the haze over the land and the sky behind it meet without a line
    above = nodes.new("ShaderNodeVectorMath")
    above.operation = "MAXIMUM"
    above.inputs[1].default_value = (-1.0, -1.0, 0.035)
    links.new(ahead, above.inputs[0])
    ahead = above.outputs[0]
    links.new(ahead, sky.inputs[0])
links.new(ahead, turned.inputs["Vector"])
photo = nodes.new("ShaderNodeTexEnvironment")
links.new(turned.outputs[0], photo.inputs["Vector"])
haze = air() if around else None
lamp = bpy.data.lights.new("sun", "SUN")
lamp.angle = math.radians(0.53)
sun = bpy.data.objects.new("sun", lamp)
sun.rotation_mode = "QUATERNION"
scene.collection.objects.link(sun)

scene.render.engine = "CYCLES"
cycles = scene.cycles
cycles.device = "CPU"
cycles.samples = job["samples"] * 3 // 4 if room else job["samples"]
cycles.use_adaptive_sampling = True
# soft light on plain walls: what noise is left the denoiser takes away
cycles.adaptive_threshold = job["noise"] * (2.0 if room else 1.0)
cycles.use_denoising = True
cycles.denoiser = "OPENIMAGEDENOISE"
cycles.seed = 0
cycles.use_light_tree = True
cycles.max_bounces = 6 if room else 8
cycles.transparent_max_bounces = 16
cycles.caustics_reflective = cycles.caustics_refractive = False
view = scene.view_settings
view.view_transform = "AgX"
view.look = "AgX - Medium High Contrast"
# white as the camera sees it: the light of the sky alone is blue
view.use_white_balance = True
render = scene.render
render.resolution_x, render.resolution_y = job["size"]
render.resolution_percentage = 100
render.image_settings.file_format = "PNG"
render.image_settings.color_mode = "RGB"
# from one picture to the next only the camera moves
render.use_persistent_data = len(job["frames"]) > 1


def aim(cam):
    """The picture is shifted, not tilted, to keep verticals vertical."""
    camera.data.lens = cam["focal"]
    camera.data.shift_y = cam["shift"]
    right, up, forward = (Vector(cam[k]) for k in ("right", "up", "forward"))
    turn = Matrix((right, up, -forward)).transposed().to_4x4()
    camera.matrix_world = Matrix.Translation(cam["eye"]) @ turn


def light(frame):
    """Sky, sun, lamps and rain of a picture."""
    at = frame["sun"]
    for put, what, field, power in lamps:
        put.hide_render = not frame["lamps"] and not room
        setattr(what, field, frame["lamps"] * power)
    for strength, power in shining:
        strength.default_value = frame["lamps"] * power
    for wet in rain:
        wet.default_value = frame["wet"]
    mood = job["skies"].get(frame["mood"])
    strength = (mood or {"strength": job["sky_strength"]})["strength"]
    # lamps are weak beside even a dusk sky; and a photographer takes what is seen through the
    # window darker by day
    strength *= 0.3 if room and frame["mood"] == "dusk" else 1.0
    background.inputs["Strength"].default_value = strength
    seen.inputs["To Min"].default_value = strength
    seen.inputs["To Max"].default_value = strength * (0.2 if room and frame["mood"] != "dusk" else 1.0)
    skies = [(photo, turned, sky, background.inputs[0], links)]
    if haze:
        skies.append((haze[2], haze[1], haze[0], haze[3].inputs["Color"], haze[4].links))
        haze[3].inputs["Strength"].default_value = seen.inputs["To Max"].default_value if room else strength
    for a, b, c, to, by in skies:
        by.new((a if mood else c).outputs[0], to)
        if mood:
            a.image = bpy.data.images.load(mood["file"], check_existing=True)
            # the left edge of the picture is west, and it goes round by north
            b.inputs["Rotation"].default_value[2] = math.radians(at["azimuth"] + 90 - mood["glow"])
    if mood:
        sun.hide_render = True
        return
    altitude, azimuth = math.radians(at["altitude"]), math.radians(at["azimuth"])
    for one in (s[2] for s in skies):
        one.sun_elevation = max(altitude, 0.0)
        one.sun_rotation = azimuth
    sun.hide_render = altitude <= 0 or not frame["sun_strength"]
    # the lower the sun the more air its light crosses: weaker and warmer
    clear = max(math.sin(altitude), 0.05) ** 0.4
    lamp.energy = frame["sun_strength"] * clear
    lamp.color = (1.0, 0.82 + 0.15 * clear, 0.62 + 0.32 * clear)
    flat = math.cos(altitude)
    to_sun = (flat * math.sin(azimuth), flat * math.cos(azimuth), math.sin(altitude))
    sun.rotation_quaternion = Vector(to_sun).to_track_quat("Z", "Y")


def metered(target):
    """The exposure at which a small rough picture is as bright as `target` in the middle tones."""
    size, samples, name = render.resolution_percentage, cycles.samples, job["glb"] + ".exr"
    longest = max(job["size"])
    render.resolution_percentage, cycles.samples = max(1, round(12800 / longest)), 24
    render.image_settings.file_format, render.filepath = "OPEN_EXR", name
    bpy.ops.render.render(write_still=True)
    render.resolution_percentage, cycles.samples = size, samples
    render.image_settings.file_format = "PNG"
    render.image_settings.color_mode = "RGB"
    taken = bpy.data.images.load(name)
    values = numpy.empty(len(taken.pixels), dtype=numpy.float32)
    taken.pixels.foreach_get(values)
    grey = values.reshape(-1, taken.channels)[:, :3] @ numpy.array([0.2126, 0.7152, 0.0722], dtype=numpy.float32)
    # windows and lamps may burn out, dark corners may stay dark
    low, high = numpy.quantile(grey, [0.05, 0.9])
    grey = grey[(grey >= low) & (grey <= high)]
    bright = float(numpy.exp(numpy.log(numpy.maximum(grey, 1e-5)).mean()))
    # a tenth of a stop, so that noise does not show in the next picture
    return round(math.log2(target / bright), 1)


def things(ask):
    """Writes what the camera sees at every point of a small picture: a line with its size and the
    names, then a number of two bytes for each point, 0 for the sky."""
    longest = max(render.resolution_x, render.resolution_y)
    w, h = (max(1, round(v * ask["long"] / longest)) for v in (render.resolution_x, render.resolution_y))
    for thing in scene.objects:
        thing.hide_set(thing.hide_render)
    bpy.context.view_layer.update()
    graph = bpy.context.evaluated_depsgraph_get()
    a, b, c, d = (camera.matrix_world @ v for v in camera.data.view_frame(scene=scene))
    eye = camera.matrix_world.translation
    # all rays of a plan go the same way
    ahead = camera.matrix_world.to_quaternion() @ Vector((0, 0, -1)) if camera.data.type == "ORTHO" else None
    # every ray asks every thing: those wholly beyond one side of the picture need not be asked
    corners = [a, b, c, d]
    for p, q, across in zip(corners, corners[1:] + corners[:1], corners[2:] + corners[:2]):
        side = (q - p).cross(ahead or p - eye)
        side = side if side.dot(across - p) > 0 else -side
        for thing in scene.objects:
            box = [thing.matrix_world @ Vector(v) for v in thing.bound_box]
            if thing.type == "MESH" and all((v - p).dot(side) < 0 for v in box):
                thing.hide_set(True)
    bpy.context.view_layer.update()
    graph = bpy.context.evaluated_depsgraph_get()
    names, ids, told = {"": 0}, numpy.zeros((h, w), dtype="<u2"), {}

    def called(thing, face):
        """The element and what this face of it is made of: a cushion is not its sofa."""
        mesh = thing.evaluated_get(graph).data
        # a curve has one material and no faces
        which = mesh.polygons[face].material_index if thing.type == "MESH" else 0
        of = mesh.materials[which] if len(mesh.materials) else None
        # Blender numbers what has the same name
        parts = [re.sub(r"(\.\d{3})+$", "", n) for n in (thing.name, of.name if of else "")]
        return f"{parts[0]} ({parts[1]})" if parts[1] else parts[0]

    for y in range(h):
        left, right = d.lerp(c, (y + 0.5) / h), a.lerp(b, (y + 0.5) / h)
        for x in range(w):
            to = left.lerp(right, (x + 0.5) / w)
            hit, _, _, face, thing, _ = scene.ray_cast(graph, ahead and to or eye, ahead or to - eye)
            if hit:
                key = thing.name, face
                if key not in told:
                    told[key] = names.setdefault(called(thing, face), len(names))
                ids[y, x] = told[key]
    with open(ask["out"], "wb") as f:
        f.write(json.dumps({"size": [w, h], "names": list(names)}).encode() + b"\n" + ids.tobytes())


lit = None
for frame in job["frames"]:
    start = time.monotonic()
    aim(frame["camera"])
    if "things" in job:
        things(job["things"])
        if job["things"]["only"]:
            break
    now = [frame[k] for k in ("mood", "sun", "lamps")]
    if now != lit:
        lit = now
        light(frame)
    view.exposure = metered(frame["meter"]) if frame["meter"] else frame["exposure"]
    view.white_balance_temperature = frame["white"]
    view.white_balance_tint = 24.0 if frame["meter"] and not frame["lamps"] else 10.0
    # a picture appears under its name only when it is finished
    part = frame["out"][:-4] + ".part.png"
    render.filepath = part
    bpy.ops.render.render(write_still=True)
    os.replace(part, frame["out"])
    print(f"bimowl: picture {time.monotonic() - start:.2f} s", flush=True)
