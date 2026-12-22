# Phase 9 / 01 — Load path

**Goal:** `bimowl structure <model>` says how every column, beam and slab is carried.

**To do**
- New crate `bimowl-structure` (no external crates). From the geometry: which column stands on
  which column or wall, what each beam end rests on, which beams and walls carry each slab edge.
- Warnings, located at the source line: beam end on nothing, slab side on nothing for more than a
  bay, column that ends below a slab with nothing under it. W0504 moves here (still shown by `check`); one finding per cause.
- `bimowl structure` prints a summary by default, `--json` for scripts; same as an MCP tool.
- State in the output and docs that this is geometry, not a structural check (D-009).

**Done when:** the three examples are free of findings or the finding is explained; broken models
in the tests give exactly the expected ones; tower-30 takes under 1 s; push.

**Out of scope:** Loads, sizes, foundations.
