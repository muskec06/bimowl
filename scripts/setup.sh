#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
# Start of every session: make sure the Rust toolchain is there and the workspace builds.
set -o pipefail
cd "$(dirname "$0")/.."
if ! command -v cargo >/dev/null 2>&1; then
  [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
fi
if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --component rustfmt --component clippy >/tmp/bimowl-rustup.log 2>&1 \
    || { tail -5 /tmp/bimowl-rustup.log; echo "setup: could not install Rust"; exit 1; }
  . "$HOME/.cargo/env"
fi
# CI takes the latest stable: an older clippy here misses warnings that turn main red
command -v rustup >/dev/null 2>&1 \
  && { timeout 120 rustup update stable --no-self-update >/tmp/bimowl-rustup.log 2>&1 \
    || echo "setup: Rust not updated (CI may see newer warnings)"; }
# for bimowl.wasm (D-128); optional here, the CI job ifc-validate always builds it
command -v rustup >/dev/null 2>&1 && { rustup target add wasm32-wasip1 >/tmp/bimowl-rustup.log 2>&1 \
  || echo "setup: target wasm32-wasip1 not installed (check.sh will skip the wasm check)"; }
cargo build --workspace --quiet 2>/tmp/bimowl-build.log || { tail -20 /tmp/bimowl-build.log; exit 1; }
# IFC validation oracle; optional here, the CI job ifc-validate always runs it
python3 -c "import ifcopenshell" 2>/dev/null \
  || pip install -q -r scripts/requirements-ci.txt >/tmp/bimowl-pip.log 2>&1 \
  || echo "setup: ifcopenshell not installed (check.sh will skip IFC validation)"
# glTF validator (Apache-2.0, D-062); optional here too
[ -d target/node/node_modules/gltf-validator ] \
  || npm install --silent --no-audit --no-fund --ignore-scripts --prefix target/node gltf-validator@2.0.0-dev.3.10 >/tmp/bimowl-npm.log 2>&1 \
  || echo "setup: gltf-validator not installed (check.sh will skip the GLB check)"
echo "setup: ok ($(rustc --version | cut -d' ' -f1-2))"
