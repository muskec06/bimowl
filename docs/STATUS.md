# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-10/02-renderer-export
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-10-interim-2.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9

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
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | in progress |
| 11 | Productization | planned |

## Phase 10

| Step | Status | Commit |
| --- | --- | --- |
| [00-autocad-opens-dxf](steps/phase-10/00-autocad-opens-dxf.md) | done | a6d756c |
| [00b-plan-labels](steps/phase-10/00b-plan-labels.md) | done | f734250 |
| [01-one-verdict](steps/phase-10/01-one-verdict.md) | done | e1158fb |
| [01b-transfer-beams](steps/phase-10/01b-transfer-beams.md) | done | 6c2b614 |
| [01ca-ramp](steps/phase-10/01ca-ramp.md) | done | ac47fff |
| [01cb-parking-bays](steps/phase-10/01cb-parking-bays.md) | done | b62c688 |
| [01d-podium-example](steps/phase-10/01d-podium-example.md) | done | 9bc5df4 |
| [01e-round-outlines](steps/phase-10/01e-round-outlines.md) | done | 6d50585 |
| [01f-curved-walls](steps/phase-10/01f-curved-walls.md) | done | PENDING01F |
| [02-renderer-export](steps/phase-10/02-renderer-export.md) | pending | |
| [03-dwg-converter](steps/phase-10/03-dwg-converter.md) | pending | |
| [04-autolisp](steps/phase-10/04-autolisp.md) | pending | |
| [05-revit-bridge](steps/phase-10/05-revit-bridge.md) | pending | |
| [06-phase-11-plan](steps/phase-10/06-phase-11-plan.md) | pending | |

## Handoff notes (last 3)

### phase-10/01f-curved-walls — done (PENDING01F)
- What exists: `Track` (`at`, `local`, `strip`, `points`), `WallPath::Arc`, `Project::wall_track` (bimowl-core); `arc` and `circle` for walls and railings; `bows` in ifcin recover.rs; `bends` (true arcs in plan and DXF)
- Next step will use: bimowl-glb writer, examples/podium-tower and tests/fixtures/round as test models
- Run: `cargo run -q -p bimowl-cli -- preview tests/fixtures/round -o /tmp/round.svg`
- Decision: D-085
- Open: no live agent has built a curved wall yet; no dimensions on arcs; `rooms` between curved walls see the straight way; a slab's arcs are chords after an import; elevations show slab edges dashed (D-045), also where they overhang

### phase-10/01e-round-outlines — done (6d50585)
- What exists: `Arc` (`between`, `edges`, `through`), `ArcEdge` (bimowl-core model/arc.rs); `arc <rise>` in `outline`, `circle … radius …`; `Item::arcs`, `Drawing::arcs`; tests/fixtures/round in check.sh and CI
- Next step will use: `Arc::new`, `WallPath`, `joins` (bimowl-geom), `Curtain`, `wall_hole`, `Arc::edges` in the IFC and DXF writers
- Run: `cargo run -q -p bimowl-cli -- qto tests/fixtures/round`
- Decision: D-084
- Open: a round floor has no round façade or edge beam yet (01f); shading in the GLB is faceted; an imported IFC keeps chords, not arcs

### phase-10/01d-podium-example — done (9bc5df4)
- What exists: examples/podium-tower (16 levels, ramps, bays, cut corner, transfer beams) in check.sh, CI and the tests over examples; evals/tasks/podium-new; `seen_file` in scripts/eval-live.py; W0502 knows ramps; `Drawing::bounds` and section bubbles fixed
- Next step will use: bimowl-glb writer, examples/podium-tower as test model
- Run: `cargo run -q -p bimowl-cli -- test examples/podium-tower --final`
- Decision: D-083
- Open: live runs on podium-new: Sonnet 1 of 2 (the failure is a lost record, not the design), Haiku 0 of 2 (parking layout; first run also the transfer beams, before the W0504 hint named the level); `check` does not see whether a car can turn into a ramp; tower-30 reaches its stairs through the lift shaft
- Open: what such buildings still need, with estimates, is in docs/steps/phase-10/06-phase-11-plan.md

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
