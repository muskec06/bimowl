# Phase 25 history

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01a-what-the-runs-met](steps/phase-25/01a-what-the-runs-met.md) | done | 5202355 |
| [01b-doors-and-furniture](steps/phase-25/01b-doors-and-furniture.md) | done | 5202355 |
| [02-riser-diagrams](steps/phase-25/02-riser-diagrams.md) | done | eca299d |
| [03-stacks-and-vents](steps/phase-25/03-stacks-and-vents.md) | done | 4f580c8 |
| [04a-pipes-in-pictures](steps/phase-25/04a-pipes-in-pictures.md) | done | 6c3c0fb |
| [04b-pipes-in-renders](steps/phase-25/04b-pipes-in-renders.md) | moved to 26/04 | |
| [05a-finishes-from-ifc](steps/phase-25/05a-finishes-from-ifc.md) | done | 6c3c0fb |
| [05b-pipes-of-works](steps/phase-25/05b-pipes-of-works.md) | done | 6c3c0fb |
| [06-phase-end](steps/phase-25/06-phase-end.md) | done | 2720d20 |

## Handoff notes

### phase-25/01a-what-the-runs-met — done (5202355)
- What exists: cli options.rs (`unknown`: options the help of a command does not name are errors), `forms water|pipes|plumbing|waste`, `bimowl_pipes::seen` (waste seen in a room below), W0104 names the place in the wall where a bay ends, a door `in <wall>` has the name of its wall.
- Next step will use: `swings`, `Trial` (bimowl-lint usable), cli furnish.rs.
- Run: `cargo test -p bimowl-cli --test words`
- Open: `sill` of a window type in a dormer is not used; the forms say so now, no check does.

### phase-25/01b-doors-and-furniture — done (5202355)
- What exists: W0542 for a leaf that hits a flight over one's head (`Level::high`); a kitchen gets no table if its home eats elsewhere (cli furnish.rs `tables`); `Trial` knows radiators under a dormer; names on plans keep off the 1.80 m line.
- The new check found a door that hits the stair in our own reference of `villa-new`; mended.
- Next step will use: `Net`, `Riser`, `OnLevel` (bimowl-pipes), `Drawing`, `View` and `set.rs` (bimowl-draw).
- Run: `cargo test -p bimowl-cli --test snags one_table`
- Open: the riser of 160 without a lift inside a home: the regulation was not looked up.

### phase-25/02-riser-diagrams — done (eca299d)
- What exists: bimowl-draw `risers::sheets` (heating, water, waste; `Tree` of a level, `Column` for each source, alike levels once), `draw … --risers`, sheets 901 … in `--all`, `Drawing::free` for sheets without a scale.
- `flats-40` (39 storeys, 8 flats each) takes two A3 sheets; the test adds up all lengths on the sheets and compares them with `Net::metres`.
- Next step will use: `Riser`, `parts_of` (bimowl-pipes), `Column` (risers.rs), `heating` (bimowl-ifc runs.rs).
- Run: `cargo test -p bimowl-draw --test risers`; `bimowl draw examples/villa --risers --png`
- Open: one row of very many radiators is drawn smaller, not broken; what runs up in a shaft has no size (25/03 for waste).

### phase-25/03-stacks-and-vents — done (4f580c8)
- What exists: bimowl-pipes stack.rs (`stack`, `ends`, `OnLevel::far`), `Medium::Stack`, `Riser::low`; one `Net` for each shaft `for drain`, from its lowest level to 500 mm over the roof; W0593; `falling` in bimowl-ifc runs.rs; size, height and units at the foot of the waste diagram, vent on top.
- Waste legs fall 20 mm on a metre in parts and IFC; `b.up` of a branch is that much longer.
- Next step will use: `bimowl_pipes::parts` (`Part { id, level, medium, diameter, lines }`), `glb::write_built`, `Tree::group`.
- Run: `cargo test -p bimowl-pipes`; `bimowl heat examples/villa --pipes`
- Decision: D-232.
- Open: a tower of `flats-40` with stacks is only in crates/bimowl-draw/tests/risers.rs, its shafts would take the model over 150 lines; no offsets of a stack; upright pipes in shafts for water and heating keep their sizes by load.

### phase-25/04a-pipes-in-pictures — done (6c3c0fb)
- What exists: bimowl-glb services.rs (`write`: faint GLB, node `pipes`; `faint`, `colour`), `svg::write_services`, `build --glb --services`, `preview --services [--level | --shot]`; `Pipes` on the page (`#pipes=1`, web/viewer.mjs draws materials `pipe …` over all else); a picture and a link in the gallery.
- viewer-check has a job `pipes`; the GLB of the villa without `--services` is as large as before.
- Next step will use: `bimowl_glb::services::write` instead of `glb::write` in bimowl-render `picture`; no Blender was here to look at it.
- Run: `bimowl preview examples/villa --services -o pipes.png`

### phase-25/05a-finishes-from-ifc — done (6c3c0fb)
- What exists: bimowl-ifcin worn.rs (`rooms`: `IfcCovering` of spaces to `types.finishes`), `bimowl_geom::layers::hang`; W0602 for rooms that differ from most of their use and coverings without a material.
- Next step will use: `bimowl_changes::works` (bodies, fates), `bimowl_pipes::parts` before and after, `draw --works`.
- Run: `cargo test -p bimowl-ifcin --test import wear`
- Open: finishes under a slope come back without their drop unless a light tells it; 04b needs Blender.

### phase-25/05b-pipes-of-works — done (6c3c0fb)
- What exists: `bimowl_changes::works::pipes` (`Piped`: straight pieces with their `Fate`), `View::WorksPipes`, `draw --level L00 --works --services`, sheets `…-works-services` in `--all`; layer `P-PIPE-EXST` on drawings of works only.
- viewer-check read `&pipes=1` of a gallery link as part of the name: it reads the address properly now.
- Next step will use: scripts/eval-live.py prepare/finish; live runs by the same models as in 24/06.
- Run: `cargo test -p bimowl-draw --test works`
- Open: pipes of works are not in 3D nor on the page; 04b (pipes in renders) needs a session with Blender.

### phase-25/06-phase-end — done (2720d20)
- What exists: runs `house-pipes` opus-2, sonnet-2 (clean after 34 and 48 calls) and `refit-pipes` opus-1, sonnet-1 (33 and 48); the task `refit-pipes`; docs/steps/phase-26.
- Next step will use: `types.finishes` (bimowl-core), `finish` in resolve, `bimowl_geom::layers::hang`, `Slabs::headroom`, W0592 in bimowl-pipes, W0534 in bimowl-lint.
- Run: `python3 scripts/eval.py refit-pipes`
- Decision: D-233
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md; 25/04b goes on as 26/04
