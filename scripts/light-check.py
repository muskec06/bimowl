#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""The same room in bimowl and in Radiance (Lawrence Berkeley National Laboratory, a BSD kind of licence): lux from
place to place and the most a seat dazzles. Radiance is a tool beside, no part of bimowl; not run by check.sh.

  pip download --no-deps pyradiance && unzip pyradiance-*.whl -d radiance     # its programs are in there
  RADIANCE=radiance/pyradiance python3 scripts/light-check.py [--fine]
"""
import json
import math
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
LAMPS = ROOT / "tests/fixtures/lamps/lamps"
BIMOWL = str(ROOT / os.environ.get("BIMOWL", "target/release/bimowl"))
RADIANCE = pathlib.Path(os.environ.get("RADIANCE", "radiance/pyradiance")).resolve()
ENV = dict(os.environ, PATH=f"{RADIANCE / 'bin'}:{os.environ['PATH']}", RAYPATH=f".:{RADIANCE / 'lib'}")
# inside: 8 x 5 m, 2.8 m high; its south-west corner is at 100, 100
LONG, WIDE, HIGH, TABLE = 8.0, 5.0, 2.8, 0.75
KEPT = 0.8
LUMENS = 179  # of one watt in Radiance
BACK = {"ceiling": 0.7, "wall": 0.5, "floor": 0.2}
MODEL = """building "Room"
grid x A B at 0 8200
grid y 1 2 at 0 5200
level L00 at 0
level RF at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type lamp SPOT file "{lamps}/spot.ies"
type lamp PANEL file "{lamps}/panel.ldt"
type lamp LINE file "{lamps}/line.ldt"
override L00
  slab S20 within A/1 .. B/2
  wall W20 loop A/1 .. B/2 as w
  space office within A/1 .. B/2 as desks
override RF
  slab S20 within A/1 .. B/2
points desks: {lamp} x{count}
"""
CASES = [("PANEL", 3, 2), ("LINE", 3, 2), ("SPOT", 5, 3)]


def run(args, folder, text=None):
    r = subprocess.run([str(a) for a in args], cwd=folder, env=ENV, input=text, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"{args[0]}: {r.stderr[-400:]}")
    return r.stdout


def ies_of(name):
    """The file as IES without its height; an LDT here has all four quarters the same, C0 across the lamp."""
    if name == "SPOT":
        return (LAMPS / "spot.ies").read_text()
    v = (LAMPS / f"{name.lower()}.ldt").read_text().splitlines()
    around, up, long, wide, lumens = int(v[3]), int(v[5]), float(v[15]), float(v[16]), float(v[28])
    at = 42 + around
    ups = v[at:at + up]
    values = [float(x) * lumens / 1000 for x in v[at + up:]]
    rows = [values[k * up:(k + 1) * up] for k in range(around // 4 + 1)]
    # 0 degrees lies along the lamp there
    turned = "\n".join(" ".join(f"{x:.3f}" for x in r) for r in reversed(rows))
    c = " ".join(str(k * 360 // around) for k in range(len(rows)))
    size = f"{wide / 1000} {long / 1000} 0"
    return (f"IESNA:LM-63-2002\n[TEST] none\n[MANUFAC] bimowl\nTILT=NONE\n1 -1 1 {up} {len(rows)} 1 2 {size}\n1 1 1\n"
            + "\n".join(ups) + f"\n{c}\n{turned}\n")


def scene(name, across, deep, folder):
    (folder / f"{name}.ies").write_text(ies_of(name))
    run(["ies2rad", "-dm", "-o", name, f"{name}.ies"], folder)
    x, y, z = LONG, WIDE, HIGH
    faces = {"floor": [(0, 0, 0), (x, 0, 0), (x, y, 0), (0, y, 0)], "ceiling": [(0, 0, z), (0, y, z), (x, y, z), (x, 0, z)]}
    walls = [[(0, 0), (x, 0)], [(x, 0), (x, y)], [(x, y), (0, y)], [(0, y), (0, 0)]]
    out = [f"void plastic {k} 0 0 5 {v} {v} {v} 0 0\n" for k, v in BACK.items()]
    for k, ring in faces.items():
        out.append(f"{k} polygon {k}1 0 0 12 " + " ".join(str(c) for q in ring for c in q) + "\n")
    for i, (a, b) in enumerate(walls):
        ring = [(*a, 0), (*a, z), (*b, z), (*b, 0)]
        out.append(f"wall polygon wall{i} 0 0 12 " + " ".join(str(c) for q in ring for c in q) + "\n")
    # length along the room
    for i in range(across):
        for k in range(deep):
            at = [(i + 0.5) * x / across, (k + 0.5) * y / deep, z - 0.002]
            out.append(run(["xform", "-t", *at, f"{name}.rad"], folder))
    (folder / "room.rad").write_text("".join(out))
    with open(folder / "room.oct", "wb") as f:
        subprocess.run(["oconv", "room.rad"], cwd=folder, env=ENV, stdout=f, check=True, stderr=subprocess.DEVNULL)


def lux(points, folder, fine):
    seats = "".join(f"{(a - 100) / 1000} {(b - 100) / 1000} {TABLE} 0 0 1\n" for a, b, _ in points)
    ways = ["-ab", 6, "-ad", 2048, "-as", 512, "-aa", 0.1, "-ar", 64] if fine else ["-ab", 5, "-ad", 1024, "-as", 256, "-aa", 0.15, "-ar", 32]
    out = run(["rtrace", "-h", "-I+", "-ds", 0.15, "-n", os.cpu_count() or 1, "-dt", 0, "-dc", 1, *ways, "room.oct"], folder, seats)
    return [LUMENS * KEPT * float(line.split()[1]) for line in out.splitlines() if line.strip()]


def main():
    fine = "--fine" in sys.argv
    print(f"{'8 x 5 x 2.8 m':22} {'mean lux':>16} {'least by mean':>16}   places apart")
    for name, across, deep in CASES:
        with tempfile.TemporaryDirectory() as t:
            folder = pathlib.Path(t)
            (folder / "main.bimowl").write_text(MODEL.format(lamps=LAMPS, lamp=name, count=across * deep))
            ours = json.loads(run([BIMOWL, "light", ".", "--points", "--json"], folder))["rooms"][0]
            scene(name, across, deep, folder)
            theirs = lux(ours["points"], folder, fine)
        mine = [p[2] for p in ours["points"]]
        mean = sum(theirs) / len(theirs)
        off = sorted(abs(a - b) / mean for a, b in zip(mine, theirs))
        print(f"{name + f' x{across * deep}':22} {ours['mean']:7.0f} {mean:7.0f} {ours['even']:8.2f} {min(theirs) / mean:7.2f}   "
              f"{100 * math.fsum(off) / len(off):.1f} % on the mean, {100 * off[-1]:.1f} % at most")


if __name__ == "__main__":
    main()
