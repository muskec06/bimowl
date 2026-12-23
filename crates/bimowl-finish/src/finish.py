# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Runs inside Blender for its Python: finish.py -- <job.json> ; one paid call, never repeated.

Sends one picture and one text to the image model, and writes its answer and, for the guard, both
pictures small and raw. The key is read here from the environment and written nowhere."""
import base64
import json
import os
import sys
import urllib.error
import urllib.request

import bpy
import numpy

job = json.load(open(sys.argv[sys.argv.index("--") + 1], encoding="utf-8"))
LONGEST = 2048


def load(name):
    """Lines from the top; red, green, blue and cover."""
    image = bpy.data.images.load(name)
    image.colorspace_settings.name = "Non-Color"
    image.alpha_mode = "CHANNEL_PACKED"
    values = numpy.empty(len(image.pixels), dtype=numpy.float32)
    image.pixels.foreach_get(values)
    return values.reshape(image.size[1], image.size[0], 4)[::-1]


def save(values, name):
    height, width = values.shape[:2]
    image = bpy.data.images.new("out", width, height, alpha=bool(values[..., 3].min() < 1))
    image.colorspace_settings.name = "Non-Color"
    image.alpha_mode = "CHANNEL_PACKED"
    image.pixels.foreach_set(values[::-1].astype(numpy.float32).ravel())
    image.file_format, image.filepath_raw = "PNG", name
    image.save()


def fit(values, width, height):
    """Another size: the mean of what a point covers, or between points when it grows."""
    for axis, new in ((0, height), (1, width)):
        old = values.shape[axis]
        if new == old:
            continue
        if new < old:
            total = numpy.insert(numpy.cumsum(values, axis=axis, dtype=numpy.float64), 0, 0.0, axis=axis)
            at = numpy.linspace(0, old, new + 1)
        else:
            total, at = values, numpy.clip((numpy.arange(new) + 0.5) * old / new - 0.5, 0, old - 1)
        low = numpy.minimum(at.astype(int), total.shape[axis] - 2)
        part = (at - low).reshape([-1 if i == axis else 1 for i in range(3)])
        mixed = total.take(low, axis) * (1 - part) + total.take(low + 1, axis) * part
        values = numpy.diff(mixed, axis=axis) * new / old if new < old else mixed
    return values.astype(numpy.float32)


ours = load(job["picture"])
cover = ours[..., 3:4]
paper = numpy.array(job["paper"], dtype=numpy.float32) / 255
flat = numpy.concatenate([ours[..., :3] * cover + paper * (1 - cover), numpy.ones_like(cover)], axis=2)
height, width = flat.shape[:2]
# the models know a few shapes only: ours lies in the middle of the nearest, its rim drawn out
shapes = [tuple(map(int, r.split(":"))) for r in job["shapes"]]
a, b = min(shapes, key=lambda r: abs(numpy.log(r[0] / r[1] * height / width)))
whole = max(width, round(height * a / b)), max(height, round(width * b / a))
left, top = (whole[0] - width) // 2, (whole[1] - height) // 2
framed = numpy.pad(flat, ((top, whole[1] - height - top), (left, whole[0] - width - left), (0, 0)), "edge")
shrink = min(1.0, LONGEST / max(whole))
framed = fit(framed, round(whole[0] * shrink), round(whole[1] * shrink))
save(framed, job["sent"])
ask = {
    "model": job["model"],
    # nothing of it is kept at the service for later calls
    "store": False,
    "input": [
        {"type": "text", "text": job["prompt"]},
        {
            "type": "image",
            "mime_type": "image/png",
            "data": base64.b64encode(open(job["sent"], "rb").read()).decode(),
        },
    ],
    "response_format": {
        "type": "image",
        "mime_type": "image/jpeg",
        "aspect_ratio": f"{a}:{b}",
        "image_size": "2K",
    },
}
head = {
    "Content-Type": "application/json",
    "Api-Revision": "2026-05-20",
    "User-Agent": "bimowl",
    "x-goog-api-key": os.environ[job["key"]],
}


def stop(why):
    print(f"Error: {why}")
    sys.exit(1)


try:
    call = urllib.request.Request(job["url"], json.dumps(ask).encode(), head)
    with urllib.request.urlopen(call, timeout=300) as answer:
        said = json.load(answer)
except urllib.error.HTTPError as e:
    try:
        why = json.load(e)["error"]["message"]
    except (ValueError, KeyError, TypeError):
        why = e.reason
    stop(f"{e.code} {' '.join(str(why).split())[:200]}")
except (OSError, ValueError) as e:
    stop(e)
found = [
    part["data"]
    for step in said.get("steps", [])
    if step.get("type") == "model_output"
    for part in step.get("content", [])
    if part.get("type") == "image" and part.get("data")
]
if not found:
    stop("the answer has no picture in it; it may still be billed")
with open(job["answer"], "wb") as f:
    f.write(base64.b64decode(found[0]))
theirs = load(job["answer"])
high, wide = theirs.shape[:2]
x0, x1 = (round(v * wide / whole[0]) for v in (left, left + width))
y0, y1 = (round(v * high / whole[1]) for v in (top, top + height))
theirs = theirs[y0:y1, x0:x1]
if cover.min() < 1:
    # what lies on a sheet keeps its size and its outline
    theirs = fit(theirs, width, height)
    theirs = numpy.concatenate([theirs[..., :3], cover], axis=2)
save(theirs, job["out"])
theirs = theirs[..., :3] * theirs[..., 3:4] + paper * (1 - theirs[..., 3:4])
with open(job["small"], "wb") as f:
    for values in (flat[..., :3], theirs):
        f.write((fit(values, *job["size"]) * 255 + 0.5).clip(0, 255).astype(numpy.uint8).tobytes())
