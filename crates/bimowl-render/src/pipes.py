# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Runs inside Blender: where the pipes are, in a building one looks through, on a pale ground.

The job is written by crates/bimowl-render/src/pipes.rs; lengths are metres, z is up."""
import json
import math
import os
import sys

import bpy
from mathutils import Matrix, Vector

job = json.load(open(sys.argv[sys.argv.index("--") + 1], encoding="utf-8"))
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=job["glb"])
scene = bpy.context.scene
looks = {x["name"]: x["colour"] for x in job["pipes"]}


def solid(tree, colour, rough):
    node = tree.nodes.new("ShaderNodeBsdfPrincipled")
    node.inputs["Base Color"].default_value = (*colour, 1)
    node.inputs["Roughness"].default_value = rough
    # a pipe keeps its colour in a dark corner
    node.inputs["Emission Color"].default_value = (*colour, 1)
    node.inputs["Emission Strength"].default_value = 0.5 if rough < 1 else 0.0
    return node


def ghost(tree, colour):
    """Little of its colour, more of it where one looks along a face; no mirror."""
    new = tree.nodes.new
    clear, body, mix = new("ShaderNodeBsdfTransparent"), new("ShaderNodeBsdfDiffuse"), new("ShaderNodeMixShader")
    turn, much = new("ShaderNodeLayerWeight"), new("ShaderNodeMapRange")
    body.inputs["Color"].default_value = (*[0.22 + 0.5 * c for c in colour], 1)
    clear.inputs["Color"].default_value = (0.985, 0.985, 0.985, 1)
    turn.inputs["Blend"].default_value = 0.5
    much.inputs["To Min"].default_value, much.inputs["To Max"].default_value = job["ghost"]
    tree.links.new(turn.outputs["Facing"], much.inputs["Value"])
    tree.links.new(much.outputs["Result"], mix.inputs[0])
    tree.links.new(clear.outputs[0], mix.inputs[1])
    tree.links.new(body.outputs[0], mix.inputs[2])
    return mix


for material in bpy.data.materials:
    tree = material.node_tree
    old = next((n for n in tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
    colour = tuple(old.inputs["Base Color"].default_value)[:3] if old else (0.6, 0.6, 0.6)
    tree.nodes.clear()
    out = tree.nodes.new("ShaderNodeOutputMaterial")
    look = looks.get(material.name)
    shader = solid(tree, look, 0.35) if look else ghost(tree, colour)
    tree.links.new(shader.outputs[0], out.inputs["Surface"])

# only the camera sees what one looks through: pipes inside stand in full light, and it is quick
for thing in scene.objects:
    if thing.type == "MESH" and not any(m and m.name in looks for m in thing.data.materials):
        thing.visible_shadow = thing.visible_diffuse = thing.visible_glossy = False

boxes = [t.matrix_world @ Vector(v) for t in scene.objects if t.type == "MESH" for v in t.bound_box]
low = min(v.z for v in boxes) - 0.05
bpy.ops.mesh.primitive_plane_add(size=4000, location=(boxes[0].x, boxes[0].y, low))
ground = bpy.data.materials.new("ground")
ground.use_nodes = True
tree = ground.node_tree
tree.nodes.clear()
out = tree.nodes.new("ShaderNodeOutputMaterial")
tree.links.new(solid(tree, (0.8, 0.8, 0.79), 1.0).outputs[0], out.inputs["Surface"])
bpy.context.object.data.materials.append(ground)

world = bpy.data.worlds.new("pale")
scene.world = world
world.use_nodes = True
back = world.node_tree.nodes["Background"]
back.inputs["Color"].default_value = (0.93, 0.95, 0.97, 1)
back.inputs["Strength"].default_value = 0.75

cam = job["camera"]
lamp = bpy.data.lights.new("sun", "SUN")
lamp.angle, lamp.energy = math.radians(8), 1.4
sun = bpy.data.objects.new("sun", lamp)
sun.rotation_mode = "QUATERNION"
right, up, forward = (Vector(cam[k]) for k in ("right", "up", "forward"))
# over the left shoulder of who looks
sun.rotation_quaternion = (Vector((0, 0, 1.2)) - forward - 0.8 * right).to_track_quat("Z", "Y")
scene.collection.objects.link(sun)

camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
camera.data.sensor_fit = "HORIZONTAL"
camera.data.sensor_width = 36.0
camera.data.clip_end = 5000
camera.data.lens = cam["focal"]
camera.data.shift_y = cam["shift"]
camera.matrix_world = Matrix.Translation(cam["eye"]) @ Matrix((right, up, -forward)).transposed().to_4x4()
scene.collection.objects.link(camera)
scene.camera = camera

render, cycles = scene.render, scene.cycles
render.engine = "CYCLES"
cycles.device = "CPU"
cycles.samples = job["samples"]
cycles.use_adaptive_sampling = True
cycles.adaptive_threshold = job["noise"]
cycles.use_denoising = True
cycles.denoiser = "OPENIMAGEDENOISE"
cycles.seed = 0
cycles.max_bounces = 2
# one looks through every wall of the building
cycles.transparent_max_bounces = 256
# the colours are those of the plans
scene.view_settings.view_transform = "Standard"
render.resolution_x, render.resolution_y = job["size"]
render.resolution_percentage = 100
render.image_settings.file_format = "PNG"
render.image_settings.color_mode = "RGB"
render.filepath = job["out"][:-4] + ".part.png"
bpy.ops.render.render(write_still=True)
os.replace(render.filepath, job["out"])
