#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
# Blender for `bimowl render` (D-017, D-066): the pinned version, checked against its checksum,
# into ~/.cache/bimowl/blender, where bimowl looks for it. For this container and CI only.
set -euo pipefail
version=4.5.9
sha256=dcdc3eca6c9825bb35a8033b689c053f3cb5a9b0cd2a61b2eac2a49436b4ad3d
dir="${XDG_CACHE_HOME:-$HOME/.cache}/bimowl"
if [ -x "$dir/blender/blender" ] && [ "$(cat "$dir/blender/.bimowl-version" 2>/dev/null)" = "$version" ]; then
  echo "blender: $version is there"; exit 0
fi
mkdir -p "$dir"
tmp=$(mktemp -d "$dir/tmp.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
# the project's own server turns builders away at times; its mirrors have the same file, and the checksum says so
got=
for from in https://download.blender.org https://mirror.clarkson.edu/blender https://ftp.nluug.nl/pub/graphics/blender; do
  if curl -fsSL --retry 3 -o "$tmp/blender.tar.xz" \
      "$from/release/Blender${version%.*}/blender-$version-linux-x64.tar.xz" \
    && echo "$sha256  $tmp/blender.tar.xz" | sha256sum -c --quiet; then
    got=1; break
  fi
  echo "blender: not from $from" >&2
done
[ -n "$got" ] || exit 1
mkdir "$tmp/blender"
tar -xJf "$tmp/blender.tar.xz" -C "$tmp/blender" --strip-components=1
echo "$version" >"$tmp/blender/.bimowl-version"
rm -rf "$dir/blender"
mv "$tmp/blender" "$dir/blender"
echo "blender: $version installed in $dir/blender"
