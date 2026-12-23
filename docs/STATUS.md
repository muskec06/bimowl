# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-11/05b-services-drawings
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-23-phase-11-interim-2.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10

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
| 7 | Constraints and options | done |
| 8 | Visualization (photoreal stills and video) | done |
| 9 | Structure | done |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | done |
| 11 | Building services (room for them, main runs) | in progress |
| 12 | Productization | planned |

## Phase 11

| Step | Status | Commit |
| --- | --- | --- |
| [01-shafts](steps/phase-11/01-shafts.md) | done | c399c32 |
| [02-wet-rooms-and-plant](steps/phase-11/02-wet-rooms-and-plant.md) | done | c4d1c6b |
| [03a-runs](steps/phase-11/03a-runs.md) | done | 7628212 |
| [03b-routes](steps/phase-11/03b-routes.md) | done | dcc4d6f |
| [04a-ceiling-void](steps/phase-11/04a-ceiling-void.md) | done | fb43871 |
| [04b-wall-openings](steps/phase-11/04b-wall-openings.md) | done | d648758 |
| [05a-services-ifc](steps/phase-11/05a-services-ifc.md) | done | 3bc401b |
| [05c-members-that-fit](steps/phase-11/05c-members-that-fit.md) | done | PENDINGHASH |
| [05b-services-drawings](steps/phase-11/05b-services-drawings.md) | pending | |
| [06-services-eval](steps/phase-11/06-services-eval.md) | pending | |
| [07-phase-12-plan](steps/phase-11/07-phase-12-plan.md) | pending | |

## Handoff notes (last 3)

### phase-11/05c-members-that-fit — done (PENDINGHASH)
- What exists: bimowl-lint `fit` (W0536 to W0538), `Floors::open` in bimowl-geom (sees out past the walls) for the outside of walls over a terrace; savoye fixture on one slab, office outer wall 350 (wool 120) flush with its columns
- Next step will use: nothing new; 05b goes on with `plan()` in bimowl-draw
- Run: `bimowl check tests/fixtures/savoye`
- Decision: D-107 under 50 mm proud is a mistake, more is meant
- Open: cladding cannot pass in front of columns (thermal bridge in office); no rule for slender walls; no foundations; W0538 looks at straight beams and upright columns

### phase-11/05a-services-ifc — done (3bc401b)
- What exists: bimowl-ifc `runs` (segment with axis and body, `section` property set of the type, `systems`), quantities; bimowl-ifcin `run` (axis + section → `Run`, solids by `runs::plans`); fixture tests/fixtures/runs in every check script; prices for ducts, pipes, trays
- Next step will use: `runs::lines`, `Item.solids` of runs, `plan()` in bimowl-draw, layers M-DUCT, P-PIPE, E-TRAY, `Types.finish(word)`
- Run: `python3 scripts/ifc-validate.py tests/fixtures/runs`
- Decision: D-106 one segment per run, systems per medium and shaft; staged pictures ("mood") are in the phase 12 plan step
- Open: segments of foreign files stay W0602; no ports or fittings; not opened in Revit

### phase-11/04b-wall-openings — done (d648758)
- What exists: bimowl-geom `passes` (`Geometry.passes: Vec<Pass {wall, runs, bodies}>`, bodies also in `Item.voids` of the wall), `sleeve` of run types, `Run.shaft`, holes per wall type in `services [--json]` (`holes(p, g)`), W0535 from the passes, IFC `IfcOpeningElement` with ObjectType SLEEVE (cut by our import, no element there)
- Next step will use: `Geometry.passes`, `Run`, the empty `ElementData::Run` arm in bimowl-ifc elements.rs, the exemption in scripts/ifc-roundtrip.py
- Run: `bimowl services examples/office`
- Decision: D-105 holes are derived, size is the run plus the author's `sleeve`
- Open: no hole in glass walls, in walls `under roof`, or where a run ends inside a wall; the hole of a round pipe is square

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
