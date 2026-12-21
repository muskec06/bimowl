# Phase 5 / 05 — Sections and elevations

**Goal:** Vertical drawings from the same model: one section per declared cut line and the
four elevations.

**To do**
- Language: `section S1 along B from 1 to 6 [look +x]` (semantic, by grid axis); D-line
  and LANGUAGE.md entry.
- Section cut of prisms (walls, slabs, beams, columns cut; others in projection), level
  lines with elevations; elevations from the outer faces with windows and doors.
- SVG and DXF output through the existing writers; `bimowl draw --section S1`,
  `--elevation north`.
- Tests: house section golden; tower section shows 32 level lines.

**Done when:** goldens pass; push.

**Out of scope:** Perspective views, rendering (phase 8).
