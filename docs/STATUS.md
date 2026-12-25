# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-14/06-loose-ends
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-25-phase-14-interim.md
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
| [01-fewer-round-trips](steps/phase-14/01-fewer-round-trips.md) | done | c529cc8 |
| [02-foundations-in-the-examples](steps/phase-14/02-foundations-in-the-examples.md) | done | d8d0968 |
| [03-loads-of-services](steps/phase-14/03-loads-of-services.md) | done | e3e3dbb |
| [04-schedule](steps/phase-14/04-schedule.md) | done | 8ba5599 |
| [05-cladding-and-domes](steps/phase-14/05-cladding-and-domes.md) | done | VVZ |
| [06-loose-ends](steps/phase-14/06-loose-ends.md) | pending | |
| [07-phase-end](steps/phase-14/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-14/05-cladding-and-domes — done (VVZ)
- What exists: `Pitch.curve` (`Curve::Vault|Dome`) as strips of planes in bimowl-geom roof.rs, `Clause::Out`, `loop A/1 .. D/3 out 600`, `Curtain.blades` (`fins`, `louvres`), `frames::screen`, `Types::screen`; tests/fixtures/hall in all script checks
- Next step will use: `Climb`, `access::Raster`, `people::Traffic`
- Run: `cargo run -q -p bimowl-cli -- preview tests/fixtures/hall -o /tmp/hall.svg`
- Decision: D-152 (flat faces of 10 degrees, upright thickness; a screen is its blades)
- Open: no voids in round roofs; brackets of a facade are not modelled; faces of a dome are not read back from IFC

### phase-14/04-schedule — done (8ba5599)
- What exists: crates/bimowl-schedule (`schedule`, `Schedule { works, tasks, week, left, stands }`, `money`, `stands`, svg.rs), bimowl-cost `Share`/`shares`, price book `work` lines and `week`, `preview --week N`
- Next step will use: `Pitched` of bimowl-geom (roof.rs) for round roofs, `Curtain` for screens
- Run: `cargo run -q -p bimowl-cli -- schedule examples/tower-30 --prices examples/sample.prices`
- Decision: D-151 (the order of works is in the price book; line of balance, one crew per work)
- Open: no tool of `mcp` for it yet; no holidays, no levelling of crews; the sums equal those of `cost`

### phase-14/03-loads-of-services — done (e3e3dbb)
- What exists: `demand <use> air|water|drain|power N per person|m2|room|<furniture>` (model `Demand`, `Project::persons`), `rule duct|pipe speed max N [for T]`, crates/bimowl-services/src/loads.rs (`takes`, `carried`, `flows`, W0552)
- Next step will use: price book lines and `qto` rows per level (bimowl-cost `amount`)
- Run: `cargo run -q -p bimowl-cli -- services examples/office`
- Decision: D-150 (loads add up by the room a run serves and the shaft that feeds it; no default values)
- Open: pressure loss, circuits and heating load stay out; devices are counted by `per room`, not placed

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
