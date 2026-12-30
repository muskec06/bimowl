# Phase 32 history

### phase-32/01-what-the-runs-met — done (1998c12)
- What exists: `hanging`, `worst`, `tens`, `enough` in crates/bimowl-pipes/src/waste.rs: W0592, W0599, `seen` and `loose` ask what a pipe needs at each place; `Piece::deep` in bimowl-ceilings; a strip only takes in what the rest of the ceiling does not hide
- Hints: how far a toilet may be from its shaft where a room may lose little, a shaft that stands open is boxed in (W0529), a wall that stops at a face runs on to the axis (W0502); `forms ceilings`
- Run: `cargo test -p bimowl-pipes`, `bimowl check evals/tasks/house-ceilings/start`
- Next step will use: the hint of W0529 (crates/bimowl-lint/src/lib.rs), `CASING` there, `Shaft` in the core model
- Decision: D-258
- Open: `heat --pipes` still says one number for each level, that at the shaft

### phase-32/02-shafts-one-boxes-in — done (f9bee6e)
- What exists: `shaft … cased IW [access 600x600 [on east]]`: `Cased` in lang/ast.rs, `B::cased` in crates/bimowl-core/src/resolve/casings.rs (walls `soil.south` …, opening `soil.panel`); `Shaft::closed` in model/project.rs says whether a wall closes a side
- `check`: a note of stacks that stand open (`bare_stacks` in bimowl-lint), W0529 of a shaft in the open names the same words (`boxed`); goldens resolve/cased, err-cased
- Run: `cargo test -p bimowl-cli --test cli a_shaft_is_boxed_in`
- Next step will use: `Shaft::closed`, `bimowl_pipes::enough`, the trials of `furnish … --pipes` (crates/bimowl-cli/src/shafts.rs)
- Decision: D-260
- Open: `works` cannot say that a casing goes; a casing does not look at windows behind it

### phase-32/03-a-place-for-a-shaft — done (c03aafa)
- What exists: crates/bimowl-cli/src/places.rs (`search`, `Edit`: lines that go and come), shafts.rs (`best`, `lines`); bimowl-layout: a basin `HAND` of 450 where no other fits, `found` keeps the layouts that make do with the least
- Next step will use: `places::search`, `levels`, `taken` for a shaft for air
- Run: `bimowl furnish evals/tasks/house-ceilings/start house.shower --pipes` (5 s)
- Decision: D-263
- Open: only for a room whose furniture has lines of its own; turned parts of a grid get no places; beams were tried in no test

### phase-32/03b-a-place-for-air — done (9f38c1c)
- What exists: crates/bimowl-cli/src/places.rs (`air`, `Wanted`: name, line and place of a shaft; `levels`, `airs`), air.rs (`shaft`); layouts of rooms over 5 m2 are looked for in fewer looks (search.rs `LARGE`)
- Next step will use: bimowl_light, bimowl_points rows.rs, `rule light`
- Run: `bimowl air evals/tasks/house-air/start --shaft`
- Decision: D-264
- Open: one shaft a call; turned parts of a grid get no places; the command was not tried on a tower without shafts

### phase-32/04-lamps-left-over — done (2d05cbe)
- What exists: `rule light watts max` parsed as `Rule { kind: Lamp, measure: "watts" | "watts/m2" }`, W0605 by `bimowl_light::watts`; `bimowl_light::strong` behind the note of `light`; `Around::beams` for rows; `bimowl_air::ways` places grilles beside lamps (`Hung`, `Floor::ends()` without arguments)
- Next step will use: `bimowl light`, `rule light watts`, `air --shaft` in the live runs
- Run: `cargo test -q -p bimowl-light -p bimowl-air -p bimowl-points -p bimowl-changes`
- Decision: D-265
- Open: `map … lamp measure count` counted 0 until now (no quantity in the rows), fixed; `works` tells a changed lamp to the electrician, the cost of works still leaves lamps out; the note of `light` is not in its JSON

### phase-32/05-phase-end — done (3cc05e0)
- What exists: runs opus-3 and sonnet-3 of `house-ceilings`, opus-5 and sonnet-5 of `refit-pipes`; report, step files of phase 33
- Next step will use: `shafts::best` and the notes of crates/bimowl-pipes/src/waste.rs (`enough`), crates/bimowl-core/src/resolve/casings.rs, `bare_stacks` in bimowl-lint
- Run: `python3 scripts/eval.py house-ceilings`
- Open: files of lamps from the owner for 33/02 on; without them only our own test files

## Phase 32 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](../steps/phase-32/01-what-the-runs-met.md) | done | 1998c12 |
| [02-shafts-one-boxes-in](../steps/phase-32/02-shafts-one-boxes-in.md) | done | f9bee6e |
| [03-a-place-for-a-shaft](../steps/phase-32/03-a-place-for-a-shaft.md) | done | c03aafa |
| [03b-a-place-for-air](../steps/phase-32/03b-a-place-for-air.md) | done | 9f38c1c |
| [04-lamps-left-over](../steps/phase-32/04-lamps-left-over.md) | done | 2d05cbe |
| [05-phase-end](../steps/phase-32/05-phase-end.md) | done | 3cc05e0 |
