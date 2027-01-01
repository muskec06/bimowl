# Phase 43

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
