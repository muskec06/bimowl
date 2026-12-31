# Phase 38 history

Older handoff notes.

### phase-38/01-what-is-built — done (49095b2)
- What exists: crate `bimowl-areas` (`areas(p, g, homes)` -> `Level{roofed, open, parts}`, `Part{what, name, usage, gross, home}`, `nameless`), `bimowl areas [--json] [--csv]`, `plot::levels`, `bimowl_homes::Shared::on` (outlines and owners -> gross m2, nested ones taken off)
- Next step will use: `Level`/`Part`, `plot::built` (the ratio), `Subject::FloorRatio` in bimowl-brief, `site` sheet in bimowl-draw/outside.rs
- Run: `bimowl areas examples/podium-tower`
- Decision: D-302 (parts add up to the level; the hole of a stair, ramp or shaft is no court)
- Open: galleries and corridors of bend, courtyard and tower-30 have no `space`
