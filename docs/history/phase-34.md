# Phase 34 history

### phase-34/01-what-lies-between — done (8142cbf)
- What exists: crate `bimowl-sides` (`pieces(p, g, t) -> Vec<Piece>`: `sides: [Side; 2]`, `area`, `host`; `sums`, `Names::tie`: one home, two homes, shared), `qto --by between` and the `between:` line of `show` (crates/bimowl-cli/src/between.rs)
- Next step will use: `Piece`, `Tie`, docs/steps/phase-34/numbers.md
- Run: `bimowl qto tests/fixtures/flats-40 --by between`
- Decision: `heat` keeps its own search, a test holds both together (D-272)
- Open: shafts that are no `space` read `no room`; a wall under a roof counts as `qto` measures it

### phase-34/02-minutes-of-a-type — done (2f8c00f)
- What exists: `type … fire REI 90 by "…"` (`Types::fire`, `Fire::meets/read/letters`), `rule wall fire min EI 60 [for] [between home and others] [from n storeys]` (`Project::fires`, `FireRule`), crate `bimowl-fire` (`warnings`, W0609), `FireRating` out and in, `holds` in `qto`, minutes in lists of doors and windows
- Next step will use: `bimowl_sides::pieces`, `Types::fire`, `Fire::meets`
- Run: `cargo run -q -p bimowl-cli -- check tests/fixtures/fire`
- Decision: D-273
- Open: the plan coloured by minutes is in 03b; `rule wall … for bearing` is not there; a rule between two uses says nothing where they lie open to each other

### phase-34/03a-compartments — done (c992e83)
- What exists: `bimowl_fire::compartments(p, g, t, &asked(p)) -> Vec<Compartment>` (`rooms`, `area`, `levels`, `joins`, `uses()`, `why()`), `asked_of(kind, wall)` (doors 30 less from 90 on), `rule compartment area|levels max`, `rule compartment fire min` (`Project::compartments`), W0610, command `bimowl fire [--minutes] [--all] [--json]` (crates/bimowl-cli/src/fire.rs)
- Next step will use: `Compartment::rooms`, `By` in crates/bimowl-draw/src/colour.rs, `bimowl_sides::pieces` for borders
- Run: `cargo run -q -p bimowl-cli -- fire examples/office`
- Decision: D-274
- Open: a shaft that is no `space` is taken as closed and not named; the edge of a compartment on the outside is not looked at; flats-40 takes 8 s in a debug build

### phase-34/03b-compartments-sheet — done (8f18aac)
- What exists: `draw --level L00 --fire` (`View::Fire`, crates/bimowl-draw/src/fire.rs: `sheet`, `draw`, `tags`), layers `A-FIRE-0030/0060/0090/0120/WEAK`, `bimowl_fire::weak(p, g, t)`
- Next step will use: `bimowl_lint::ways`, `People`, `bimowl_fire::compartments`; rules of the regulation in docs/steps/phase-34/numbers.md
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/fire --level L00 --fire -o fire.png`
- Open: not in `draw --all` (the whole building is asked again for each level); minutes of columns, slabs are not in the plan; no 3D by minutes

### phase-34/04a-people-and-exits — done (71f9d4e)
- What exists: `bimowl_lint::flow` (`floors(p, g) -> Vec<Floor>`: `outs` with `takes`/`carries`, `without`, `apart`; `faults`, `warnings` W0611), `rule exit stair|door max`, `rule exit count min 2 from 50 people`, `rule exit apart min` (`Project::exits`, `ExitRule`), `ways --people` (crates/bimowl-cli/src/exits.rs)
- Next step will use: `flow::floors`, `ways::{walk, foots}`, `bimowl_fire::compartments`; the sheet as crates/bimowl-draw/src/fire.rs
- Run: `cargo run -q -p bimowl-cli -- ways examples/school --people`
- Decision: D-275
- Open: a stair within a flat counts as the exit of its upper floor; what comes from above is not added at the doors of the ground floor; widths of doors are those of the opening

### phase-34/04b-ways-out — done (fdf6575)
- What exists: `rule exit dead max`, `rule exit swing max`, `rule exit protected min 1 from 5 storeys` (W0612, `bimowl_fire::stairs`), `door … into outside`, `flow::floor(p, g, level)` with `dead`, `paths`, `Exit::against`, `draw --level L01 --ways` (`View::Ways`, crates/bimowl-draw/src/flow.rs, layers `A-EGRS-WAYS/EXIT`)
- Next step will use: assets/rules/tr.bimowl, docs/RULES.md, docs/steps/phase-34/numbers.md; every `rule` of fire takes `from n storeys` and `by`
- Run: `cargo run -q -p bimowl-cli -- draw examples/school --level L01 --ways -o ways.png`
- Decision: D-276
- Open: lobbies, smoke and pressed air of stairs are not looked at; doors to stairs that open against the way are not; not in `draw --all`

### phase-34/05-rules-of-the-regulation — done (da9444c)
- What exists: `rules tr` takes the limits of fire of the regulation in force (minutes by height, walls between uses, compartments, exits, protected stairs, ways); `from 21500 high` beside `from 5 storeys` (`When::high`, `model::height`); docs/RULES.md "Fire" with articles and what the text of 2028 changes; `bimowl forms fire`; `bimowl_fire::note` where no type says minutes
- Next step will use: `flow::floors`, `geom` plans of walls and doors; JuPedSim 1.4.3 installs here by pip
- Run: `cargo run -q -p bimowl-cli -- rules tr`
- Decision: D-277
- Open: hotels, schools, shops under 5 m need 60 (told in words only); the way of 15 m where there is one way only is not a rule; basements and car parks by annex 3/C are not told apart

### phase-34/06a-people-one-by-one — done (9dff778)
- What exists: `ways <model> --jupedsim <folder>` (crate bimowl-escape: `levels(p, g) -> (json, n)`, `SCRIPT` = assets/escape.py), `flow::plan(p, g, &floor)` (rectangles one can walk on, outlines of exits), docs/FIRE.md with five floors beside JuPedSim 1.4.3; ways no longer lead over railings
- Next step will use: `g.items[i].solids` (prisms), holes of slabs, doors and windows for OBST and HOLE
- Run: `cargo run -q -p bimowl-cli -- ways examples/school --jupedsim /tmp/out`
- Decision: D-278
- Open: stairs are not walked down; people from above are not added on the ground floor; furniture is not in the way

### phase-34/06b-a-file-for-fires — done (809bad9)
- What exists: `fire <model> --fds <file> [--level L00] [--cell 200]` (crate bimowl-fds: `file(p, g, level, cell, name)`), docs/FIRE.md; a lamp on another drive of Windows is found (`choose::way`, `files::join`; `binaries` had failed there)
- Next step will use: docs/steps/phase-34/07a-flats-made-safe.md, scripts/eval-live.py, D-261 for phase 35 (sound)
- Run: `cargo run -q -p bimowl-cli -- fire examples/school --fds /tmp/school.fds --level L00`
- Decision: D-279
- Open: no file was run in FDS (not to be had here: not on PyPI, conda-forge or apt)

### phase-34/07a-flats-made-safe — done (0c28081)
- What exists: live task `residential-safe` (opus clean in 30 calls; sonnet met the brief too, but in 34 calls where 30 are allowed: a fail); `Why::Low`: a wall that leaves more than 60 mm under the slab with no beam on it joins rooms (our own office had one of 220 mm); a room drawn round the rooms of one home is of it (`Names::of(p, g, homes)`), so inner walls are not `home and others`; steps of phase 35 with numbers of the regulation on noise
- Next step will use: docs/steps/phase-34/07b-hatches-that-hold.md, `type door`, `flow.rs`, W0543
- Run: `python3 scripts/eval.py residential-safe`
- Open: hatches that hold (07b); table 3.5 of the regulation on noise as changed in 2018 is not read; the hint of C0001 still offers `height` without saying that fire needs the rest closed

### phase-34/07b-hatches-that-hold — done (2401b3d)
- What exists: `type door H50 size 500x900 sill 900 [fire EI 60 by "…"]` is a hatch: over 300 mm from the floor no way for people (`Project::hatch`), at its sill in plan, 3D, IFC both ways and the list of doors, shut in the file for FDS; `between home, lobby and others` (`FireRule.between: Option<[Vec<String>; 2]>`); the sheet of fire seats its minutes after the names of rooms (`fire::draw` lines, `fire::words`)
- Next step will use: docs/steps/phase-34/07c-phase-end.md, docs/reports/TEMPLATE.md; steps of phase 35 are written
- Run: `cargo run -q -p bimowl-cli -- draw examples/residential-6 --lists -o /tmp/lists`
- Decision: D-280
- Open: a sample price book asks as much for a hatch as for a door (each map counts by itself); the sheet of fire takes 1:200 where the plan alone has 1:100

### phase-34/07c-phase-end — done (2cf1cb7)
- What exists: phase 34 closed; docs/reports/2026-12-31-phase-34-phase-end.md; steps and numbers of phase 35 (sound)
- Next step will use: `bimowl_sides::pieces`, `Names`, `bimowl_fire::{lies, fits}` (private: move them where sound reaches them too), `fire_class` in lang/parser.rs, `FireRating` in crates/bimowl-ifc and bimowl-ifcin
- Run: `cargo run -q -p bimowl-cli -- qto examples/residential-6 --by between`
- Open: table 3.5 (steps) of the regulation on noise as changed on 31.5.2018, EN ISO 12354-1 and -2 are not read

## Phase 34 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-lies-between](../steps/phase-34/01-what-lies-between.md) | done | 8142cbf |
| [02-minutes-of-a-type](../steps/phase-34/02-minutes-of-a-type.md) | done | 2f8c00f |
| [03a-compartments](../steps/phase-34/03a-compartments.md) | done | c992e83 |
| [03b-compartments-sheet](../steps/phase-34/03b-compartments-sheet.md) | done | 8f18aac |
| [04a-people-and-exits](../steps/phase-34/04a-people-and-exits.md) | done | 71f9d4e |
| [04b-ways-out](../steps/phase-34/04b-ways-out.md) | done | fdf6575 |
| [05-rules-of-the-regulation](../steps/phase-34/05-rules-of-the-regulation.md) | done | da9444c |
| [06a-people-one-by-one](../steps/phase-34/06a-people-one-by-one.md) | done | 9dff778 |
| [06b-a-file-for-fires](../steps/phase-34/06b-a-file-for-fires.md) | done | 809bad9 |
| [07a-flats-made-safe](../steps/phase-34/07a-flats-made-safe.md) | done | 0c28081 |
| [07b-hatches-that-hold](../steps/phase-34/07b-hatches-that-hold.md) | done | 2401b3d |
| [07c-phase-end](../steps/phase-34/07c-phase-end.md) | done | 2cf1cb7 |
