# Phase 15 history

### phase-15/01-homes — done (d633d27)
- What exists: crates/bimowl-homes (`homes`, `measure` -> `Size`, `same`, `strays`), `home` lines (`Project.homes`), `room_group`, `poly::without`, CLI homes.rs, `Subject::Home`, W0555/W0556, one IfcZone per home (`zones` in ifc-validate.py)
- Next step will use: `Home.rooms`/`open` as places in `Project::elements`; assets/rooms.txt groups
- Run: `cargo run -q -p bimowl-cli -- homes examples/residential-6`
- Decision: D-156 (areas by PAİY 4(1)ğ)
- Open: not in docs/AGENT-PROMPT.md (full; runs of the evals hang on it) nor an MCP tool; plaster is not taken off
