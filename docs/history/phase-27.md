# Phase 27 history

### phase-27/01a-waste-nobody-has-to-look-for — done (03ed58b)
- What exists: `covers`, `least`, `Steep.under` (all rooms) in bimowl-pipes/src/waste.rs; `heat --pipes` says `230 mm under the slab` for each level; W0592 names all ceilings at once; the note of `check` tells rooms no ceiling can hide it in apart
- Next step will use: `furnish --dressed` (bimowl-layout/src/sets.rs `dress`), W0584, W0578, W0502 in bimowl-lint
- Run: `cargo test -p bimowl-cli --test cli waste_in_sight`
- Open: which side of a new bath would drain clear of a room is not said; the radiator that goes with its room was told already (01b)

### phase-27/01b-small-things-the-runs-met — done (5fa0ebf)
- What exists: W0541 for a piece over a hole of 800 or more in the floor (`holes` in usable.rs), W0502 `it stops 40 short of …` (`short`), `Room::low`: no curtains or pictures at a wall lower than 2000 under a slope; the forms name the window of a dormer; W0584 says that `rooms` takes no `under roof`
- Also: `Line::gaps`, `no_room` in bimowl-heat: a strip inside that belongs to no room is named instead of wool (W0578); `set_of`: a bedroom named `child…`, `kid…`, `nursery` gets a single bed
- Next step will use: the pipes found again after `works` (bimowl-pipes, bimowl-works)
- Seen: the run attic-new/sonnet-3 has a radiator over the stair, which nobody had noticed; it is never right now
- Run: `cargo test -p bimowl-lint -p bimowl-layout`

### phase-27/02-pipes-that-stand-stay — done (c52a216)
- What exists: bimowl-pipes/src/stood.rs (`before`, `here`, `risers`, `Net::thin`), `Floor::keep`, `Run` in way.rs, `Leg::size`, `Riser::size`, `Branch::apart`, `OnLevel::stood`; in the state after, parts are named `…-new` or stand
- Seen: the bathroom of `refit-pipes` opus-2 takes 38.5 m of new pipe and 12.1 m down, 53.5 and 22.7 before; the fall of waste counted as 2 % of new pipe in all works (`beyond`)
- Next step will use: `Heat.rooms` (`has`, `watts()`) in bimowl-heat, W0583, bimowl-layout `radiator`
- Run: `cargo test -p bimowl-changes --test works`
- Decision: D-240
- Open: two waste pipes side by side may still cross (27/04)

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01a-waste-nobody-has-to-look-for](../steps/phase-27/01a-waste-nobody-has-to-look-for.md) | done | 03ed58b |
| [01b-small-things-the-runs-met](../steps/phase-27/01b-small-things-the-runs-met.md) | done | 5fa0ebf |
| [02-pipes-that-stand-stay](../steps/phase-27/02-pipes-that-stand-stay.md) | done | c52a216 |
| [03-radiators-of-the-right-size](../steps/phase-27/03-radiators-of-the-right-size.md) | done | c52a216 |
| [04-pipes-that-cross](../steps/phase-27/04-pipes-that-cross.md) | done | c52a216 |
| [05-phase-end](../steps/phase-27/05-phase-end.md) | done | 8746347 |

### phase-27/03-radiators-of-the-right-size — done (c52a216)
- What exists: bimowl-heat/src/sizes.rs (`fits`, `would`), `furniture::windows` in bimowl-geom; `heat --rooms` lists what would do; W0583 says it in its hint; `check` ends with a note over twice the need
- Seen: attic-new opus-4 has 16.8 kW for 5.8; living gets two of R06 (900 W) for 1371 W, checked by hand
- Next step will use: `bimowl_pipes::parts` (lines with height), `Floor` in way.rs
- Run: `cargo test -p bimowl-heat radiators`
- Open: cooler water is only named in a note, no `site` line says how warm it is

### phase-27/04-pipes-that-cross — done (c52a216)
- What exists: bimowl-pipes/src/crossing.rs (`cross`, `crossed`), `straight` (as works compare them); `parts`, 3D and IFC have the bends
- Seen: villa 42 places where level pipes ran through each other, none now; 7 pairs still touch where one comes up to a tap, told by `heat --pipes`
- Next step will use: scripts/eval-live.py, tasks `refit-pipes`, `attic-new`
- Run: `cargo test -p bimowl-pipes pipes_go_under`
- Decision: D-241
- Open: `clash` does not look at found pipes; bends are not in the metres

### phase-27/05-phase-end — done (8746347)
- What exists: runs `refit-pipes` and `house-pipes` opus-3, sonnet-3 (clean after 21, 13, 26, 18 calls); docs/steps/phase-28; `region … east 500 south 500`; pipes keep off the face of a wall (`FACE` in bimowl-pipes/src/way.rs), uprights have their place (`feet` in crossing.rs)
- Next step will use: `bimowl_pipes::{seen, cover}`, the note `waste pipes hang in sight` in bimowl-cli/src/main.rs, crates/bimowl-cli/src/works.rs (`listed`); then `bimowl_points::points` for 28/02
- Run: `python3 scripts/eval.py house-pipes`
- Decision: D-242
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md
