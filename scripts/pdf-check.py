#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""PDF sheets read by pdfium, the engine of Chrome, in a process of their own.

For each model: as many pages as sheets, each as large as its paper, every text of the drawing in
it, nothing left out, the scale bar of a coloured sheet as long as its scale says, the same bytes
twice. Usage: pdf-check.py <model> …
"""
import html
import os
import re
import subprocess
import sys
import tempfile

BIMOWL = os.environ.get("BIMOWL", "target/release/bimowl")
PT = 72 / 25.4


def draw(*args):
    done = subprocess.run([BIMOWL, "draw", *args], capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(f"draw {' '.join(args)}: {done.stdout}{done.stderr}")
    return done.stdout


def squeezed(s):
    return re.sub(r"\s+", "", s)


def compare(name, page, svg):
    out = []
    w, h = (float(re.search(rf'{k}="([\d.]+)mm"', svg)[1]) * PT for k in ("width", "height"))
    if abs(page.get_width() - w) > 0.1 or abs(page.get_height() - h) > 0.1:
        out.append(f"{name}: page {page.get_size()}, paper {w:.1f} x {h:.1f}")
    have = squeezed(page.get_textpage().get_text_range())
    texts = [html.unescape(t) for t in re.findall(r"<text[^>]*>([^<]+)</text>", svg)]
    # letters put together from two are read apart; the tests of the crate look after them
    plain = [t for t in texts if not re.search("[ğĞİşŞı]", t)]
    lost = [t for t in plain if squeezed(t) not in have]
    if lost:
        out.append(f"{name}: {len(lost)} texts missing: {lost[:3]}")
    # coloured sheets: a bar of so many metres at 1:n
    bar = [re.fullmatch(r"(\d+) m", t) for t in texts]
    scale = [re.match(r"1:(\d+) \(", t) for t in texts]
    bar, scale = next(filter(None, bar), None), next(filter(None, scale), None)
    if bar and scale:
        want = float(bar[1]) * 1000 / float(scale[1]) * PT
        # two halves side by side; the bounds of a line are wider than the line, by the same
        flat = [o.get_bounds() for o in page.get_objects(max_depth=1)]
        flat = [(l, b) for l, b, r, t in flat if t - b < 6]
        if not any(abs(m - l - want / 2) < 0.05 and b == c for l, b in flat for m, c in flat):
            out.append(f"{name}: no bar of {want / PT:.1f} mm")
    return out


def check(model):
    import pypdfium2

    found = []
    with tempfile.TemporaryDirectory() as d:
        os.mkdir(f"{d}/s")
        said = draw(model, "--all", "-o", f"{d}/s")
        files = re.findall(r"^wrote (\S+?):", said, re.M)
        # the cover is written last, when all are known, and lies on top
        files.sort(key=lambda f: 0 if re.search(r"-cover(-\d+)?\.svg$", f) else 1)
        jobs = [(files, ["--all"])]
        plans = [f for f in files if re.search(r">1\d\d</text></g>", open(f).read())]
        level = re.search(r"-(\w+)\.svg", plans[0])[1]
        draw(model, "--level", level, "--colour", "warm", "-o", f"{d}/s/c.svg")
        jobs.append(([f"{d}/s/c.svg"], ["--level", level, "--colour", "warm"]))
        pages = 0
        for svgs, args in jobs:
            told = draw(model, *args, "-o", f"{d}/a.pdf")
            draw(model, *args, "-o", f"{d}/b.pdf")
            a, b = (open(f"{d}/{x}.pdf", "rb").read() for x in "ab")
            if a != b:
                found.append(f"{model}: two runs differ")
            if "left out" in told:
                found.append(f"{model}: {told.strip()}")
            pdf = pypdfium2.PdfDocument(a)
            if len(pdf) != len(svgs):
                found.append(f"{model}: {len(pdf)} pages for {len(svgs)} sheets")
            for i, f in enumerate(svgs[: len(pdf)]):
                found += compare(os.path.basename(f), pdf[i], open(f).read())
            pages += len(pdf)
    return model, pages, found


def main():
    results = [check(m) for m in sys.argv[1:]]
    bad = 0
    for model, pages, found in results:
        print(f"{model}: {pages} pages: ok" if not found else "\n".join(found))
        bad += bool(found)
    raise SystemExit(1 if bad else 0)


main()
