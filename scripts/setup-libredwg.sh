#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
# LibreDWG (GPL-3.0-or-later) for scripts/dwg-check.py (D-091): the pinned version, checked
# against its checksum and built into ~/.cache/bimowl/libredwg. For this container and CI only;
# bimowl neither contains nor links it.
set -euo pipefail
version=0.14
sha256=62ebb73b984f865960f20ed26619ea5f8789d5e3fd088fa40a2598384da81275
dir="${XDG_CACHE_HOME:-$HOME/.cache}/bimowl"
if [ "$(cat "$dir/libredwg/version" 2>/dev/null)" = "$version" ]; then
  echo "libredwg: $version is there"; exit 0
fi
mkdir -p "$dir"
tmp=$(mktemp -d "$dir/tmp.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
curl -fsSL --retry 3 -o "$tmp/src.tar.xz" \
  "https://github.com/LibreDWG/libredwg/releases/download/$version/libredwg-$version.tar.xz"
echo "$sha256  $tmp/src.tar.xz" | sha256sum -c --quiet
mkdir "$tmp/src" "$tmp/bin"
tar -xJf "$tmp/src.tar.xz" -C "$tmp/src" --strip-components=1
(
  cd "$tmp/src"
  ./configure --disable-bindings --disable-shared --disable-dependency-tracking CFLAGS="-O1 -w"
  make -j"$(nproc)" -C src
  make -j"$(nproc)" -C programs dxf2dwg dwg2dxf
) >/tmp/bimowl-libredwg.log 2>&1 || { tail -5 /tmp/bimowl-libredwg.log; exit 1; }
cp "$tmp/src/programs/dxf2dwg" "$tmp/src/programs/dwg2dxf" "$tmp/bin/"
echo "$version" >"$tmp/bin/version"
rm -rf "$dir/libredwg"
mv "$tmp/bin" "$dir/libredwg"
echo "libredwg: $version built into $dir/libredwg"
