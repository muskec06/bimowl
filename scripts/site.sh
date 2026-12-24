#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
# Puts the web pages together in target/site: the editor, bimowl.wasm, the examples and the gallery with the
# pictures that are in target/pictures (scripts/gallery.py). Any static
# server shows it: python3 -m http.server -d target/site
# WASM=<file> takes a bimowl.wasm that is there already.
set -euo pipefail
cd "$(dirname "$0")/.."
[ -n "${WASM:-}" ] || cargo build --quiet --profile web --target wasm32-wasip1 -p bimowl-cli
rm -rf target/site
mkdir -p target/site
cp web/* target/site/
rm target/site/docs.html # scripts/docs.py fills it
cp "${WASM:-target/wasm32-wasip1/web/bimowl.wasm}" target/site/bimowl.wasm
cp LICENSE target/site/LICENSE.txt
cp -r examples target/site/
[ -n "${BIMOWL:-}" ] || cargo build --quiet --release -p bimowl-cli
python3 scripts/gallery.py page
python3 scripts/docs.py
# the link to the source leads to what the page was built from (AGPL, section 13)
sed -i "s#/tree/COMMIT#/tree/${GITHUB_SHA:-$(git rev-parse HEAD)}#" target/site/*.html
echo "site: target/site, $(du -sb target/site | cut -f1) bytes"
