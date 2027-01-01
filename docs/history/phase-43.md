# Phase 43

### phase-43/02-light-thrown-back — done (HASH154)
- What exists: `Closed::open`/`spots` (bimowl-lux back.rs: light from outside goes round), `bimowl_day::{View, Pane::throws}`, `homes::sun::Near::under`, `rule room daylight min 2 [for living]`, W0632 with m2 of glass to add (`bimowl_day::warnings`)
- Next step will use: `bimowl_homes::sun` (`day`, `hours`, `Block`), the pseudo-homes of `bimowl_day::days`
- Run: `bimowl light examples/house --day living`; `RADIANCE=… python3 scripts/day-check.py [--black]`
- Decision: D-326
- Open: under a deep roof 10 % too bright (the ground there counts as open); large glass houses take seconds (podium-tower about 5 s)

### phase-43/01-sky-through-a-window — done (HASH153)
- What exists: crate `bimowl-day` (`days(p, g, wanted) -> Vec<Day>`, `Pane::gives`), `light --day [room] [--json]`, `homes::sun::Shade`/`Near` (what stands in the way), `Light.wide|item|whole|deep`, `bimowl_lux::places`, scripts/day-check.py against Radiance (means within 6 %)
- Next step will use: `Closed` of bimowl-lux back.rs with what falls through the windows; `rule room daylight`
- Run: `bimowl light examples/villa --day living`
- Decision: D-325
- Open: tower-30 takes long in a debug build (half a minute); every pane is a flat rectangle

### phase-43/00-what-the-access-runs-met — done (HASH152)
- What exists: W0005 also for a `rule ramp` that speaks of none of the ramps (`unmet` in resolve/mod.rs); `forms access`; hints for `slope` on the ramp of a paving, `on A, D`, a room split twice; `draw --site --tell` says length and slope of ramps and drives
- Next step will use: `Block::stops` of bimowl-homes sun.rs, `Light`, `net` of bimowl-lux room.rs
- Run: `bimowl forms access`, `cargo test -p bimowl-cli --test access`
- Open: `--also` refuses `where`; other rules that meet nothing are silent
