# Phase 26 history

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01a-finishes-where-one-means-them](../steps/phase-26/01a-finishes-where-one-means-them.md) | done | 628fc4d |
| [01b-works-that-cost-what-they-cost](../steps/phase-26/01b-works-that-cost-what-they-cost.md) | done | 628fc4d |
| [01c-small-things-the-runs-met](../steps/phase-26/01c-small-things-the-runs-met.md) | done | 628fc4d |
| [02-pipes-of-works-in-3d](../steps/phase-26/02-pipes-of-works-in-3d.md) | done | d6f0ed7 |
| [03a-pipes-and-beams](../steps/phase-26/03a-pipes-and-beams.md) | done | d6f0ed7 |
| [03b-stacks-that-move-aside](../steps/phase-26/03b-stacks-that-move-aside.md) | done | 3f09d2c |
| [04-pipes-in-renders](../steps/phase-26/04-pipes-in-renders.md) | done | 3c6b229 |
| [05-rooms-under-a-roof](../steps/phase-26/05-rooms-under-a-roof.md) | done | 3c6b229 |
| [06-phase-end](../steps/phase-26/06-phase-end.md) | done | dfe16d7 |

### phase-26/01a-finishes-where-one-means-them — done (628fc4d)
- What exists: `finish hall levels L00 ceiling board drop 230`, `finish house.hall floor oak` (`FinishOn`, `wear_rooms` in core `resolve/mod.rs`; `Types.rooms`)
- Next step will use: `Project::worn(room)` is what a room wears, `Project::finished()` whether any does; never look into `types.finishes` by use again
- Run: `bimowl heat <model> --pipes`: `bimowl_pipes::{seen, cover, may}` give the line that hides waste, or say that `rule room height` forbids it
- Decision: D-234
- Open: `may` counts the clear height without beams; walls of one side of a room still wear one thing

### phase-26/01b-works-that-cost-what-they-cost — done (628fc4d)
- What exists: `coats` in `bimowl-changes/src/works.rs` (share of each face of each room that goes or is new); `L00 finish hall: ceiling board` in `bimowl works`; unpriced things in one line; `Loaded.along` (pieces gone with their room) as a note of `check`
- Next step will use: `Works.down/new/pipes` as before; `Works.t.layers` has faces of rooms that stand
- Run: `cargo test -p bimowl-cli --test cli a_new_ceiling`; `refit-pipes` costs 46,916 instead of a screed too many
- Decision: D-235
- Open: a drop changed by 10 mm is a new ceiling; the IFC status of rooms does not tell new ceilings

### phase-26/01c-small-things-the-runs-met — done (628fc4d)
- What exists: `forms` says a page once; `draw --risers -o r.svg` writes `r-heating.svg` …; `draw --furniture` is answered; `services` points at `heat --pipes` where drains are found; `Field::told` keeps sizes of pipes off names
- Next step will use: `Works.pipes` and `pipes::tell` as they are
- Run: `bimowl draw <model> --level L01 --works --services --png`
- Open: some sizes stand outside the building, by its dimensions, where there is no room inside

### phase-26/02-pipes-of-works-in-3d — done (d6f0ed7)
- What exists: `build --glb x.glb --works --services` (`bimowl_glb::works::write(p, g, services)`, `piped`): pipes that stand grey, go yellow, new red in a faint building; `Pipes` beside `Works` on the page; `show 'L00/pipe/*'` (`found_pipes` in the CLI): what it carries, from where, rooms
- Next step will use: `Piped { fate, id, diameter, line }` with heights over ground; `bimowl_pipes::parts` for lines against beams
- Run: `node scripts/viewer-check.mjs --only pipes`; `scripts/glb-check.js` validates both views of a model with works
- Open: `show` finds pipes only when the pattern has the word `pipe`; the plan on the page has no pipes of works yet

### phase-26/03a-pipes-and-beams — done (d6f0ed7)
- What exists: `beams`, `through` in `bimowl-pipes/src/waste.rs`: beams cost 50 times their width on the way under a slab (`Floor.beams` in `way.rs`), 150 mm beside them too; W0594 names the beam and the ceiling that lets the pipe pass under it
- Next step will use: `stack::stack`, `stack::ends` (W0593); `Riser` has one place `at` for both of its levels
- Run: `cargo test -p bimowl-pipes waste_goes_round`
- Open: found pipes for heating and water lie on the floor and meet no beams; written pipes are looked at by `clash`; no example has a drain under a beam

### phase-26/03b-stacks-that-move-aside — done (3f09d2c)
- What exists: `stack::aside`, `waste::feet`, `Net.onto` in `bimowl-pipes`: homes over a garage need `shaft soil … levels L01..RF for drain` and `shaft pit … levels B1..L01 for drain`; `heat --pipes` and riser diagrams say `soil > pit`
- Next step will use: `bimowl_pipes::parts` as it is; the pipe between two stacks is one of `pit`
- Run: `cargo test -p bimowl-pipes a_stack_moves_aside`
- Decision: D-236
- Open: a second vent at the bend is not there; both stacks have a vent of their own over the roof even where the lower one could join

### phase-26/04-pipes-in-renders — done (3c6b229)
- What exists: `render --shot garden --services` (`bimowl_render::pipes`, pipes.py): the building seen through, pipes and radiators in the colours of the plans; shot `garden-pipes` of the villa in gallery.json
- Next step will use: scripts/gallery.py `asked(shot)`: `<shot>-pipes` asks for it
- Run: `bimowl render examples/villa --shot garden --services --draft` (Blender by scripts/setup-blender.sh works in the container too)
- Decision: D-237
- Open: only from outside; works on a building that stands have no such picture; 74 s for one on 4 cores

### phase-26/05-rooms-under-a-roof — done (3c6b229)
- What exists: W0595 (`heights` in usable.rs, `Trial::low`): beds, wardrobes, basins, seats under a slope; `furnish` says why a piece was left out (`Room::why`: slope, walls, or `it fits without desk`)
- Next step will use: the runs of `attic-new` replay as before (1 of 7)
- Run: `cargo test -p bimowl-lint -p bimowl-layout slope`
- Decision: D-238
- Open: the `sill` of a window type in a dormer stays unused, on purpose; tables and desks count by their chairs

### phase-26/06-phase-end — done (dfe16d7)
- What exists: runs `refit-pipes` opus-2, sonnet-2 (clean after 28 and 105 calls) and `attic-new` opus-4, sonnet-4 (39 and 40); docs/steps/phase-27
- Next step will use: `bimowl_pipes::{seen, Seen, cover, may}`, W0592 in bimowl-pipes, the note of `check`, `heat --pipes` in bimowl-cli/src/heat.rs
- Run: `python3 scripts/eval.py refit-pipes`
- Decision: D-239
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md
