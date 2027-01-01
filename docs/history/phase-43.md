# Phase 43

## Steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the access runs met | 00-what-the-access-runs-met.md | done |
| 01 The sky through a window | 01-sky-through-a-window.md | done |
| 02 Light thrown back | 02-light-thrown-back.md | done |
| 03 Hours of sun | 03-hours-of-sun.md | done |
| 04 The sheet of daylight | 04-daylight-on-a-sheet.md | done |
| 05 Lamps by day | 05-lamps-by-day.md | done |
| 06 Phase end | 06-phase-end.md | done |

### phase-43/06-phase-end — done (b09729c)
- What exists: eval `daylight-new` with two runs, docs/reports/2027-01-01-phase-43-phase-end.md, docs/steps/phase-44/, `forms site` and `forms light` say what the runs guessed
- Next step will use: runs in evals/runs/daylight-new, crates/bimowl-cost and docs/PRICEBOOK.md as the pattern of a book
- Run: `python3 scripts/eval.py daylight-new`
- Decision: D-329, phase 44 is carbon one can count
- Open: E0111 has no hint for a room split from a split one (44/00)

### phase-43/05-lamps-by-day — done (914252d)
- What exists: `bimowl_day::lamps::{year, Lamps, Lacks, HOURS, LUMENS}`, `bimowl_heat::{sky_at, LONG}`, `light --year [--hours 8-18] [--json]`
- Next step will use: `light --day`, `--sun`, `--year` in a live task
- Run: `bimowl light <model with site sun> --year`
- Decision: D-328, a report of its own; `power` and `heat --year` keep their numbers
- Open: middling days only, all lamps of a room on or off at once; no blinds, no sun straight in

### phase-43/04-daylight-on-a-sheet — done (f5a0196)
- What exists: `draw --level L00 --day` (`set::View::Day`, `lux_on`/`day_on`, layer A-LITE-DAYL, job 22), `build --glb x.glb --day` (`glb::lux::{Of, BY_DAY}`), `bimowl_day::{nets, ROUND}`, `bimowl_lux::finer`, `Net::within`; words in en, tr and de
- Next step will use: `bimowl_day::days`, `bimowl_light::Room.watts`, `site sun`
- Run: `bimowl draw examples/villa --level L00 --day -o day.svg`
- Decision: none
- Open: the sheet is not in `draw --all`, as that of lux is not

### phase-43/03-hours-of-sun — done (67ed090)
- What exists: `homes::sun::{looks, Shade::eyes/open/sun, Sun{hours, faces, when, by}}`, `bimowl_day::sun::{rooms, grounds, warnings}`, `light --sun [room] [--on 03-21,06-21] [--json]`, `rule room sun min 2 on 03-21 for living` (`Rule.on`), W0633
- Next step will use: `bimowl_day::days`, crates/bimowl-draw/src/lux.rs and crates/bimowl-glb/src/lux.rs
- Run: `bimowl light examples/villa --sun living --on 03-21`
- Decision: D-327; `homes --sun` tells the same numbers as before
- Open: no trees, no railings; report docs/reports/2027-01-01-phase-43-interim-1.md

### phase-43/02-light-thrown-back — done (863a6ca)
- What exists: `Closed::open`/`spots` (bimowl-lux back.rs: light from outside goes round), `bimowl_day::{View, Pane::throws}`, `homes::sun::Near::under`, `rule room daylight min 2 [for living]`, W0632 with m2 of glass to add (`bimowl_day::warnings`)
- Next step will use: `bimowl_homes::sun` (`day`, `hours`, `Block`), the pseudo-homes of `bimowl_day::days`
- Run: `bimowl light examples/house --day living`; `RADIANCE=… python3 scripts/day-check.py [--black]`
- Decision: D-326
- Open: under a deep roof 10 % too bright (the ground there counts as open); large glass houses take seconds (podium-tower about 5 s)

### phase-43/01-sky-through-a-window — done (545d5ae)
- What exists: crate `bimowl-day` (`days(p, g, wanted) -> Vec<Day>`, `Pane::gives`), `light --day [room] [--json]`, `homes::sun::Shade`/`Near` (what stands in the way), `Light.wide|item|whole|deep`, `bimowl_lux::places`, scripts/day-check.py against Radiance (means within 6 %)
- Next step will use: `Closed` of bimowl-lux back.rs with what falls through the windows; `rule room daylight`
- Run: `bimowl light examples/villa --day living`
- Decision: D-325
- Open: tower-30 takes long in a debug build (half a minute); every pane is a flat rectangle

### phase-43/00-what-the-access-runs-met — done (5f3c329)
- What exists: W0005 also for a `rule ramp` that speaks of none of the ramps (`unmet` in resolve/mod.rs); `forms access`; hints for `slope` on the ramp of a paving, `on A, D`, a room split twice; `draw --site --tell` says length and slope of ramps and drives
- Next step will use: `Block::stops` of bimowl-homes sun.rs, `Light`, `net` of bimowl-lux room.rs
- Run: `bimowl forms access`, `cargo test -p bimowl-cli --test access`
- Open: `--also` refuses `where`; other rules that meet nothing are silent
