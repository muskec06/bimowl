# Phase 15 / 01 — PDF of every drawing

**Goal:** Sheets that a client can open and print, written by us.

**To do**
- Own PDF writer behind a crate of its own (vector lines, fills, hatches, arcs; text in a standard font with Turkish letters; no dependency).
- `draw … -o plan.pdf` for plans, sections, elevations, coloured plans; paper size and scale as on the sheet; several sheets in one file.
- A check by an independent reader in the container and CI (licence allowed by CLAUDE.md, tools only).

**Done when:** the sheets of house and office are pages at true scale, the same bytes each time; push.

**Out of scope:** Pictures in the PDF (02), forms, signatures, PDF/A.
