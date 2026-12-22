# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Runs inside Blender: join.py -- film.json ; numbered PNG files to one MP4 by Blender's FFmpeg."""
import json
import os
import sys

import bpy

job = json.load(open(sys.argv[sys.argv.index("--") + 1], encoding="utf-8"))
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
names = [f"{i + 1:05}.png" for i in range(job["count"])]
strips = scene.sequence_editor_create().strips
strip = strips.new_image("film", os.path.join(job["dir"], names[0]), 1, 1)
for name in names[1:]:
    strip.elements.append(name)
strip.frame_final_duration = len(names)
scene.frame_start, scene.frame_end = 1, len(names)
# the pictures are finished: no second tone curve
scene.view_settings.view_transform = "Standard"
render = scene.render
render.resolution_x, render.resolution_y = job["size"]
render.resolution_percentage = 100
render.fps, render.fps_base = job["fps"], 1.0
render.use_stamp = False
render.image_settings.file_format = "FFMPEG"
render.ffmpeg.format = "MPEG4"
render.ffmpeg.codec = "H264"
render.ffmpeg.constant_rate_factor = "HIGH"
render.ffmpeg.audio_codec = "NONE"
render.filepath = job["out"]
bpy.ops.render.render(animation=True)
