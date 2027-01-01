#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
# fmt + clippy + tests + licence headers. Prints summaries only; details go to /tmp.
set -o pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check >/tmp/bimowl-fmt.log 2>&1 \
  || { head -20 /tmp/bimowl-fmt.log; echo "fmt: run cargo fmt --all"; exit 1; }

cargo clippy --workspace --all-targets --quiet -- -D warnings >/tmp/bimowl-clippy.log 2>&1 \
  || { grep -A10 -E "^(error|warning)" /tmp/bimowl-clippy.log | head -40; echo "clippy: failed"; exit 1; }

cargo test --workspace --quiet >/tmp/bimowl-test.log 2>&1; t=$?
grep -aE "^test result" /tmp/bimowl-test.log \
  | awk '{p+=$4; f+=$6} END {printf "tests: %d passed, %d failed\n", p, f}'
[ $t -ne 0 ] && { grep -a -B2 -A12 -E "FAILED|panicked|^error" /tmp/bimowl-test.log | head -40; exit 1; }

# README numbers come from bimowl stats (CLAUDE.md "Honest claims only")
readme() { python3 scripts/readme-numbers.py --check || return 1; }

# as the CI step "every example is clash-free"
clash() {
  local d bad=0
  for d in examples/*/; do
    "$BIMOWL" clash "$d" >/tmp/bimowl-clash.log 2>&1 || { grep C00 /tmp/bimowl-clash.log | head -5; bad=1; }
  done
  return $bad
}

# as the CI step "every example meets its brief"
briefs() {
  local d bad=0
  for d in examples/*/; do
    "$BIMOWL" test "$d" >/tmp/bimowl-brief.log 2>&1 || { grep T00 /tmp/bimowl-brief.log | head -5; bad=1; }
  done
  return $bad
}

# recorded agent runs replay and pass, README table (docs/EVALS.md)
evals() {
  python3 scripts/eval.py --readme-check >/tmp/bimowl-evals.log 2>&1 \
    || { grep -E "otherwise|^eval" /tmp/bimowl-evals.log | head -8; return 1; }
}

# IFC validation with IfcOpenShell (CI job ifc-validate is the oracle, D-007)
ifc() {
  python3 scripts/ifc-validate.py examples/house examples/residential-6 examples/podium-tower examples/courtyard examples/round-tower examples/school examples/bend examples/villa examples/timber-house examples/office tests/fixtures/catalogue tests/fixtures/ramp tests/fixtures/round tests/fixtures/raking tests/fixtures/roofs tests/fixtures/drains tests/fixtures/dormers tests/fixtures/skylights tests/fixtures/winding tests/fixtures/eased tests/fixtures/wing tests/fixtures/runs tests/fixtures/split tests/fixtures/leaning tests/fixtures/hall tests/fixtures/footings tests/fixtures/halfcellar tests/fixtures/slope tests/fixtures/flat tests/fixtures/refit tests/fixtures/stops tests/fixtures/supply >/tmp/bimowl-ifc.log 2>&1 \
    || { grep error /tmp/bimowl-ifc.log | head -10; return 1; }
  python3 scripts/ifc-validate.py --detail high examples/house >>/tmp/bimowl-ifc.log 2>&1 \
    || { grep error /tmp/bimowl-ifc.log | head -10; return 1; }
  python3 scripts/ifc-validate.py --expect-invalid tests/fixtures/ifc/broken.ifc >>/tmp/bimowl-ifc.log 2>&1 \
    || { tail -3 /tmp/bimowl-ifc.log; echo "ifc: broken fixture validated"; return 1; }
}

# analytical models: valid, connected, loads of the take-down (D-074)
analytical() {
  python3 scripts/analytical-check.py examples/house examples/residential-6 examples/podium-tower examples/courtyard examples/round-tower examples/school examples/bend examples/villa examples/timber-house examples/office tests/fixtures/ramp tests/fixtures/round tests/fixtures/raking tests/fixtures/roofs tests/fixtures/drains tests/fixtures/dormers tests/fixtures/skylights tests/fixtures/winding tests/fixtures/eased tests/fixtures/wing tests/fixtures/runs tests/fixtures/split tests/fixtures/leaning tests/fixtures/hall tests/fixtures/footings tests/fixtures/halfcellar tests/fixtures/slope >/tmp/bimowl-analytical.log 2>&1 \
    || { grep error /tmp/bimowl-analytical.log | head -8; return 1; }
}

# import of IFC files written by IfcOpenShell, volumes against its kernel (D-050)
foreign() {
  python3 scripts/foreign-ifc.py >/tmp/bimowl-foreign.log 2>&1 \
    || { grep -i error /tmp/bimowl-foreign.log | head -8; return 1; }
}

# XLSX budget read back by openpyxl
xlsx() {
  python3 scripts/xlsx-check.py examples/sample.prices examples/house examples/villa examples/timber-house examples/office tests/fixtures/slope >/tmp/bimowl-xlsx.log 2>&1 \
    || { grep error /tmp/bimowl-xlsx.log | head -5; tail -3 /tmp/bimowl-xlsx.log; return 1; }
}

# IDS requirements with IfcTester (D-034)
ids() {
  { python3 scripts/ids-check.py tests/fixtures/ids/meets.ids examples/house examples/residential-6 examples/office \
    && python3 scripts/ids-check.py --expect-fail tests/fixtures/ids/fails.ids examples/house; } \
    >/tmp/bimowl-ids.log 2>&1 || { grep -E "FAIL|ids:|Error" /tmp/bimowl-ids.log | head -8; return 1; }
}

# what Revit's importer needs of our IFC (D-093)
revit() {
  { python3 scripts/ids-check.py tests/fixtures/ids/revit.ids examples/house examples/villa examples/residential-6 examples/office tests/fixtures/slope \
    && python3 scripts/revit-check.py examples/house examples/residential-6 examples/podium-tower examples/courtyard examples/round-tower examples/school examples/bend examples/villa examples/timber-house examples/office tests/fixtures/ramp tests/fixtures/round tests/fixtures/raking tests/fixtures/roofs tests/fixtures/drains tests/fixtures/dormers tests/fixtures/skylights tests/fixtures/winding tests/fixtures/eased tests/fixtures/wing tests/fixtures/runs tests/fixtures/split tests/fixtures/leaning tests/fixtures/hall tests/fixtures/footings tests/fixtures/halfcellar tests/fixtures/slope tests/fixtures/flat tests/fixtures/refit; } \
    >/tmp/bimowl-revit.log 2>&1 || { grep -E "FAIL|error|Error" /tmp/bimowl-revit.log | head -8; return 1; }
}

# quantities from a model against those from its re-imported IFC (D-049; CI runs every example)
roundtrip() {
  python3 scripts/ifc-roundtrip.py examples/house examples/residential-6 examples/podium-tower examples/courtyard examples/round-tower examples/school examples/bend examples/villa examples/timber-house examples/office tests/fixtures/ramp tests/fixtures/round tests/fixtures/raking tests/fixtures/roofs tests/fixtures/skylights tests/fixtures/winding tests/fixtures/eased tests/fixtures/wing tests/fixtures/runs tests/fixtures/split tests/fixtures/leaning tests/fixtures/hall tests/fixtures/footings tests/fixtures/halfcellar tests/fixtures/slope >/tmp/bimowl-roundtrip.log 2>&1 \
    || { grep error /tmp/bimowl-roundtrip.log | head -8; return 1; }
}

# DXF plans audited by ezdxf (D-043)
dxf() {
  python3 scripts/dxf-check.py examples/house examples/residential-6 examples/podium-tower examples/courtyard examples/round-tower examples/school examples/bend examples/villa examples/timber-house examples/office tests/fixtures/ramp tests/fixtures/round tests/fixtures/raking tests/fixtures/roofs tests/fixtures/drains tests/fixtures/dormers tests/fixtures/skylights tests/fixtures/winding tests/fixtures/eased tests/fixtures/wing tests/fixtures/runs tests/fixtures/split tests/fixtures/leaning tests/fixtures/hall tests/fixtures/footings tests/fixtures/halfcellar tests/fixtures/slope tests/fixtures/flat tests/fixtures/refit tests/fixtures/lower >/tmp/bimowl-dxf.log 2>&1 \
    || { grep -v ": ok$" /tmp/bimowl-dxf.log | head -8; return 1; }
}
# PDF sheets read by pdfium (D-159)
pdf() {
  python3 scripts/pdf-check.py examples/house examples/residential-6 examples/podium-tower examples/courtyard examples/round-tower examples/school examples/bend examples/villa examples/timber-house examples/office tests/fixtures/ramp tests/fixtures/round tests/fixtures/raking tests/fixtures/roofs tests/fixtures/drains tests/fixtures/dormers tests/fixtures/skylights tests/fixtures/winding tests/fixtures/eased tests/fixtures/wing tests/fixtures/runs tests/fixtures/split tests/fixtures/leaning tests/fixtures/hall tests/fixtures/footings tests/fixtures/halfcellar tests/fixtures/slope tests/fixtures/flat tests/fixtures/refit >/tmp/bimowl-pdf.log 2>&1 \
    || { grep -v ": ok$" /tmp/bimowl-pdf.log | head -8; return 1; }
}

# AutoLISP files run by a small evaluator against the DXF (D-092)
lisp() {
  python3 scripts/lisp-check.py examples/house examples/villa examples/residential-6 examples/office tests/fixtures/ramp tests/fixtures/round tests/fixtures/raking tests/fixtures/roofs tests/fixtures/drains tests/fixtures/dormers tests/fixtures/skylights tests/fixtures/winding tests/fixtures/eased tests/fixtures/wing tests/fixtures/runs tests/fixtures/split tests/fixtures/leaning tests/fixtures/hall tests/fixtures/footings tests/fixtures/halfcellar tests/fixtures/slope tests/fixtures/flat tests/fixtures/refit >/tmp/bimowl-lisp.log 2>&1 \
    || { grep -v ", ok$" /tmp/bimowl-lisp.log | head -8; return 1; }
}

# plans as DWG through LibreDWG and back (D-091); scripts/setup-libredwg.sh puts it there
dwg() {
  [ -x "${XDG_CACHE_HOME:-$HOME/.cache}/bimowl/libredwg/dxf2dwg" ] \
    || { echo "dwg: skipped (LibreDWG not built; CI job ifc-validate checks it)"; return 0; }
  python3 scripts/dwg-check.py examples/house examples/office tests/fixtures/ramp tests/fixtures/round tests/fixtures/raking tests/fixtures/roofs tests/fixtures/drains tests/fixtures/dormers tests/fixtures/skylights tests/fixtures/winding tests/fixtures/eased tests/fixtures/wing tests/fixtures/runs tests/fixtures/split tests/fixtures/leaning tests/fixtures/hall tests/fixtures/footings tests/fixtures/halfcellar tests/fixtures/slope >/tmp/bimowl-dwg.log 2>&1 \
    || { grep -v ", ok$" /tmp/bimowl-dwg.log | head -8; return 1; }
}

# GLB through the Khronos glTF validator (D-062); target/node is filled by setup.sh
glb() {
  [ -d target/node/node_modules/gltf-validator ] \
    || { echo "glb: skipped (gltf-validator not installed; CI job ifc-validate checks it)"; return 0; }
  NODE_PATH=target/node/node_modules node scripts/glb-check.js examples/house examples/residential-6 examples/podium-tower examples/courtyard examples/round-tower examples/school examples/bend examples/villa examples/timber-house examples/office tests/fixtures/ramp tests/fixtures/round tests/fixtures/raking tests/fixtures/roofs tests/fixtures/drains tests/fixtures/dormers tests/fixtures/skylights tests/fixtures/winding tests/fixtures/eased tests/fixtures/wing tests/fixtures/runs tests/fixtures/split tests/fixtures/leaning tests/fixtures/hall tests/fixtures/footings tests/fixtures/halfcellar tests/fixtures/slope tests/fixtures/flat tests/fixtures/refit >/tmp/bimowl-glb.log 2>&1 \
    || { head -8 /tmp/bimowl-glb.log; return 1; }
}

# the program as WebAssembly gives the same bytes as the binary (D-128)
wasm() {
  [ -f target/wasm32-wasip1/debug/bimowl.wasm ] \
    || { echo "wasm: skipped (target wasm32-wasip1 not installed; CI job ifc-validate checks it)"; return 0; }
  node scripts/wasm-check.mjs examples/house examples/residential-6 examples/podium-tower examples/courtyard examples/round-tower examples/school examples/bend examples/villa examples/timber-house examples/office tests/fixtures/ramp tests/fixtures/round tests/fixtures/raking tests/fixtures/roofs tests/fixtures/drains tests/fixtures/dormers tests/fixtures/skylights tests/fixtures/winding tests/fixtures/eased tests/fixtures/wing tests/fixtures/runs tests/fixtures/split tests/fixtures/leaning tests/fixtures/hall tests/fixtures/footings tests/fixtures/halfcellar tests/fixtures/slope tests/fixtures/flat tests/fixtures/refit tests/fixtures/guggenheim >/tmp/bimowl-wasm.log 2>&1 \
    || { grep -i error /tmp/bimowl-wasm.log | head -8; return 1; }
}
# the web page in a browser (D-130): one example here, all of them in CI
viewer() {
  [ -f target/wasm32-wasip1/debug/bimowl.wasm ] && node -e 'require("playwright")' 2>/dev/null \
    || { echo "viewer: skipped (no bimowl.wasm or no playwright; CI job web checks it)"; return 0; }
  { WASM=target/wasm32-wasip1/debug/bimowl.wasm bash scripts/site.sh && node scripts/viewer-check.mjs --quick; } >/tmp/bimowl-viewer.log 2>&1 \
    || { grep -i error /tmp/bimowl-viewer.log | head -8; return 1; }
}
rm -f target/wasm32-wasip1/debug/bimowl.wasm
if rustc --print sysroot 2>/dev/null | xargs -I{} test -d {}/lib/rustlib/wasm32-wasip1; then
  cargo build --quiet --target wasm32-wasip1 -p bimowl-cli >/tmp/bimowl-wasm.log 2>&1 \
    || { tail -20 /tmp/bimowl-wasm.log; echo "wasm: does not build"; exit 1; }
fi

# The oracles do not depend on each other: they run side by side. `<check>:<python module>`;
# one whose module is not installed is skipped here and runs in the CI job ifc-validate.
export BIMOWL=target/debug/bimowl
out=$(mktemp -d); names=""
for c in readme: briefs: clash: evals: roundtrip: ifc:ifcopenshell analytical:ifcopenshell foreign:ifcopenshell xlsx:openpyxl ids:ifctester revit:ifctester dxf:ezdxf pdf:pypdfium2 lisp: dwg:ezdxf glb: wasm: viewer:; do
  n=${c%%:*}; m=${c#*:}; names="$names $n"
  if [ -n "$m" ] && ! python3 -c "import $m" 2>/dev/null; then
    echo "$n: skipped ($m not installed; CI job ifc-validate checks it)" >"$out/$n"; echo 0 >"$out/$n.code"
    continue
  fi
  { if "$n" >"$out/$n" 2>&1; then grep -q . "$out/$n" || echo "$n: ok" >"$out/$n"; echo 0; else echo "$n: failed" >>"$out/$n"; echo 1; fi >"$out/$n.code"; } &
done
wait
bad=0
for n in $names; do cat "$out/$n"; [ "$(cat "$out/$n.code")" = 0 ] || bad=1; done
rm -rf "$out"
[ $bad -ne 0 ] && exit 1

# every Rust source starts with the licence header (CLAUDE.md "Licence header")
missing=$(find crates -name '*.rs' -not -path '*/target/*' -print0 \
  | xargs -0 -r awk 'FNR==1 && $0 != "// SPDX-License-Identifier: AGPL-3.0-or-later" {print FILENAME}')
[ -n "$missing" ] && { echo "missing licence header:"; echo "$missing"; exit 1; }

echo "check: ok"
