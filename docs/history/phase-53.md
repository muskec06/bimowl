# Phase 53

### phase-53/00-stairs-at-the-first-go — done (HASH209)
- What exists: `railing R11 round <region> as guard` (`Clause::Around`, `Draft::round`, resolve/rails.rs `trim`); `forms stairs`; `across` in clash.rs for round walls
- Next step will use: `shots` in crates/bimowl-cli, `frame`/`shot` lines of the model
- Run: `bimowl forms stairs`, `cargo test -p bimowl-cli --test snags a_guard`
- Decision: D-363
- Open: an edge that is an arc is kept whole; the hole has to be a region or `A/1 .. B/2`; winders stay out
