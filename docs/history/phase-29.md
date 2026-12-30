# Phase 29 history

### phase-29/01-what-the-runs-met — done (17a1d05)
- What exists: `rule circuit cable max <mm>` (`Services::cable`, W0597 in `bimowl_power::warnings`), `circuits::told` for `test --final`, `not_again` in bimowl-cli/src/main.rs, hint `socket x2`
- Seen: the washer of a flat is 16.7 m from its board by hand and by W0597; `furnish` near the shaft gained nothing (7.4 m before and after) and was taken out again
- Next step will use: `Services::needs`, `bimowl_core::model::Services`, the air of `bimowl-heat`, windows of bimowl-lint
- Run: `cargo test -p bimowl-power a_board`, `cargo test -p bimowl-cli --test cli a_finished`
- Open: agents still look at `circuits` and every plan after each change

### phase-29/02-air-of-rooms — done (1826cd3)
- What exists: crate `bimowl-air` (`rooms`, `Room::{aired, riser, stale}`, W0598 in `warnings`), `rule room window min`, `rule room extract min`, `bimowl air [--json]`, both in `rules tr` / `rules de`
- Seen: `rules tr` named the ten inner baths of residential-6, which had neither window nor shaft for air; its risers are `for … air` now; flats-40 has 312 baths, 4.5 to 6.1 m from a riser
- Next step will use: `Room.{extract, shaft, duct}`, the lattice of bimowl-pipes/src/way.rs, `rule duct speed`
- Run: `cargo test -p bimowl-air`, `bimowl air examples/residential-6`
- Decision: D-249
- Open: size of an air shaft (0.60 x 0.60, PAİY 32(3)) is not checked; the air `heat` counts is another number (`rule room air`)

### phase-29/03-ways-of-extract — done (f16d485)
- What exists: `bimowl_air::{ways, passed, untold}` (`Floor.legs` with flows, `Stack.up`, `Ways::{size, metres}`), W0599, `Cables::ducts` in bimowl-pipes/src/way.rs, `cover_at` (roof over a place), ways in `bimowl air [--json]`
- Seen: flats-40 with 40 m3/h a bath: 73.7 m of duct a storey through walls (117.5 over doors only); its riser of 900 mm is too narrow from L17 up at 3 m/s
- Next step will use: `Floor.legs`, `Stack`, `bimowl_pipes::Line`, `heating` in bimowl-ifc/src/runs.rs as the pattern
- Run: `cargo test -p bimowl-air`, `bimowl air <model>` with `rule room extract min 40 for bath`
- Decision: round ducts by speed alone, 3 m/s where no rule says so; walls not of concrete may be gone through, at ten times the price of a free metre
- Open: beams, fire dampers, pressure; a shaft shared with kitchens is not told (PAİY 29(6))

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](../steps/phase-29/01-what-the-runs-met.md) | done | 17a1d05 |
| [02-air-of-rooms](../steps/phase-29/02-air-of-rooms.md) | done | 1826cd3 |
| [03-ways-of-extract](../steps/phase-29/03-ways-of-extract.md) | done | f16d485 |
| [04a-sheets-ifc-and-quantities](../steps/phase-29/04a-sheets-ifc-and-quantities.md) | done | ff9188e |
| [04b-ducts-of-works](../steps/phase-29/04b-ducts-of-works.md) | done | de7393a |
| [05-phase-end](../steps/phase-29/05-phase-end.md) | done | 1caeec8 |

### phase-29/04a-sheets-ifc-and-quantities — done (ff9188e)
- What exists: `bimowl_air::{parts, parts_of, Part}` as rows of `qto`, IfcDuctSegment (`extract` in bimowl-ifc/src/runs.rs), layer M-HVAC-EXHS (`extract` in bimowl-draw/src/pipes.rs), look `duct extract` in 3D, `show <model> 'L02/duct/*'`; residential-6 has 22 of them
- Round trip: the set `Bimowl_Shaft` of a shaft for air says the rules its ducts are found by (`AIR_RULES`), so an IFC of ours finds the same ones
- Next step will use: `bimowl_pipes::stood`, bimowl-changes/src/electric.rs as the pattern, bimowl-draw/src/risers.rs
- Run: `bimowl draw examples/residential-6 --services --level L02 -o a.svg`
- Decision: a model with `works` has no found ducts until 04b, so that none is priced twice
- Open: no fan and no grille in the IFC; ducts found are not in `clash`

### phase-29/04b-ducts-of-works — done (de7393a)
- What exists: ducts in `Laid` of bimowl-changes/src/works.rs (what stands, comes down, is new; takeoff, cost, plan and 3D of works), crates/bimowl-draw/src/airs.rs (`draw --risers`, sheet `air`)
- Seen: a new bath in the refit adds one duct and prices none that stands, as long as sizes stay the same
- Next step will use: `evals/tasks/house-power` as the pattern of a task, scripts/eval-live.py
- Run: `bimowl draw examples/residential-6 --risers -o out`, `cargo test -p bimowl-changes --test works a_new_bath`
- Decision: a duct that gets too thin for what joins it comes down and is new, as it has another size
- Open: new ducts do not prefer the ways of old ones (pipes do, `stood`); no fan and no grille in the IFC, as no line of the model names one

### phase-29/05-phase-end — done (1caeec8)
- What exists: task `house-air` with its reference run; runs opus-1, sonnet-1 of it and opus-4, sonnet-4 of `house-pipes` (clean after 31, 30, 27 and 34 calls); docs/steps/phase-30; docs/reports/2026-12-30-phase-29-phase-end.md
- Mended: `looks` in bimowl-homes/src/area.rs gives a window to the nearest room, also to one that no rule or home names
- Next step will use: `Runs::Duct` and the lattice in bimowl-pipes/src/way.rs, the lint of W0542, `not_again` and the line for circuits of `test --final` in bimowl-cli/src/main.rs
- Run: `python3 scripts/eval.py house-air`
- Decision: D-250
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md
