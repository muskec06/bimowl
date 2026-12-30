#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Writes the files of lamps in tests/fixtures/lamps from formulas: no maker's file is in this repository (D-259)."""
import math
import pathlib

OUT = pathlib.Path(__file__).resolve().parent.parent / "tests/fixtures/lamps/lamps"
NOTE = "Of a formula, SPDX-License-Identifier: AGPL-3.0-or-later, (C) 2026 Mustafa Keceli"


def rows(values, places):
    words = [f"{v:.{places}f}" for v in values]
    return "\n".join(" ".join(words[k:k + 10]) for k in range(0, len(words), 10))


def spot():
    """600 lm by cos^14, half as bright 18 degrees off its middle; round, 90 mm."""
    up = [2.5 * k for k in range(37)]
    top = 600 * 15 / (2 * math.pi)
    candela = [top * max(math.cos(math.radians(g)), 0) ** 14 for g in up]
    return (f"IESNA:LM-63-2002\n[TEST] none\n[MANUFAC] bimowl\n[LUMINAIRE] Narrow spot\n[OTHER] {NOTE}\nTILT=NONE\n"
            f"1 -1 1 {len(up)} 1 1 2 -0.09 -0.09 0\n1 1 6.5\n{rows(up, 1)}\n0\n{rows(candela, 2)}\n")


def ldt(name, lumens, watts, size, light):
    """`light(c, g)`, c from across the lamp, scaled to its lumens; the same in all four quarters."""
    around, up = [15 * k for k in range(24)], [5 * k for k in range(37)]
    steps = 1800
    total = 0
    for c in range(0, 360, 5):
        for k in range(steps):
            g = 180 * (k + 0.5) / steps
            total += light(c, g) * math.sin(math.radians(g)) * math.radians(180 / steps) * math.radians(5)
    head = [f"bimowl, {NOTE}"[:78], 2, 4, 24, 15, 37, 5, "none", name, "none", "none", "2026",
            size[0], size[1], 60, size[0] - 20, size[1] - 20, 0, 0, 0, 0, 100, 100, 1, 0,
            1, -1, "LED", lumens, 4000, 80, watts] + [1] * 10
    values = [f"{light(c, g) / total * 1000:.2f}" for c in around[:7] for g in up]
    return "\r\n".join(str(v) for v in head + around + up + values) + "\r\n"


def down(g):
    return max(math.cos(math.radians(g)), 0) if g < 90 else 0


def panel(_, g):
    return down(g)


def wings(c, g):
    """Little straight down, most 40 degrees to both sides across the lamp."""
    side = abs(math.cos(math.radians(c)))
    return down(g) * (1 + 3 * side * math.sin(math.radians(2 * g)) ** 2) if g < 90 else 0


for file, text in [("spot.ies", spot()),
                   ("panel.ldt", ldt("Even panel", 3600, 30, (600, 600), panel)),
                   ("line.ldt", ldt("Wide line", 4000, 32, (1200, 80), wings))]:
    (OUT / file).write_text(text, newline="")
