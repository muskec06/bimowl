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
