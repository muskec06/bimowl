#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
# Puts the web page together in target/site: the page, bimowl.wasm and the examples. Any static
# server shows it: python3 -m http.server -d target/site
# WASM=<file> takes a bimowl.wasm that is there already.
set -euo pipefail
cd "$(dirname "$0")/.."
[ -n "${WASM:-}" ] || cargo build --quiet --profile web --target wasm32-wasip1 -p bimowl-cli
rm -rf target/site
mkdir -p target/site
cp web/* target/site/
cp "${WASM:-target/wasm32-wasip1/web/bimowl.wasm}" target/site/bimowl.wasm
cp LICENSE target/site/LICENSE.txt
# the link to the source leads to what the page was built from (AGPL, section 13)
sed -i "s#/tree/COMMIT#/tree/${GITHUB_SHA:-$(git rev-parse HEAD)}#" target/site/index.html
cp -r examples target/site/
python3 - <<'PY'
import json, pathlib
root = pathlib.Path("target/site")
shared = [str(f.relative_to(root)) for f in sorted((root / "examples").glob("*.prices"))]
models = {
    d.name: [str(f.relative_to(root)) for f in sorted(d.rglob("*")) if f.is_file()] + shared
    for d in sorted((root / "examples").iterdir())
    if d.is_dir()
}
(root / "examples.json").write_text(json.dumps(models))
PY
echo "site: target/site, $(du -sb target/site | cut -f1) bytes"
