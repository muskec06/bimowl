#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Daylight of the same room in bimowl and in Radiance (see scripts/light-check.py for how to get it): percent of the
light outside from place to place under the overcast sky of the CIE. Not run by check.sh.

  RADIANCE=radiance/pyradiance BIMOWL=target/release/bimowl python3 scripts/day-check.py [--black]
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
BIMOWL = str(ROOT / os.environ.get("BIMOWL", "target/release/bimowl"))
RADIANCE = pathlib.Path(os.environ.get("RADIANCE", "radiance/pyradiance")).resolve()
ENV = dict(os.environ, PATH=f"{RADIANCE / 'bin'}:{os.environ['PATH']}", RAYPATH=f".:{RADIANCE / 'lib'}")
TABLE = 0.75
GLASS = 0.7
# Radiance looks at every seventh place, which is enough and quick
EACH = 7
# what gives back how much, as in bimowl; the floor is that of the room
BACK = {"ceiling": 0.7, "wall": 0.5, "floor": 0.2, "ground": 0.2, "house": 0.3}
# a room of 6 x 5 m inside, 2.8 m high, walls of 300; its south-west inner corner is at 150, 150
MODEL = """building "Room"
grid x A B at 0 6300
grid y 1 2 at 0 5300
level L00 at 0
level RF at 3000
site ground 8000 at 0
type wall W30 thickness 300 material masonry
type slab S20 thickness 200 material concrete
type window F size {wide}x1500 sill 900 frame 1 panes 1x1
override L00
  wall W30 loop A/1 .. B/2 as w
  window F on 1 between A and B as south
  space office within A/1 .. B/2 as desks
override RF
  slab S20 within A/1 .. B/2
{more}"""
DARK = 'look black colour "000000"\nfinish office floor black walls black ceiling black\n'
# name, width of the window, more of the model, more boxes of Radiance: corner and size in m
CASES = [
    ("a window of 2 m", 2000, "", []),
    ("a window of 5 m", 5000, "", []),
    ("a roof 1.5 m over it", 2000, "  slab S20 within A/1+(-3000,-1650) .. B/1+(3000,0)\n", [(-3.15, -1.8, 2.8, 12.3, 1.65, 0.2)]),
    ("a house 10 m away", 5000, "site neighbour south gap 1850 size 200000x5000 height 9000\n", [(-100, -15.15, 0, 200, 5, 9)]),
]


def run(args, folder, text=None):
    r = subprocess.run([str(a) for a in args], cwd=folder, env=ENV, input=text, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"{args[0]}: {(r.stderr or r.stdout)[-400:]}")
    return r.stdout


def scene(wide, more, folder):
    w, a = wide / 1000, (6.0 - wide / 1000) / 2
    boxes = [(-0.3, -0.3, 0, 0.3, 5.6, 2.8), (6, -0.3, 0, 0.3, 5.6, 2.8), (0, 5, 0, 6, 0.3, 2.8),
             (-0.3, -0.3, 2.8, 6.6, 5.6, 0.2), (-0.3, -0.3, -0.2, 6.6, 5.6, 0.2),
             (0, -0.3, 0, a, 0.3, 2.8), (a + w, -0.3, 0, a, 0.3, 2.8), (a, -0.3, 0, w, 0.3, 0.9), (a, -0.3, 2.4, w, 0.3, 0.4)]
    out = [f"void plastic {k} 0 0 5 {v} {v} {v} 0 0\n" for k, v in BACK.items()]
    for i, (x, y, z, dx, dy, dz) in enumerate(boxes + more):
        out.append(box(KINDS[i] if i < len(KINDS) else "house", i, x, y, z, dx, dy, dz))
    out.append(run(["gensky", 12, 21, 12, "-c", "-B", 1], folder))
    out.append("skyfunc glow sky 0 0 4 1 1 1 0\nsky source up 0 0 4 0 0 1 180\nground ring earth 0 0 8 3 2.5 -0.21 0 0 1 0 300\n")
    (folder / "room.rad").write_text("".join(out))
    with open(folder / "room.oct", "wb") as f:
        subprocess.run(["oconv", "room.rad"], cwd=folder, env=ENV, stdout=f, check=True, stderr=subprocess.DEVNULL)


KINDS = ["wall", "wall", "wall", "ceiling", "floor", "wall", "wall", "wall", "wall"]


def box(kind, i, x, y, z, dx, dy, dz):
    v = [(x + dx * (k & 1), y + dy * (k >> 1 & 1), z + dz * (k >> 2 & 1)) for k in range(8)]
    faces = [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)]
    return "".join(f"{kind} polygon b{i}.{n} 0 0 12 " + " ".join(f"{c:.6g}" for k in f for c in v[k]) + "\n" for n, f in enumerate(faces))


def main():
    if "--black" in sys.argv:  # nothing in the room throws light back
        BACK.update(ceiling=0, wall=0, floor=0)
    print(f"{'6 x 5 x 2.8 m':24} {'bimowl':>7} {'Radiance':>9}   places apart (percent of the light outside)")
    for name, wide, more, boxes in CASES:
        with tempfile.TemporaryDirectory() as t:
            folder = pathlib.Path(t)
            (folder / "main.bimowl").write_text((MODEL + (DARK if not BACK["wall"] else "")).format(wide=wide, more=more))
            ours = json.loads(run([BIMOWL, "light", ".", "--day", "--json"], folder))["rooms"][0]["points"][::EACH]
            scene(wide, boxes, folder)
            seats = "".join(f"{(a - 150) / 1000} {(b - 150) / 1000} {TABLE} 0 0 1\n" for a, b, _ in ours)
            ways = ["-ab", 4, "-ad", 3000, "-as", 1000, "-aa", 0.07, "-ar", 300, "-lw", 1e-5, "-n", os.cpu_count() or 1]
            lines = run(["rtrace", "-h", "-I+", *ways, "room.oct"], folder, seats).splitlines()
        theirs = [100 * GLASS * float(x.split()[1]) for x in lines if x.strip()]
        off = [abs(a[2] - b) for a, b in zip(ours, theirs)]
        mean = [sum(v) / len(v) for v in ([p[2] for p in ours], theirs, off)]
        print(f"{name:24} {mean[0]:7.2f} {mean[1]:9.2f}   {mean[2]:.3f} on the mean, {max(off):.3f} at most (of {max(theirs):.1f})")


if __name__ == "__main__":
    main()
