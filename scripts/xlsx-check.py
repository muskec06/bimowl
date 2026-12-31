#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Read bimowl's XLSX budget back with openpyxl (an independent reader, D-029).

  xlsx-check.py <prices> <example dir>...

For each example: write the XLSX, open it, and compare the Budget total (cached value of the
SUM formula, and the sum of the amount cells) with `bimowl cost --json`, and the Takeoff row
count with the element count, and the parts of terraces with `bimowl qto --by element`. One line per example; exit 1 on any failure.
"""
import json
import os
import subprocess
import sys
import tempfile
import warnings

import openpyxl

BIMOWL = os.environ.get("BIMOWL", "target/release/bimowl")


def check(prices, d, tmp):
    name = os.path.basename(os.path.normpath(d))
    out = os.path.join(tmp, name + ".xlsx")
    run = subprocess.run([BIMOWL, "cost", d, "--prices", prices, "--json", "--xlsx", out],
                         check=True, capture_output=True, text=True)
    want = json.loads(run.stdout)
    with warnings.catch_warnings():
        warnings.simplefilter("error")  # any reader complaint is a failure
        wb = openpyxl.load_workbook(out, data_only=True)
        formulas = openpyxl.load_workbook(out)
    errs = []
    if wb.sheetnames != ["Budget", "Takeoff"]:
        errs.append(f"sheets {wb.sheetnames}")
    b = wb["Budget"]
    total = b.cell(b.max_row, 6).value
    amounts = sum(b.cell(r, 6).value for r in range(2, b.max_row))
    expected = float(want["total"])
    if abs(total - expected) > 0.005 or abs(amounts - expected) > 0.005:
        errs.append(f"total {total} / sum {amounts:.2f} vs {want['total']}")
    f = formulas["Budget"].cell(b.max_row, 6).value
    if f != f"=SUM(F2:F{b.max_row - 1})":
        errs.append(f"total formula {f}")
    stats = json.loads(subprocess.run([BIMOWL, "stats", d, "--json"], check=True,
                                      capture_output=True, text=True).stdout)
    kinds = [r[1] for r in wb["Takeoff"].iter_rows(min_row=2, values_only=True)]
    # pipes to radiators and taps, ducts, cables and lamps are no elements of the model (D-225)
    pipes = json.loads(subprocess.run([BIMOWL, "qto", d, "--by", "element", "--json"], check=True,
                                      capture_output=True, text=True).stdout)["rows"]
    pipes = sum(r.get("type", "").startswith(("heating-", "cold-", "hot-", "waste-", "floor-16", "extract-")) or r["id"].split("/")[1] in ("cable", "lamp") for r in pipes)
    # layers and finishes come after the elements, then what is on the plot
    rows = sum(not k.startswith(("layer on ", "terrace ")) for k in kinds)
    taken = json.loads(subprocess.run([BIMOWL, "qto", d, "--by", "element", "--json"], check=True,
                                      capture_output=True, text=True).stdout).get("site", [])
    head, *body = wb["Takeoff"].iter_rows(values_only=True)
    plot = [{"id": r[0], "kind": r[1].removeprefix("terrace "),
             "q": {h: v for h, v in zip(head[5:], r[5:]) if v is not None}}
            for r in body if r[1].startswith("terrace ")]
    if plot != taken:
        errs.append(f"{len(plot)} parts of terraces differ from the {len(taken)} of qto")
    if rows != stats["elements"] + pipes:
        errs.append(f"takeoff rows {rows} vs {stats['elements']} elements and {pipes} pipes, cables and lamps")
    for e in errs:
        print(f"{name}: error {e}")
    if not errs:
        print(f"{name}: ok (total {want['currency']} {want['total']}, {rows} takeoff rows, {len(taken)} of terraces)")
    return not errs


def main(args):
    if len(args) < 2:
        print(__doc__)
        return 2
    with tempfile.TemporaryDirectory() as tmp:
        results = [check(args[0], d, tmp) for d in args[1:]]
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
