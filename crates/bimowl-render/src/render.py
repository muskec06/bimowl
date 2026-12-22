# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Runs inside Blender: blender --background --factory-startup --python render.py -- job.json

The job is written by crates/bimowl-render/src/lib.rs; lengths are metres, z is up."""
import json
import math
import sys

import bpy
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

# camera: the picture is shifted, not tilted, to keep verticals vertical
cam = job["camera"]
data = bpy.data.cameras.new("shot")
data.sensor_fit = "HORIZONTAL"
data.sensor_width = 36.0
data.lens = cam["focal"]
data.shift_y = cam["shift"]
data.clip_start, data.clip_end = 0.05, 5000.0
camera = bpy.data.objects.new("shot", data)
right, up, forward = (Vector(cam[k]) for k in ("right", "up", "forward"))
turn = Matrix((right, up, -forward)).transposed().to_4x4()
camera.matrix_world = Matrix.Translation(cam["eye"]) @ turn
scene.collection.objects.link(camera)
scene.camera = camera

# light: a sky for the position of the sun, and the sun itself as a lamp
altitude, azimuth = (math.radians(job["sun"][k]) for k in ("altitude", "azimuth"))
to_sun = Vector(
    (
        math.cos(altitude) * math.sin(azimuth),
        math.cos(altitude) * math.cos(azimuth),
        math.sin(altitude),
    )
)
world = bpy.data.worlds.new("sky")
world.use_nodes = True
scene.world = world
nodes, links = world.node_tree.nodes, world.node_tree.links
sky = nodes.new("ShaderNodeTexSky")
sky.sky_type = "NISHITA"
sky.sun_disc = False
sky.sun_elevation = max(altitude, 0.0)
sky.sun_rotation = azimuth
background = nodes["Background"]
background.inputs["Strength"].default_value = job["sky_strength"]
links.new(sky.outputs[0], background.inputs[0])
if altitude > 0:
    lamp = bpy.data.lights.new("sun", "SUN")
    # the lower the sun the more air its light crosses: weaker and warmer
    clear = max(math.sin(altitude), 0.05) ** 0.4
    lamp.energy = job["sun_strength"] * clear
    lamp.color = (1.0, 0.82 + 0.15 * clear, 0.62 + 0.32 * clear)
    lamp.angle = math.radians(0.53)
    sun = bpy.data.objects.new("sun", lamp)
    sun.rotation_mode = "QUATERNION"
    sun.rotation_quaternion = to_sun.to_track_quat("Z", "Y")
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
view.exposure = job["exposure"]
# white as the camera sees it: the light of the sky alone is blue
view.use_white_balance = True
view.white_balance_temperature = job["white"]
render = scene.render
render.resolution_x, render.resolution_y = job["size"]
render.resolution_percentage = 100
render.image_settings.file_format = "PNG"
render.image_settings.color_mode = "RGB"
render.filepath = job["out"]
bpy.ops.render.render(write_still=True)
