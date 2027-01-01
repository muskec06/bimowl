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

### phase-38/03-shares-of-homes — done (b573d8b)
- What exists: `unit … with …`, `shares N by gross|net|equal` (`Project::units`, `shares`), `bimowl_areas::units` (`units(p, g, levels, homes)` -> `Units{list, common}`, `shared_out`), `areas --units [--csv]`
- Next step will use: `areas`, `ratio::counted`, `units` for the sheet; `lists.rs` (tables), `set.rs` (--all), assets/sheets.txt (words)
- Run: `bimowl areas examples/residential-6 --units`
- Decision: D-304 (common area by gross with balconies and stores; shares are a proposal)
- Open: a store inside a home counts with it; shares by the prices of a book are not there

### phase-38/04-the-sheet-of-areas — done (261df3f)
- What exists: `bimowl_draw::areas` (`list(p, g)` -> `List`, `asked(p)`, `Flow` lays blocks in columns, `place` finds room for a text), `Part::outlines`, `bimowl_areas::uses`, `draw --areas`, in `--all` by `asked`
- Next step will use: `lists::Sheet` (paper mm, tables), `section::section_on`, `Layer`s of types, `bimowl_heat` U-values
- Run: `bimowl draw examples/residential-6 --areas --png`
- Decision: none lasting; the storeys share the scale of the largest one, up to 1:50
- Open: walls of alike storeys are drawn from the first; no `--tell` for this sheet

### phase-38/05-walls-and-roofs-1-20 — done (7f9caf2)
- What exists: `bimowl_draw::detail` (`lists(p, g, only)`, `types`, `Pieces` = heights kept and moved down, `named` = words beside), `section::strip` (what a plane cuts, without levels and axes), `draw --detail <type|all>`
- Next step will use: `Pieces`, `strip`, `middle`; `Item::parts` of windows (frame, panes) for sill, head and jamb
- Run: `bimowl draw examples/villa --detail EW --png`
- Decision: D-305 (a cut of the section; in no set by itself)
- Open: a wall is cut once, where its lowest storey has a window; windows are outlines only; earth looks like other stuff

## Phase 38 steps

| Step | File | Status |
| --- | --- | --- |
| 01 What is built | 01-what-is-built.md | done |
| 02 What counts | 02-what-counts.md | done |
| 03 Shares of homes | 03-shares-of-homes.md | done |
| 04 The sheet of areas | 04-the-sheet-of-areas.md | done |
| 05 Walls and roofs at 1:20 | 05-walls-and-roofs-1-20.md | done |
| 06 Where parts meet | 06-where-parts-meet.md | done |
| 07 Earth, cars and trees | 07-earth-cars-trees.md | done |
| 08 Phase end | 08-phase-end.md | done |

### phase-38/07-earth-cars-trees — done (bbb5cd9)
- What exists: `bimowl_areas::sums` (`dug`, `cars`, `trees`, `warnings`), `Project::quotas` (`Quota`, `QuotaOf`), `site.pit` (`Pit`), statements `site pit`, `rule cars`, `rule trees`; `areas` and `draw --areas` end with them; bays may lie on the plot (`parking::Yard`)
- Next step will use: the phase's reports and the list of what is open
- Run: `bimowl areas examples/podium-tower`
- Decision: D-306 (`rules tr` has the trees and no cars)
- Open: OY annex 1 not read; the pit of a lift, tanks and pools are not dug; trees count by coverage, not by the ground floor

### phase-38/06-where-parts-meet — done (d9ba599)
- What exists: `detail/joint.rs` (`sheet` = strip through the first pane with the frame parts of `Item`, up to the floor above; `jamb` = the plan, turned and cut to a box), `detail::windows`, `draw --detail <window type>`; `all` draws both kinds
- Next step will use: nothing of it; 38/07 is earth, cars and trees: `section.rs`, `outside.rs`
- Run: `bimowl draw examples/villa --detail W18 --png`
- Decision: none (D-305 holds: a note says what is usual and what is missing)
- Open: skylights and windows in leaning walls have no sheet; no sizes on the joints

### phase-38/08-phase-end — done (50b3801)
- What exists: `evals/tasks/ratio-new` (reference and two runs), topic `areas` of `forms`, `clash::across` (a wall under a beam that crosses it), bays in `tell::site`, several rows of `site trees` on a side (`APART`); report docs/reports/2026-12-31-phase-38-phase-end.md
- Next step will use: the owner's choice of phase 39 (the report lists three)
- Run: `BIMOWL=target/debug/bimowl python3 scripts/eval.py ratio-new`
- Decision: D-307 (a wall that crosses under a beam is no clash)
- Open: a landing called `stairs` leaves the ratio unnoticed; no way for cars from the street to bays on the plot
