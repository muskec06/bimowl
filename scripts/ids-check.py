# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Check the IFC of every given example against an IDS file with IfcTester (D-034).

Usage: python3 scripts/ids-check.py [--expect-fail] <file.ids> <example-dir>...

Builds each example with target/release/bimowl (or $BIMOWL) into a temporary directory, validates it
with IfcTester (LGPL, out of process) and prints one line per example and specification.
Exit 0 when every example passes (or, with --expect-fail, when every example fails at
least one specification); 1 otherwise.
"""
import os
import subprocess
import sys
import tempfile

from ifctester import ids
import ifcopenshell

BIMOWL = os.environ.get(
    "BIMOWL", os.path.join(os.path.dirname(__file__), "..", "target", "release", "bimowl")
)


def check(spec_file, example, tmp):
    name = os.path.basename(example.rstrip("/"))
    out = os.path.join(tmp, name + ".ifc")
    subprocess.run([BIMOWL, "build", example, "-o", out], check=True, capture_output=True)
    rules = ids.open(spec_file)
    rules.validate(ifcopenshell.open(out))
    failed = 0
    for s in rules.specifications:
        n, bad = len(s.applicable_entities), len(s.failed_entities)
        failed += not s.status
        state = "pass" if s.status else "FAIL"
        print(f"{name}: {state} {s.name} ({n - bad}/{n} entities)")
    return failed


def main(args):
    expect_fail = "--expect-fail" in args
    args = [a for a in args if a != "--expect-fail"]
    if len(args) < 2:
        print(__doc__.strip().splitlines()[2])
        return 2
    spec_file, examples = args[0], args[1:]
    bad = []
    with tempfile.TemporaryDirectory() as tmp:
        for ex in examples:
            failed = check(spec_file, ex, tmp)
            if bool(failed) != expect_fail:
                bad.append(ex)
    want = "fail" if expect_fail else "pass"
    if bad:
        print(f"ids: {os.path.basename(spec_file)} did not {want} on {', '.join(bad)}")
        return 1
    print(f"ids: {os.path.basename(spec_file)} {want}ed as expected on {len(examples)} examples")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
