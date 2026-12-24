# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-13/03-ways-out
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-24-phase-12-phase-end.md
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
| [03-ways-out](steps/phase-13/03-ways-out.md) | pending | |
| [04-turned-grid](steps/phase-13/04-turned-grid.md) | pending | |
| [05-split-levels](steps/phase-13/05-split-levels.md) | pending | |
| [06-foundations](steps/phase-13/06-foundations.md) | pending | |
| [07-phase-end](steps/phase-13/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-13/02-examples-by-the-rules — done (18bd8c2)
- What exists: examples/residential-6 has `rules tr` in the model and nothing against it: flats 6.0 m deep, doors D100, a hall with stair and lift, slab 250, columns 450; `bimowl forms rules`; docs/RULES.md judges the house instead
- The building is 1.8 m deeper; the hand calculation of a corner column in bimowl-structure follows (9.0 m2)
- Next step will use: the raster in crates/bimowl-lint/src/access.rs (`regions`, OUT cells are stairs, ramps, outside)
- Run: `bimowl check examples/residential-6 && bimowl forms rules`
- Decision: none
- Found: a stair or lift without a door on a level is not told (the ground floor of this example had none for a while): in 03
- Open: the lift shaft has a closed space behind it; flats 2, 4 and 5 have no rooms yet

### phase-13/01b-stairs-in-the-examples — done (9aaadfa)
- What exists: tower-30, podium-tower, office and house have stairs that turn; the cores of the towers have a stair well with a floor before the steps, a lobby and lift doors that open from it
- docs/TUTORIAL.md and the card in docs/AGENT-PROMPT.md show `region` + `stair within` + `void within`
- Goldens and hand calculations follow (the hole in the house is 3.24 x 2.00 m now)
- Next step will use: examples/residential-6/floors/typical.bimowl (core in bay C-D), docs/RULES.md (its answers are written by a test)
- Run: `bimowl draw examples/tower-30 --level L05 -o plan.svg`
- Decision: none
- Open: residential-6 keeps its straight stair until 02; the start models of old eval tasks stay as recorded

### phase-13/01a-stairs-with-landings — done (e36fe18)
- What exists: `stair [width 1200] within <region> from south turn right [tread 280] as st`: two flights and a landing (`turning` in crates/bimowl-core/src/resolve/elements.rs, E0145), `Stair.back` (`Back {beside, landing}`), `Project::climb` (risers, riser, tread, walking line)
- Solids (`turning` in crates/bimowl-geom/src/lib.rs), plan with arrow, IFC HALF_TURN_STAIR and back, quantities, W0506, W0547 with `rule stair landing min`
- courtyard and round-tower have such stairs; the shaft is the hole of the stair only, the rest of the well is floor
- Next step will use: `region flight of stair-well north 5650 inset 300x200`, `shaft stair-well within flight …`
- Run: `bimowl draw examples/round-tower --level L05 -o plan.svg`
- Decision: D-138
- Open: in a tall ground storey the length of the region follows the longest flight, so landings above are deep (2.9 m); no handrail between the flights

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
