# Phase 0 / 03 — Resolve and check

**Goal:** AST → semantic model, and the first command an agent uses: `bimowl check`.

**To do**
- `bimowl-core::resolve`: level ranges (`L01..L28 from … step …`), grid references (`A/1`,
  `*,*`, ranges), type references, templates expanded onto every level that uses them,
  `override` blocks applied after expansion (add, remove, replace).
- Semantic diagnostics: unknown level/axis/type, duplicate names, element outside the grid,
  override that matches nothing, a level without a template. Each with a stable code (E01xx).
- Multi-file projects: `import` resolved relative to the importing file; cycles reported.
- CLI: `bimowl check <file|dir>` prints diagnostics and a one-line summary
  (`ok: 28 levels, 1,344 columns, …` or `2 errors, 1 warning`); exit code 0/1.
- Golden tests for expansion and for every diagnostic code.

**Done when:** check is clean; the tower from step 02 resolves to the expected element counts;
`bimowl check` on a broken file prints located diagnostics; push.

**Out of scope:** Geometry, IFC, quantities, constraint solving (phase 7).
