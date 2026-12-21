# Phase 0 / 05 — Phase 1 plan (gate)

**Goal:** Close phase 0 and write the steps of phase 1 (IFC and 3D).

**To do**
- Check phase 0 against docs/PROJECT.md §5; list what is missing in the handoff note.
- Read how BuildingML writes IFC4 STEP (MIT; borrow ideas with attribution in NOTICE.md) and
  the IFC4 entities needed for levels, grids, walls, slabs, columns, beams, openings, doors, windows.
- Write docs/steps/phase-1/NN-*.md (4–6 steps): geometry of prisms and openings, STEP writer,
  spatial structure and element classes, GLB export, CI job that validates the exported IFC
  with IfcOpenShell, phase-2 plan.
- Decide number formatting for outputs (fixed decimals, no locale) so f64 millimetres still
  give byte-identical files (D-011); add it to DECISIONS.md.
- Update the STATUS tables; move phase 0 notes to docs/history/phase-0.md.
- Phase-end report in docs/reports/.

**Done when:** phase-1 step files exist, STATUS points at phase-1/01, report pushed.

**Out of scope:** Writing any IFC code.
