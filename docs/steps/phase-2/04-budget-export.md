# Phase 2 / 04 — Budget export (CSV and XLSX)

**Goal:** A budget file a budget engineer opens in a spreadsheet without retyping.

**To do**
- `bimowl cost … --csv out.csv`: RFC 4180, UTF-8 with BOM, one row per item (code,
  description, unit, quantity, unit price, amount) plus a total row; locale-free numbers.
- `--xlsx out.xlsx`: own minimal writer (no dependency): stored (uncompressed) ZIP with
  CRC-32, SpreadsheetML sheets "Budget" (items, SUM formula total) and "Takeoff" (rows per
  element); fixed timestamps so the file is byte-identical across runs.
- Tests: CSV golden for the house; XLSX determinism (hash) and structure (zip entries,
  sheet XML); CI opens the XLSX with Python `openpyxl` (pinned, MIT) and compares totals.

**Done when:** check is clean; the CI job reads the XLSX back with matching totals; push.

**Out of scope:** Styling beyond bold headers and number formats, charts, ODS.
