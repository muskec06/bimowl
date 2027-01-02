# Phase 52

### phase-52/00-round-rooms-and-curved-fronts — done (HASH204)
- What exists: `in <wall> facing ne` for doors, windows, openings (`Clause::Facing`, `Target::Facing`, `resolve/facing.rs`: `find`, `turn`, `in_parts`); E0111 names the parts of a wall; `forms shapes`
- Next step will use: `finish` in `resolve/elements.rs` (where `facing::turn` is called), `carried` in bimowl-structure
- Run: `cargo run -q -p bimowl-cli -- forms shapes`
- Decision: D-358
- Open: doors that open `into` a room are not aimed by `facing`; no `facing` for the leaf of a railing
