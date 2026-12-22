# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Runs inside Blender for its Python: fetch.py -- <list> ; one `<sha256> <url> <file>` a line.

A file appears under its name only once its checksum is right."""
import hashlib
import os
import sys
import urllib.request

failed = 0
for line in open(sys.argv[sys.argv.index("--") + 1], encoding="utf-8"):
    sha256, url, path = line.rstrip("\n").split(" ", 2)
    try:
        ask = urllib.request.Request(url, headers={"User-Agent": "bimowl"})
        with urllib.request.urlopen(ask, timeout=300) as answer:
            data = answer.read()
        if hashlib.sha256(data).hexdigest() != sha256:
            raise ValueError("the checksum is not the listed one")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path + ".part", "wb") as f:
            f.write(data)
        os.replace(path + ".part", path)
    except (OSError, ValueError) as e:
        failed += 1
        print(f"Error: {url}: {e}")
sys.exit(1 if failed else 0)
