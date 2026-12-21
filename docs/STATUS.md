# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-6/05b-faceted-solids
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-6-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | done |
| 5 | Drawings (SVG, DXF) | done |
| 6 | IFC in (reader adapter) | in progress |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 6

| Step | Status | Commit |
| --- | --- | --- |
| [01-step-reader](steps/phase-6/01-step-reader.md) | done | a3dbe7f |
| [02-ifclite-adapter](steps/phase-6/02-ifclite-adapter.md) | done (not adopted) | 9292f08 |
| [03-ifc-to-model](steps/phase-6/03-ifc-to-model.md) | done | 29107f4 |
| [04-foreign-takeoff-checks](steps/phase-6/04-foreign-takeoff-checks.md) | done | b44edf6 |
| [05a-foreign-fixtures](steps/phase-6/05a-foreign-fixtures.md) | done | HASH05A |
| [05b-faceted-solids](steps/phase-6/05b-faceted-solids.md) | pending | |
| [06-phase-7-plan](steps/phase-6/06-phase-7-plan.md) | pending | |

## Handoff notes (last 3)

### phase-6/05a-foreign-fixtures — done (HASH05A)
- What exists: scripts/foreign-ifc.py (building by IfcOpenShell in m and mm, volumes against
  its kernel; in check.sh and CI), solid.rs `Solids::item(e, at, &mut Body, depth)`,
  `Body{solids, cuts}`, `half_space`, `pushed`, `layers`; check.sh runs the oracles in parallel.
- Next step will use: `Solids::item` (new branches for breps), `layers`.
- Run: `python3 scripts/foreign-ifc.py --keep /tmp/f` (needs a release build)
- Decision: D-050. Open: preview ignores voids of non-wall items; public sample files were not
  fetched (no licence-checked source chosen).

### phase-6/04-foreign-takeoff-checks — done (b44edf6)
- What exists: crates/bimowl-cli/src/load.rs (`model(path) -> Model`, `load_ok`), ifcin
  src/recover.rs (lines, sizes, types from prisms), `Import.source: Vec<Source{guid, id, line}>`,
  scripts/ifc-roundtrip.py (0.5 % table, in check.sh and CI), `svg::write_geometry`.
- Next step will use: `bimowl import x.ifc --stats` and `check x.ifc` on IfcOpenShell files.
- Run: `python3 scripts/ifc-roundtrip.py examples/*/` (needs a release build)
- Decision: D-049. Open: sections of an .ifc (no grid is read); preview yes, GLB of an .ifc no.

### phase-6/03-ifc-to-model — done (29107f4)
- What exists: crates/bimowl-ifcin/src/{import,solid}.rs (`import(file, text) -> Result<Import,
  Diagnostic>`, `Import{project, geometry, source, schema, entities, diags}`; E0605–E0607,
  W0601–W0604), CLI `import [--stats]`, tests/golden/ifcin/foreign.ifc (hand-made).
- Next step will use: `Import.project` + `Import.geometry` in place of `load_sources` + `build`.
- Run: `cargo run -q -p bimowl-cli -- import tests/golden/ifcin/foreign.ifc --stats`
- Decision: D-048. Open: never tried on a file from a real foreign tool (step 05).

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
