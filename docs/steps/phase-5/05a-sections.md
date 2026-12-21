# Phase 5 / 05a — Sections (split from 05; elevations are 05b)

**Goal:** Vertical drawings from the same model: one section per declared cut line and the
four elevations.

**To do**
- Language: `section S1 along B [offset 600] from 1 to 6 [look east]` (semantic, by grid
  axis; compass words instead of `+x`, which the lexer does not read); D-line and
  LANGUAGE.md entry.
- Section cut of prisms (walls, slabs, beams, columns cut; others in projection), level
  lines with elevations.
- SVG and DXF output through the existing writers; `bimowl draw --section S1`.
- Tests: house section golden; tower section shows 32 level lines.

**Done when:** goldens pass; push.

**Out of scope:** Perspective views, rendering (phase 8).
