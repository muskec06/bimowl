# Phase 31 history

### phase-31/01-what-the-runs-met — done (506f8e2)
- What exists: `bimowl furnish <model> <bath> --pipes` (crates/bimowl-cli/src/shafts.rs, `bimowl_layout::layouts`): the layout whose waste hangs least low, compared with what stands, and the rooms no layout is enough for; MCP argument `pipes`
- `heat --pipes` names the four farthest pieces of waste; `forms ceilings` leads to `interiors`; the hint of a room that may not lose enough names the command
- Seen: the shower room Sonnet tried 50 times by hand has 32 layouts, 300 to 340 mm, where 150 are free: said in 0.8 s
- Not done: the edge of a strip without light stays measured to the axes, as the ceiling of a room is
- Run: `bimowl furnish evals/tasks/house-ceilings/start house.shower --pipes`
- Next step will use: `ElementData::Point`, `points` of the model (bimowl-points), looks of ceilings and walls (bimowl-finish)
- Open: it does not look for a place for a new shaft; pieces with sizes of their own are taken with the usual size

### phase-31/02a-how-bright — done (55357a8)
- What exists: crate `bimowl-light` (`rooms`, `Room::{lux, takes}`, `used`, `gives_back`), `bimowl light <model> [--lux 300] [--json]` (crates/bimowl-cli/src/light.rs)
- Three surfaces that give light to one another instead of a table of a handbook; an office agrees with a count apart from it (28.1 lx)
- Seen: one light of 1500 lm in each room leaves the living room of the villa at 30 lx and the office at 21
- Run: `bimowl light examples/villa --lux 100`, `cargo test -p bimowl-light`
- Next step will use: `count` and `USUAL` in bimowl-light, `PointItem::Ceiling` in bimowl-core/src/model/points.rs, points in bimowl-ifc and bimowl-ifcin
- Open: lit borders, floor lamps and rooms under a slope (measured under a flat ceiling)

### phase-31/02b-lamps-that-say-it — done (bea0b03)
- What exists: `type lamp SPOT lumens 600 watts 7` (`Lamp`, `Types::lamps`, names `LIGHT` and `COVE` for all others and for a metre of border), its name as a word in `points` lines (`PointItem::lamp`, `Point::lamp`, `bimowl_points::lamp`), in IFC and back (`Bimowl_Lamp`), `qto --by point`
- `bimowl light` counts them with W and W/m2 and the lit border by way of the ceiling (`used_up` = what the ceiling gives back times `used`); `rule room light min 100 for living`, W0604
- Run: `cargo test -p bimowl-light`, `cargo test -p bimowl-ifcin --test import points`
- Next step will use: `PointItem::Ceiling` (one place), `Around::middle_of` in bimowl-points, `Room::lacks` in bimowl-light
- Open: `works` does not see that only the type of a lamp changes; no price for lamps (04); no pack has a number for `rule room light`

### phase-31/03-lamps-in-rows — done (1325e0f)
- What exists: `points living: SPOT x6`, `light for 300 lux` (`PointItem::Rows`, `Rows::{Count, Lux}`): crates/bimowl-points/src/rows.rs (`grid`, `Around::rows`), in the field inside a border, round the other lamps (W0575 where they meet); the light sum moved to `bimowl_points::bright` (`Shape`)
- W0604 now says the line that is enough; plan of ceilings with one chain across and one along; from IFC back as rows of so many (`in_rows` in bimowl-ifcin/src/fitted.rs)
- Run: `cargo test -p bimowl-points rows`, `cargo test -p bimowl-draw --test ceilings rows`
- Next step will use: `Types::lamps`, `Lamp` (04: shapes and a list of lamps), `Shape::takes`
- Decision: D-255
- Open: rows do not look at beams under a ceiling nor at grilles; a room with skew walls has rows along its longest edge

### phase-31/04a-a-list-of-lamps — done (92a9fea)
- What exists: `type lamp HALO lumens 2000 watts 18 shape ring size 600` (`LAMPS`, `Lamp::{shape, size}`), `Kind::Lamp` rows in the takeoff (crates/bimowl-qto/src/lib.rs `lamps`), `bimowl_light::list`, `bimowl light --lamps [--json]`
- Plan of ceilings: `seen` (signs in their size) and a legend of types with counts; `bimowl_points::way(ring)` is how a long lamp lies; the villa has SPOT, DROP, light and cove
- Run: `bimowl light examples/villa --lamps`, `bimowl draw examples/villa --level L00 --ceilings -o c.png`
- Next step will use: `bimowl_points::{points, lamp, way}`, look `light` (glows), `lamps()` in bimowl-render/src/lamps.rs, `spots`/`hang` in render.py
- Open: a changed lamp type is no work of its own in `works`; the border light is `light` in the legend, its metres only in the list

### phase-31/04b-lamps-one-sees — done (7bf05dc)
- What exists: `bimowl_glb::{lamps, is_piece}` (crates/bimowl-glb/src/lamps.rs: spot, ring, panel, line, pendant, box at a wall; look `light` shines), in GLB, viewer, shots; `own` in bimowl-render/src/lamps.rs and `shine` in render.py: a room with typed lamps is lit by just those, by their lumens
- Run: `bimowl render examples/villa --shot lounge`, `cargo test -p bimowl-glb lamp`, `cargo test -p bimowl-render`
- Next step will use: all of phase 31 in live runs (05): `type lamp`, `SPOT x6`, `light for 300 lux`, `rule room light`, `light --lamps`
- Open: no example office by night (the office has no furniture); a light without a type has no body in 3D; from outside lamps are small squares as before

### phase-31/05-phase-end — done (3b2a2fa)
- What exists: task `house-light` with four live runs (two of them of `house-ceilings`); `forms light`; `WASH over basin` is the light the basin has, `SPOT` alone hangs in the middle, `no light` that takes nothing says so (W0575); rows keep off a hole of the slab above (`Around::open` in crates/bimowl-points/src/rows.rs)
- Next step will use: W0592 and its hints (crates/bimowl-lint, bimowl-ceilings `drops`), `furnish --pipes`, docs/FORMS.md
- Run: `python3 scripts/eval.py house-light`, `cargo test -p bimowl-points`
- Decision: D-256, D-257
- Open: whether the fixes save calls is not measured; the default lamp of a hall may still hang in the void of its stair

## Phase 31 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](../steps/phase-31/01-what-the-runs-met.md) | done | 506f8e2 |
| [02a-how-bright](../steps/phase-31/02a-how-bright.md) | done | 55357a8 |
| [02b-lamps-that-say-it](../steps/phase-31/02b-lamps-that-say-it.md) | done | bea0b03 |
| [03-lamps-in-rows](../steps/phase-31/03-lamps-in-rows.md) | done | 1325e0f |
| [04a-a-list-of-lamps](../steps/phase-31/04a-a-list-of-lamps.md) | done | 92a9fea |
| [04b-lamps-one-sees](../steps/phase-31/04b-lamps-one-sees.md) | done | 7bf05dc |
| [05-phase-end](../steps/phase-31/05-phase-end.md) | done | 3b2a2fa |
