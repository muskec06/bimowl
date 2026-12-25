# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-13/07-phase-end
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-25-phase-13-interim-3.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12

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
| 13 | Real buildings (stairs, ways out, angles, half storeys, foundations) | in progress |

## Phase 13

| Step | Status | Commit |
| --- | --- | --- |
| [01a-stairs-with-landings](steps/phase-13/01a-stairs-with-landings.md) | done | e36fe18 |
| [01b-stairs-in-the-examples](steps/phase-13/01b-stairs-in-the-examples.md) | done | 9aaadfa |
| [02-examples-by-the-rules](steps/phase-13/02-examples-by-the-rules.md) | done | 18bd8c2 |
| [03-ways-out](steps/phase-13/03-ways-out.md) | done | ffec9e6 |
| [04a-turned-grid](steps/phase-13/04a-turned-grid.md) | done | b0b9852 |
| [04b-wing-in-drawings](steps/phase-13/04b-wing-in-drawings.md) | done | 58e04f9 |
| [04c-wing-example](steps/phase-13/04c-wing-example.md) | done | b4da252 |
| [04d-lifts](steps/phase-13/04d-lifts.md) | done | 20669c3 |
| [04e-people-and-stairs](steps/phase-13/04e-people-and-stairs.md) | done | 05587a9 |
| [04f-towers-with-enough-lifts](steps/phase-13/04f-towers-with-enough-lifts.md) | done | 0eb2e81 |
| [05a-split-levels](steps/phase-13/05a-split-levels.md) | done | 73af298 |
| [05b-leaning-walls](steps/phase-13/05b-leaning-walls.md) | done | 2b4358a |
| [06-foundations](steps/phase-13/06-foundations.md) | done | 8c277ad |
| [07-phase-end](steps/phase-13/07-phase-end.md) | pending | |

## Handoff notes (last 3)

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

### phase-13/05a-split-levels — done (73af298)
- What exists: `level E01 at 1500 use living part east` (`Level.part`), `project::next` (level over one of the same part, else of the main), `between` in resolve/elements.rs (ranges keep to a part), `stair … up half`
- Checks and drawings look at the half beside: wall ends (W0502), outer side of walls (`Floors::beside`), ways in (`paint`), stairs without a void (W0506), plans in grey (`half_beside`); IFC keeps the part in the storey's Description
- Example: tests/fixtures/split (house on a slope, no warning, no clash); form `bimowl forms split`
- Next step will use: `WallPath`, `Column.lean` as the model of a lean, `Item.pitched` for walls that are no prism
- Run: `bimowl draw tests/fixtures/split --level L00 -o l00.svg`
- Decision: D-144
- Open: ways out (`ways`) walk level by level and do not look at the part

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
