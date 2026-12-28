#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
# Packs bimowl for the system it runs on: target/dist/bimowl-<version>-<system>.tar.gz (.zip on Windows), its
# .sha256, and outputs-<system>.txt: a sum for each file the packed program makes of each example. The sums are the same
# on every system (D-011, D-129); `scripts/package.sh compare <dir>` says so.
set -euo pipefail
cd "$(dirname "$0")/.."
sum() { if command -v sha256sum >/dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }

if [ "${1:-}" = compare ]; then
  first=""
  for f in "$2"/outputs-*.txt; do
    [ -n "$first" ] || { first=$f; continue; }
    diff "$first" "$f" >/tmp/bimowl-outputs.diff || { echo "outputs differ: $first $f"; head -8 /tmp/bimowl-outputs.diff; exit 1; }
    echo "same outputs: $(basename "$first") $(basename "$f"), $(wc -l <"$f" | tr -d ' ') files"
  done
  exit 0
fi

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
BIMOWL_COMMIT=${GITHUB_SHA:-$(git rev-parse HEAD)}
export BIMOWL_COMMIT
build() { rustup target add "$1" >/dev/null 2>&1; cargo build --quiet --locked --release -p bimowl-cli --target "$1"; }
exe=bimowl
case "$(uname -s)" in
  Linux) # static: runs on any Linux of this processor
    system=linux-x86_64
    build x86_64-unknown-linux-musl
    from=target/x86_64-unknown-linux-musl/release/bimowl ;;
  Darwin) # one file for both processors
    system=macos-universal
    build aarch64-apple-darwin
    build x86_64-apple-darwin
    mkdir -p target/dist
    from=target/dist/bimowl
    lipo -create -output $from target/{aarch64,x86_64}-apple-darwin/release/bimowl ;;
  MINGW* | MSYS*)
    system=windows-x86_64
    exe=bimowl.exe
    export RUSTFLAGS="-C target-feature=+crt-static"
    build x86_64-pc-windows-msvc
    from=target/x86_64-pc-windows-msvc/release/bimowl.exe ;;
  *) echo "no package for $(uname -s)"; exit 1 ;;
esac

name=bimowl-$version-$system
dist=target/dist
rm -rf "${dist:?}/$name"
mkdir -p "$dist/$name"
cp "$from" "$dist/$name/$exe"
cp LICENSE NOTICE.md README.md CHANGELOG.md docs/THIRD-PARTY.md "$dist/$name/"
# the notices of what the compiler puts into every program
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$dist/$name/"
cp -r examples "$dist/$name/"

(
  cd "$dist/$name"
  ./$exe --version
  for d in examples/*/; do
    e=$(basename "$d")
    ./$exe check "$d" >/dev/null || { echo "$e: check fails"; exit 1; }
    ./$exe test "$d" >/dev/null || { echo "$e: misses its brief"; exit 1; }
    mkdir -p "../out/$e"
    ./$exe build "$d" -o "../out/$e/model.ifc" --glb "../out/$e/model.glb" >/dev/null
    ./$exe qto "$d" --by element >"../out/$e/qto.txt"
    ./$exe draw "$d" --all --dxf -o "../out/$e/draw" >/dev/null
    ./$exe draw "$d" --all --png --width 800 -o "../out/$e/draw" >/dev/null
  done
  cd ../out && find . -type f | LC_ALL=C sort | while read -r f; do sum "$f" | sed 's/ \*/  /'; done >"../outputs-$system.txt"
)
rm -rf "${dist:?}/out"
cd "$dist"
case $system in
  windows*) file=$name.zip; rm -f "$file"; 7z a -bso0 -mx=9 "$file" "$name" ;;
  *) file=$name.tar.gz; tar -czf "$file" "$name" ;;
esac
sum "$file" | sed 's/ \*/  /' >"$file.sha256"
rm -rf "./$name" ./bimowl
echo "package: $file, $(wc -c <"$file" | tr -d ' ') bytes, $(wc -l <"outputs-$system.txt" | tr -d ' ') outputs"
