# Phase 33 history

### phase-33/01-what-the-runs-met — done (5caf65e)
- What exists: `bimowl_ceilings::{words, lines}` and `Over::field` (a strip with a little ceiling beside it); shafts.rs `stands` (what is there does), places.rs `kept` (a shaft that leaves the pieces alone comes first); casings.rs `by_casing`/`reach` (casings of two shafts meet); `Steep::there`; `clear_of` in draw/ceilings.rs
- Next step will use: `Loader` in bimowl-core/src/resolve/files.rs, `lamp` in lang/parser.rs, `Types::lamps`
- Run: `bimowl furnish evals/tasks/house-ceilings/start house.shower --pipes`
- Open: a radiator written again where one stood already stood in `works`; the note of rooms removed says so now. Lamps, switches and cables are named as not in the cost of works, not priced

### phase-33/02-files-of-lamps — done (47ea433)
- What exists: crate `bimowl-photo` (`read(&[u8]) -> Photo`: `candela(around_from_length, up)`, `beam`, `down`), crate `bimowl-math`; `Loader::bytes`, crates/bimowl-core/src/resolve/lamps.rs, `Types::photos`; E0150, W0606; `light --file`; tests/fixtures/lamps with files made by scripts/lamp-files.py
- Next step will use: `Types::photos`, `bimowl_light::Room`, `bimowl_points::lamp`
- Run: `bimowl light --file tests/fixtures/lamps/lamps/spot.ies`
- Decision: D-266
- Open: only type C is read; a negative width as a round opening, the number of 2019 and 0 degrees along an IES lamp are from what we know, not from a page read; tried on files of our own only, those of makers are with the owner

### phase-33/03-lux-from-place-to-place — done (dac5c16)
- What exists: crate `bimowl-lux` (`fields(p, g, wanted) -> Vec<Field>`: `points`, `least`, `mean`, `even`; `Closed` a room of patches, `Lamp`, `Shine`); `light --points [room]` with a map of numbers; `rule room light even` (W0607)
- Next step will use: `bimowl_lux::fields`, `Field { points, step }`, crates/bimowl-draw/src/ceilings.rs
- Run: `bimowl light tests/fixtures/lamps --points hall`
- Decision: D-267
- Open: `rule room light min` and `light` still count lamps with a file by their lumens alone, so a room of narrow spots is told darker than it is under them; each room is a closed box as high as its ceiling, slopes on the mean; not held against another program yet (06)

### phase-33/04a-curves-on-the-plan — done (b1d1f9a)
- What exists: `bimowl_lux::nets(p, g, wanted) -> Vec<(Field, Net)>`, `Net::curves(level)`, `Net::levels()`; crates/bimowl-draw/src/lux.rs, `set::View::Lux`, `draw --level L00 --lux`
- Next step will use: `Net { corner, step, across, lux }`, the floors of rooms in crates/bimowl-glb and the viewer
- Run: `bimowl draw examples/villa --level L00 --lux --png`
- Open: not part of the set of `--all`; `--tell` has no words for it (`light --points` has); stairs and voids are lit like floor

### phase-33/04b-colours-in-3d — done (0a7d720)
- What exists: crates/bimowl-glb/src/lux.rs (`write`, `STEPS`), `build --glb x.glb --lux`; web: `Light` beside `Pipes`, `#lux=1`, a scale, a room that says its lux; viewer-check `--only light`
- Next step will use: `bimowl_lux::fields`, `bimowl_photo::Photo`, `points … for … lux` in crates/bimowl-points/src/rows.rs
- Run: `bimowl build examples/villa --no-ifc --glb light.glb --lux`
- Decision: the steps are 0, 50, 100, 200, 300, 500, 750, 1000 lux for all models, so that two can be compared
- Open: the sheets are seen through all that is above them, so a building of many levels is looked at level by level; before and works have no colours of their own

### phase-33/05a-a-lamp-from-a-folder — done (6e8a575)
- What exists: crates/bimowl-cli/src/choose.rs (`run(&Wish)`, `Place::best`), `light <model> --choose <folder> --room <room> --lux <n> [--even] [--write]`
- Next step will use: `Place::hang` (a room with rows of a lamp: `Try { count, watts, field }`), `bimowl_lux::back::Closed`
- Run: `bimowl light examples/office --choose tests/fixtures/lamps/lamps --room office --lux 500 --even 0.6`
- Decision: a room is named by its name, the last word of it, or its use if only one room has that; counts are tried one by one from 0.93 of what the mean needs (D-268)
- Open: rows are what `points` makes, no other pattern; dimming is not counted; the room is taken without furniture

### phase-33/05b-glare-and-curves — done (59e32fa)
- What exists: crates/bimowl-lux/src/glare.rs (`worst`, `seen`), `Field::glare`, `light --choose … --glare 20`, crates/bimowl-photo/src/curve.rs (`svg`), `light --file x.ies -o x.svg`
- Next step will use: `Closed`, `Lamp`, `Spot`, `seen` for cases by hand; tests/fixtures/lamps
- Run: `bimowl light examples/office --choose tests/fixtures/lamps/lamps --room office --lux 500 --even 0.6 --glare 20`
- Decision: glare only where every lamp of a room has a file with a size; seats before the middle of each wall, eyes 1200 mm up; a comparison, never a check (D-009)
- Open: tried by a clean Opus on the office: right lamp in one `--choose`, but it had to type the lines, so `--glare` and the note of other levels were added after; the index of positions is from own knowledge of CIE 117

### phase-33/06a-cases-with-an-answer — done (dd6c6da)
- What exists: crates/bimowl-lux/src/tests.rs (`corner`, `a_bright_rectangle`, `a_bright_ceiling`), docs/LIGHT.md (method, cases with limits, what is left out, steps to compare)
- Next step will use: tests/fixtures/lamps, `light --points --json`
- Run: `cargo test -q -p bimowl-lux`
- Decision: only cases whose formula we wrote down ourselves; CIE 171 was not read and is not named
- Open: no case yet with walls that give back and lamps of a file together against a known answer (06b)

### phase-33/06b-held-against-another-program — done (0ca5ae2)
- What exists: scripts/light-check.py (one room, three lamps, bimowl beside Radiance), docs/LIGHT.md with the table, docs/reports/2026-12-30-phase-33-interim-2.md
- Next step will use: `light --choose` for a new live task "an office lit from a folder"
- Run: `RADIANCE=<unpacked pyradiance>/pyradiance python3 scripts/light-check.py` (a minute)
- Decision: Radiance only as a tool beside (D-269); its wheel is loaded by hand, never by check or CI
- After it: `--choose` counts for all rooms of the name (choose.rs `hang`), met while preparing the task
- Open: glare not compared (evalglare is in the same wheel); a room with a corner or columns not compared; the owner may still try DIALux by docs/LIGHT.md

### phase-33/07a-an-office-from-a-folder — done (bdf1c5c)
- What exists: `bimowl light <m> --choose <folder> [--write]` for the whole building by its rules (crates/bimowl-cli/src/choose.rs `building`), `rule room light glare max` (W0608, crates/bimowl-lux/src/lib.rs `warnings`), `points L01/meeting`, `Project::most`, task evals/tasks/office-lit with 5 runs
- Next step will use: `light --choose`, evals/runs/office-lit
- Run: `python3 scripts/eval.py office-lit`
- Decision: D-270 (light by places), D-271 (all rooms in one go; tenths of glare count)
- Open: both second runs right, but 38 and 35 calls where 25 are allowed; a row that leaves a place out at a stair is not told; the least watts win even by 4 W with 21 lamps more (the next lamp is told); `for … lux` still counts by lumens; `help lamp`

### phase-33/07b-phase-end — done (bcd8104)
- What exists: docs/reports/2026-12-31-phase-33-phase-end.md, steps of phase 34, docs/steps/phase-34/numbers.md: what the regulation of 27.11.2026 says, with articles, read in the gazette
- Next step will use: `rooms`, `walls`, `plates` of crates/bimowl-heat/src/lib.rs as a pattern, `bimowl_homes::homes`
- Run: `python3 scripts/progress.py`
- Open: files of lamps of makers from the owner; glare against another program; the regulation of 2007 is read only in annex 5/B and article 41

## Phase 33 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](../steps/phase-33/01-what-the-runs-met.md) | done | 5caf65e |
| [02-files-of-lamps](../steps/phase-33/02-files-of-lamps.md) | done | 47ea433 |
| [03-lux-from-place-to-place](../steps/phase-33/03-lux-from-place-to-place.md) | done | dac5c16 |
| [04a-curves-on-the-plan](../steps/phase-33/04a-curves-on-the-plan.md) | done | b1d1f9a |
| [04b-colours-in-3d](../steps/phase-33/04b-colours-in-3d.md) | done | 0a7d720 |
| [05a-a-lamp-from-a-folder](../steps/phase-33/05a-a-lamp-from-a-folder.md) | done | 6e8a575 |
| [05b-glare-and-curves](../steps/phase-33/05b-glare-and-curves.md) | done | 59e32fa |
| [06a-cases-with-an-answer](../steps/phase-33/06a-cases-with-an-answer.md) | done | dd6c6da |
| [06b-held-against-another-program](../steps/phase-33/06b-held-against-another-program.md) | done | 0ca5ae2 |
| [07a-an-office-from-a-folder](../steps/phase-33/07a-an-office-from-a-folder.md) | done | bdf1c5c |
| [07b-phase-end](../steps/phase-33/07b-phase-end.md) | done | bcd8104 |
