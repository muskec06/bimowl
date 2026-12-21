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

# every Rust source starts with the licence header (CLAUDE.md "Licence header")
missing=$(find crates -name '*.rs' -not -path '*/target/*' -print0 \
  | xargs -0 -r awk 'FNR==1 && $0 != "// SPDX-License-Identifier: AGPL-3.0-or-later" {print FILENAME}')
[ -n "$missing" ] && { echo "missing licence header:"; echo "$missing"; exit 1; }

echo "check: ok"
