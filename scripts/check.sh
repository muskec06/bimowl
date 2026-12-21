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
grep -E "^test result" /tmp/bimowl-test.log \
  | awk '{p+=$4; f+=$6} END {printf "tests: %d passed, %d failed\n", p, f}'
[ $t -ne 0 ] && { grep -B2 -A12 -E "FAILED|panicked|^error" /tmp/bimowl-test.log | head -40; exit 1; }

# README numbers come from bimowl stats (CLAUDE.md "Honest claims only")
python3 scripts/readme-numbers.py --check || exit 1

# IFC validation with IfcOpenShell when it is installed (CI job ifc-validate is the oracle, D-007)
if python3 -c "import ifcopenshell" 2>/dev/null; then
  BIMOWL=target/debug/bimowl python3 scripts/ifc-validate.py examples/house examples/residential-6 \
    >/tmp/bimowl-ifc.log 2>&1 || { grep error /tmp/bimowl-ifc.log | head -10; echo "ifc: failed"; exit 1; }
  python3 scripts/ifc-validate.py --expect-invalid tests/fixtures/ifc/broken.ifc >>/tmp/bimowl-ifc.log 2>&1 \
    || { tail -3 /tmp/bimowl-ifc.log; echo "ifc: broken fixture validated"; exit 1; }
  echo "ifc: ok ($(grep -c ': ok' /tmp/bimowl-ifc.log) files)"
else
  echo "ifc: skipped (ifcopenshell not installed; CI job ifc-validate checks it)"
fi

# XLSX budget read back by openpyxl when it is installed (CI runs it on every example)
if python3 -c "import openpyxl" 2>/dev/null; then
  BIMOWL=target/debug/bimowl python3 scripts/xlsx-check.py examples/sample.prices examples/house \
    >/tmp/bimowl-xlsx.log 2>&1 || { grep error /tmp/bimowl-xlsx.log | head -5; tail -3 /tmp/bimowl-xlsx.log; echo "xlsx: failed"; exit 1; }
  echo "xlsx: ok"
else
  echo "xlsx: skipped (openpyxl not installed; CI job ifc-validate checks it)"
fi

# IDS requirements with IfcTester when it is installed (D-034)
if python3 -c "import ifctester" 2>/dev/null; then
  { BIMOWL=target/debug/bimowl python3 scripts/ids-check.py tests/fixtures/ids/meets.ids examples/house examples/residential-6 \
    && BIMOWL=target/debug/bimowl python3 scripts/ids-check.py --expect-fail tests/fixtures/ids/fails.ids examples/house; } \
    >/tmp/bimowl-ids.log 2>&1 || { grep -E "FAIL|ids:|Error" /tmp/bimowl-ids.log | head -8; echo "ids: failed"; exit 1; }
  echo "ids: ok"
else
  echo "ids: skipped (ifctester not installed; CI job ifc-validate checks it)"
fi

# quantities from a model against those from its re-imported IFC (D-049; CI runs every example)
BIMOWL=target/debug/bimowl python3 scripts/ifc-roundtrip.py examples/house examples/residential-6 \
  >/tmp/bimowl-roundtrip.log 2>&1 || { grep error /tmp/bimowl-roundtrip.log | head -8; echo "roundtrip: failed"; exit 1; }
echo "roundtrip: ok"

# DXF plans audited by ezdxf when it is installed (D-043)
if python3 -c "import ezdxf" 2>/dev/null; then
  BIMOWL=target/debug/bimowl python3 scripts/dxf-check.py examples/house examples/residential-6 \
    >/tmp/bimowl-dxf.log 2>&1 || { grep -v ": ok$" /tmp/bimowl-dxf.log | head -8; echo "dxf: failed"; exit 1; }
  echo "dxf: ok"
else
  echo "dxf: skipped (ezdxf not installed; CI job ifc-validate checks it)"
fi

# every Rust source starts with the licence header (CLAUDE.md "Licence header")
missing=$(find crates -name '*.rs' -not -path '*/target/*' -print0 \
  | xargs -0 -r awk 'FNR==1 && $0 != "// SPDX-License-Identifier: AGPL-3.0-or-later" {print FILENAME}')
[ -n "$missing" ] && { echo "missing licence header:"; echo "$missing"; exit 1; }

echo "check: ok"
