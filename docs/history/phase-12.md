# Phase 12 history

### phase-12/01-rooms-with-doors — done (be0cae9)
- What exists: crates/bimowl-lint/src/access.rs (`access`, W0539, raster walk per level); doors in residential-6, tower-30, the start of the residential evals, docs/AGENT-PROMPT.md and docs/FORMS.md; 38 of 48 recorded runs pass as before
- Next step will use: bimowl-render render.py and `shot` lines; nothing of this step
- Run: `cargo test -q -p bimowl-lint rooms_can_be_entered`
- Decision: D-114; interiors D-112, D-113 (planned between steps)
- Finding: every finding looked at was real, no false alarm; the prompt card itself had shown rooms without doors
- Open: residential-6 has columns in the middle of its corridor and no landing in its core (now in 02d); fixture guggenheim keeps one shut room; whether a stair core itself can be left is judged only through the rooms
