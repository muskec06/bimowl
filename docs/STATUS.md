# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-14/01-fewer-round-trips
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-25-phase-13-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13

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
| 11 | Building services (room for them, main runs) | done |
| 12 | Productization | done |
| 13 | Real buildings (stairs, ways out, angles, half storeys, foundations) | done |
| 14 | Whole buildings, fewer mistakes (round trips, foundations, loads of services, schedule) | in progress |

## Phase 14

| Step | Status | Commit |
| --- | --- | --- |
| [01-fewer-round-trips](steps/phase-14/01-fewer-round-trips.md) | pending | |
| [02-foundations-in-the-examples](steps/phase-14/02-foundations-in-the-examples.md) | pending | |
| [03-loads-of-services](steps/phase-14/03-loads-of-services.md) | pending | |
| [04-schedule](steps/phase-14/04-schedule.md) | pending | |
| [05-cladding-and-domes](steps/phase-14/05-cladding-and-domes.md) | pending | |
| [06-loose-ends](steps/phase-14/06-loose-ends.md) | pending | |
| [07-phase-end](steps/phase-14/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-13/07-phase-end — done (4aaba29)
- What exists: evals/tasks/{core-stair,wing-new} with reference runs and live runs (Sonnet 2 of 2, Haiku 0 of 2: 41 and 31 calls); `bimowl forms wing`; docs/reports/2026-12-25-phase-13-phase-end.md
- scripts/wasm-check.mjs runs its models side by side (6 min → 2 min)
- Live runs need `cargo build --release` first: scripts/eval-live.py takes target/release/bimowl
- Next step will use: evals/runs/*/*.jsonl, scripts/eval-live.py, `check`, `test --final` in crates/bimowl-cli/src/main.rs
- Run: `python3 scripts/eval.py`
- Decision: D-147 (order of phase 14; the owner may change it)
- Open: docs/RELEASE.md (owner); AutoCAD and Revit trials (owner)

### phase-13/06-foundations — done (8c277ad)
- What exists: `footing P18 under column *`, `footing S9 under wall …`, `footing R12 within … margin 1500` (`Footing`, `Base` in model/element.rs; resolve/footings.rs), solids in crates/bimowl-geom/src/footings.rs (under the slab of the level, strips meet at corners and stop at pads)
- `structure`: pressure on the soil (`pressed`, `bare` in crates/bimowl-structure/src/soil.rs), `rule footing pressure max 200` (no default), W0550, W0551; `draw --level L00 --foundations`; IfcFooting, a raft as IfcSlab BASESLAB; `bimowl forms foundations`
- tower-30 has a raft 59.7 x 39.0 x 2.0 m: 4,656.6 m3; by hand (1,028,204 + 4,656.6 x 24.525) kN / 2,328.3 m2 = 491 kN/m2, as printed
- Next step will use: scripts/eval.py and evals/ (new tasks), docs/reports/TEMPLATE.md
- Run: `bimowl draw examples/tower-30 --level B01 --foundations -o raft.svg`
- Decision: D-146
- Open: piles, footings at another depth, the floor on the ground in the pressure of a raft; only tower-30 has foundations

### phase-13/05b-leaning-walls — done (2b4358a)
- What exists: `wall … lean 500 south|out|in` (`Wall.lean`, right of its line; `leaning`, `leans` in resolve/elements.rs), body in crates/bimowl-geom/src/leans.rs (`Rake.head`: foot and head outline, corners of a loop meet)
- IFC as IfcPolygonalFaceSet, read back with its lean (`leaning` in ifcin/recover.rs); plan cut over the foot line; sections; GLB (`Solid.head`)
- tests/fixtures/leaning; tests/fixtures/guggenheim: gunite bands lean out before the strips of glass
- Next step will use: `structure --loads` (`crates/bimowl-structure/src/loads.rs`), `site ground`
- Run: `bimowl draw tests/fixtures/leaning --section S1 -o s1.svg`
- Decision: D-145
- Open: openings and curtain walls that lean; structure takes a leaning wall as an upright one at its head

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
