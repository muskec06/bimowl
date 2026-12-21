# Phase 6 / 01 — STEP reader (own, minimal)

**Goal:** Read ISO 10303-21 (STEP physical file) text into typed entity instances, with no
dependencies. It is the fallback of the IFClite adapter (PROJECT.md §6) and the test oracle
for everything that follows.

**To do**
- Crate `bimowl-ifcin`: `step::parse(&str) -> Result<StepFile, Diagnostic>`: HEADER
  (FILE_SCHEMA), DATA instances `#n = NAME(args);` with strings (incl. `\X2\` escapes),
  numbers, enums `.T.`, `$`, `*`, references, lists and typed values `IFCLABEL('x')`.
- Located errors in the D-006 form (`file:line:col error E0601 …`).
- Index by type name; reference lookup with cycle-safe resolution.
- Tests: our own IFC outputs of the three examples parse and give the same entity counts
  as the writer; a hand-written fixture with every token kind; a malformed file gives one
  located error.

**Done when:** tests green; parsing the tower IFC takes under 1 s; push.

**Out of scope:** Geometry, IFC semantics, IFC2X3 differences, compressed files (ifcZIP).
