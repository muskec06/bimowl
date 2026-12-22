# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Runs inside Blender: blender --background --factory-startup --python render.py -- job.json

The job is written by crates/bimowl-render/src/lib.rs; lengths are metres, z is up."""
import json
import math
import os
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
        soft.inputs["To Min"].default_value, soft.inputs["To Max"].default_value = 0.9, 1.1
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

def plant(tree):
    """The model of a tree in place of the plain stand-ins, all sharing its meshes."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=tree["gltf"])
    model = [o for o in bpy.data.objects if o not in before]
    for o in [o for o in before if o.name.startswith(tree["stand_in"])]:
        bpy.data.objects.remove(o)
    for i, (x, y, z, scale) in enumerate(tree["at"]):
        # turned by the golden angle and a little taller or shorter, so that no two look alike
        size = scale * (1.0 + 0.08 * math.sin(2.4 * i))
        put = Matrix.Translation((x, y, z)) @ Matrix.Rotation(2.39996 * i, 4, "Z")
        put = put @ Matrix.Scale(size, 4)
        for part in model:
            if part.type == "MESH":
                copy = part.copy()
                copy.parent = None
                copy.matrix_world = put @ part.matrix_world
                scene.collection.objects.link(copy)
    for o in model:
        bpy.data.objects.remove(o)


for tree in job["trees"]:
    if tree["at"]:
        plant(tree)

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
background.inputs["Strength"].default_value = job["sky_strength"]
links.new(sky.outputs[0], background.inputs[0])
lamp = bpy.data.lights.new("sun", "SUN")
lamp.angle = math.radians(0.53)
sun = bpy.data.objects.new("sun", lamp)
sun.rotation_mode = "QUATERNION"
scene.collection.objects.link(sun)

scene.render.engine = "CYCLES"
cycles = scene.cycles
cycles.device = "CPU"
cycles.samples = job["samples"]
cycles.use_adaptive_sampling = True
cycles.adaptive_threshold = job["noise"]
cycles.use_denoising = True
cycles.denoiser = "OPENIMAGEDENOISE"
cycles.seed = 0
cycles.max_bounces = 8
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


def light(at):
    """A sky for the position of the sun, and the sun itself as a lamp."""
    altitude, azimuth = math.radians(at["altitude"]), math.radians(at["azimuth"])
    sky.sun_elevation = max(altitude, 0.0)
    sky.sun_rotation = azimuth
    sun.hide_render = altitude <= 0
    # the lower the sun the more air its light crosses: weaker and warmer
    clear = max(math.sin(altitude), 0.05) ** 0.4
    lamp.energy = job["sun_strength"] * clear
    lamp.color = (1.0, 0.82 + 0.15 * clear, 0.62 + 0.32 * clear)
    flat = math.cos(altitude)
    to_sun = (flat * math.sin(azimuth), flat * math.cos(azimuth), math.sin(altitude))
    sun.rotation_quaternion = Vector(to_sun).to_track_quat("Z", "Y")


lit = None
for frame in job["frames"]:
    start = time.monotonic()
    aim(frame["camera"])
    if frame["sun"] != lit:
        lit = frame["sun"]
        light(lit)
    view.exposure = frame["exposure"]
    view.white_balance_temperature = frame["white"]
    # a picture appears under its name only when it is finished
    part = frame["out"][:-4] + ".part.png"
    render.filepath = part
    bpy.ops.render.render(write_still=True)
    os.replace(part, frame["out"])
    print(f"bimowl: picture {time.monotonic() - start:.2f} s", flush=True)
