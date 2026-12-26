# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-16/04-outside-on-plans
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-26-phase-16-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15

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
| 14 | Whole buildings, fewer mistakes (round trips, foundations, loads of services, schedule, round roofs) | done |
| 15 | To show and to sell (homes, sales plans, PDF, catalogue, boards, a villa, prices and sun, a page to choose on) | done |
| 16 | Checks and shapes left over (size before shape, footings at two depths, holes in slopes, the garden on plans) | in progress |

## Phase 16

| Step | Status | Commit |
| --- | --- | --- |
| [01-size-before-shape](steps/phase-16/01-size-before-shape.md) | done | 4305848 |
| [02-depths-and-punching](steps/phase-16/02-depths-and-punching.md) | done | 9fb110b |
| [03a-holes-in-roofs](steps/phase-16/03a-holes-in-roofs.md) | done | b751fd2 |
| [03b-openings-in-leaning-walls](steps/phase-16/03b-openings-in-leaning-walls.md) | done | 7a9b455 |
| [04-outside-on-plans](steps/phase-16/04-outside-on-plans.md) | pending | |
| [05-phase-end](steps/phase-16/05-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-16/03b-openings-in-leaning-walls — done (7a9b455)
- What exists: `Tilt::piece` and `less` in crates/bimowl-geom/src/leans.rs (`less`: the wall as exact pieces around its holes), `Item::holes`, `Part::rakes`, `in_leaning` in crates/bimowl-geom/src/lib.rs; W0503 at every height of a leaning wall; plan at the cut, section, elevation, IFC out and back (`slanted` in crates/bimowl-ifcin/src/import.rs).
- tests/fixtures/leaning (window, door, opening) agrees with a hand calculation and IfcOpenShell, round trip without a difference.
- Next step will use: plan drawings in crates/bimowl-draw/src/lib.rs, `Earth` and site elements
- Run: `target/debug/bimowl draw tests/fixtures/leaning --all -o /tmp/ln`
- Decision: D-168
- Open: round leaning walls take no openings (E0110); the preview shows joints of the pieces a wall is cut into

### phase-16/03a-holes-in-roofs — done (b751fd2)
- What exists: `window SK9 at B/2 [in roof]` (`Window::lies`, `Body::Skylight` and `slab_under` in resolve/elements.rs; crates/bimowl-geom/src/skylight.rs); voids in falling and round slabs (`Pitched::cut`, `Pitched::whole` in roof.rs); `Part::faces` for frames and panes in a slope; W0559 (`bent_skylights` in crates/bimowl-lint/src/lib.rs); plan, section, elevation, IFC out and back (`upright` in crates/bimowl-ifcin/src/import.rs).
- tests/fixtures/skylights agrees with a hand calculation and IfcOpenShell. check.sh now runs the briefs of the examples as CI does (residential-6 was over its budget after 02).
- Next step will use: crates/bimowl-geom/src/rake.rs, `leans::wall`, E0110 in `leans` of resolve/elements.rs, `Part::faces`
- Run: `target/debug/bimowl draw tests/fixtures/skylights --all -o /tmp/sk`
- Decision: D-167
- Open: `homes` counts no daylight from skylights; the SVG preview shows the joints of the pieces a roof is cut into

### phase-16/02-depths-and-punching — done (9fb110b)
- What exists: `deep` on `footing … under` (`Footing::deep`, stems in crates/bimowl-geom/src/footings.rs, `Item::soles`); no footing over a floor of a lower level (resolve/footings.rs); W0558 (`soil::steps`, `rule footing slope`); punching (crates/bimowl-structure/src/punch.rs, `rule slab punching`, reported as W0518); `TakeDown::on_rafts`; every step of a slope is ground (`Earth`).
- tests/fixtures/halfcellar agrees with a hand calculation; roofs of tower-30 and residential-6 got beams, the raft of the tower 2200 of margin.
- Next step will use: `Pitched` in crates/bimowl-geom/src/roof.rs, `Item::voids`
- Run: `target/debug/bimowl structure tests/fixtures/halfcellar`
- Decision: D-166
- Open: columns on pads and rafts are not checked for punching; a strip does not step down to a deeper one by itself (W0558 says so)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
