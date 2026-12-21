# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-7/01-parameters
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-6-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | done |
| 5 | Drawings (SVG, DXF) | done |
| 6 | IFC in (own reader) | done |
| 7 | Constraints and options | in progress |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 7

| Step | Status | Commit |
| --- | --- | --- |
| [01-parameters](steps/phase-7/01-parameters.md) | pending | |
| [02-regions](steps/phase-7/02-regions.md) | pending | |
| [03-rooms-by-relation](steps/phase-7/03-rooms-by-relation.md) | pending | |
| [04-progressive-design](steps/phase-7/04-progressive-design.md) | pending | |
| [05-options](steps/phase-7/05-options.md) | pending | |
| [06-phase-8-plan](steps/phase-7/06-phase-8-plan.md) | pending | |

## Handoff notes (last 3)

### phase-6/06-phase-7-plan — done (80b7275)
- What exists: docs/steps/phase-7/01–06 (parameters, regions, rooms by relation, progressive
  design, options, phase-8 plan); phase 6 report; phase 6 table and notes in docs/history/phase-6.md.
- Next step will use: crates/bimowl-core/src/lang/{lexer,parser}.rs (numbers and lengths).
- Run: `cat docs/steps/phase-7/01-parameters.md`
- Open: evals were last run at phase-5/05a (15/15); rerun when the language changes.

### phase-6/05b-faceted-solids — done (4ec56da)
- What exists: crates/bimowl-ifcin/src/mesh.rs (`Mesh::{face, pushed, prisms, largest_side}`,
  `layers`), breps and tessellations in solid.rs `faces`; qto handles stacked solids
  (`plan`, `stacked`, `risers`); foreign-ifc.py has no skipped geometry left.
- Next step will use: nothing of it; phase 7 works on the language (docs/PROJECT.md §5).
- Run: `python3 scripts/foreign-ifc.py` (needs a release build)
- Decision: D-051. Open: never tried on a Revit or Archicad export (needs a file from the owner);
  a leaning beam's length is its plan length.

### phase-6/05a-foreign-fixtures — done (fd66f05)
- What exists: scripts/foreign-ifc.py (building by IfcOpenShell in m and mm, volumes against
  its kernel; in check.sh and CI), solid.rs `Solids::item(e, at, &mut Body, depth)`,
  `Body{solids, cuts}`, `half_space`, `pushed`, `layers`; check.sh runs the oracles in parallel.
- Next step will use: `Solids::item` (new branches for breps), `layers`.
- Run: `python3 scripts/foreign-ifc.py --keep /tmp/f` (needs a release build)
- Decision: D-050. Open: preview ignores voids of non-wall items; public sample files were not
  fetched (no licence-checked source chosen).

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
