# Phase 38 history

Older handoff notes.

### phase-38/01-what-is-built — done (49095b2)
- What exists: crate `bimowl-areas` (`areas(p, g, homes)` -> `Level{roofed, open, parts}`, `Part{what, name, usage, gross, home}`, `nameless`), `bimowl areas [--json] [--csv]`, `plot::levels`, `bimowl_homes::Shared::on` (outlines and owners -> gross m2, nested ones taken off)
- Next step will use: `Level`/`Part`, `plot::built` (the ratio), `Subject::FloorRatio` in bimowl-brief, `site` sheet in bimowl-draw/outside.rs
- Run: `bimowl areas examples/podium-tower`
- Decision: D-302 (parts add up to the level; the hole of a stair, ramp or shaft is no court)
- Open: galleries and corridors of bend, courtyard and tower-30 have no `space`

### phase-38/02-what-counts — done (6c7cc10)
- What exists: `rule ratio not …` (`Project::ratio`: `Uncounted{what, below, apart, most, by}`), `bimowl_areas::ratio` (`counted(p, levels, homes)` -> `Counted{left, held, most, counts}`, `plot(p, g)` -> `Built` with `counts`), lines in assets/rules/tr.bimowl
- Next step will use: `areas`, `Part.home`, `bimowl_homes::measure` (net, open), `homes --csv`
- Run: `bimowl areas examples/residential-6`
- Decision: D-303 (one number everywhere; the share for all is of what counts)
- Open: core hall and the strip north of it in residential-6 have no name; the limit of a plan is not used for the 30 percent
