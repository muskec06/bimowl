# Phase 32 history

### phase-32/01-what-the-runs-met — done (1998c12)
- What exists: `hanging`, `worst`, `tens`, `enough` in crates/bimowl-pipes/src/waste.rs: W0592, W0599, `seen` and `loose` ask what a pipe needs at each place; `Piece::deep` in bimowl-ceilings; a strip only takes in what the rest of the ceiling does not hide
- Hints: how far a toilet may be from its shaft where a room may lose little, a shaft that stands open is boxed in (W0529), a wall that stops at a face runs on to the axis (W0502); `forms ceilings`
- Run: `cargo test -p bimowl-pipes`, `bimowl check evals/tasks/house-ceilings/start`
- Next step will use: the hint of W0529 (crates/bimowl-lint/src/lib.rs), `CASING` there, `Shaft` in the core model
- Decision: D-258
- Open: `heat --pipes` still says one number for each level, that at the shaft
