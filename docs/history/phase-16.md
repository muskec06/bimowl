# Phase 16 history

### phase-16/01-size-before-shape — done (4305848)
- What exists: `bimowl_brief::eval::size` (hint under a cost over the budget: floor against rooms asked for); W0557 (`dark_balconies` in crates/bimowl-lint/src/lib.rs); `schedule` and `people` in bimowl-mcp; the prompt sizes a new building before it is drawn; `unnumbered` in resolve/rooms.rs (`bedroom-2` is a bedroom); `bimowl_homes::home_of` (two bedrooms in one `rooms` line belong to their home; they were lost before).
- Six live runs: wing-new at 1.6 to 1.9 M of 2 M in all four (3.6 M once before), Sonnet 2/2, Haiku 1/2; homes-new Haiku 1/1 in 16 calls, Sonnet 0/1 (33 calls of 30).
- Next step will use: footings in crates/bimowl-core/src/resolve/footings.rs, W0550/W0551 in crates/bimowl-structure/src/presize.rs
- Run: `python3 scripts/eval.py wing-new homes-new`
- Decision: D-165
- Open: Sonnet writes the whole file again instead of using `edit` and asks for `check` and `clash` after `test --final`

### phase-16/02-depths-and-punching — done (9fb110b)
- What exists: `deep` on `footing … under` (`Footing::deep`, stems in crates/bimowl-geom/src/footings.rs, `Item::soles`); no footing over a floor of a lower level (resolve/footings.rs); W0558 (`soil::steps`, `rule footing slope`); punching (crates/bimowl-structure/src/punch.rs, `rule slab punching`, reported as W0518); `TakeDown::on_rafts`; every step of a slope is ground (`Earth`).
- tests/fixtures/halfcellar agrees with a hand calculation; roofs of tower-30 and residential-6 got beams, the raft of the tower 2200 of margin.
- Next step will use: `Pitched` in crates/bimowl-geom/src/roof.rs, `Item::voids`
- Run: `target/debug/bimowl structure tests/fixtures/halfcellar`
- Decision: D-166
- Open: columns on pads and rafts are not checked for punching; a strip does not step down to a deeper one by itself (W0558 says so)

### phase-16/03a-holes-in-roofs — done (b751fd2)
- What exists: `window SK9 at B/2 [in roof]` (`Window::lies`, `Body::Skylight` and `slab_under` in resolve/elements.rs; crates/bimowl-geom/src/skylight.rs); voids in falling and round slabs (`Pitched::cut`, `Pitched::whole` in roof.rs); `Part::faces` for frames and panes in a slope; W0559 (`bent_skylights` in crates/bimowl-lint/src/lib.rs); plan, section, elevation, IFC out and back (`upright` in crates/bimowl-ifcin/src/import.rs).
- tests/fixtures/skylights agrees with a hand calculation and IfcOpenShell. check.sh now runs the briefs of the examples as CI does (residential-6 was over its budget after 02).
- Next step will use: crates/bimowl-geom/src/rake.rs, `leans::wall`, E0110 in `leans` of resolve/elements.rs, `Part::faces`
- Run: `target/debug/bimowl draw tests/fixtures/skylights --all -o /tmp/sk`
- Decision: D-167
- Open: `homes` counts no daylight from skylights; the SVG preview shows the joints of the pieces a roof is cut into

### phase-16/03b-openings-in-leaning-walls — done (7a9b455)
- What exists: `Tilt::piece` and `less` in crates/bimowl-geom/src/leans.rs (`less`: the wall as exact pieces around its holes), `Item::holes`, `Part::rakes`, `in_leaning` in crates/bimowl-geom/src/lib.rs; W0503 at every height of a leaning wall; plan at the cut, section, elevation, IFC out and back (`slanted` in crates/bimowl-ifcin/src/import.rs).
- tests/fixtures/leaning (window, door, opening) agrees with a hand calculation and IfcOpenShell, round trip without a difference.
- Next step will use: plan drawings in crates/bimowl-draw/src/lib.rs, `Earth` and site elements
- Run: `target/debug/bimowl draw tests/fixtures/leaning --all -o /tmp/ln`
- Decision: D-168
- Open: round leaning walls take no openings (E0110); the preview shows joints of the pieces a wall is cut into

### phase-16/04-outside-on-plans — done (71c5210)
- What exists: `outside.rs` in bimowl-draw (`site` the plot sheet, `add` garden under the ground-floor plan, `garden` part and scale for coloured sheets, `below` stair from the storey below), layers C-PROP C-ROAD C-BLDG L-PVMT L-POOL L-TREE A-OVHD, `Drawing.within`, `poly::both`
- Goldens: house-L00 has its plot and street, nothing else moved; tower-L05 lost 4 lines, the crosses over its two stairs (a well with a stair has none)
- Next step will use: `draw --site`, also in `--all` when the model has `site ground`; the report is the phase report
- Run: target/release/bimowl draw examples/villa --site -o site.svg
- Decision: D-169
- Open: a tree at the edge of a full sheet may be cut by it

### phase-16/05-phase-end — done (4ea6c4f)
- What exists: agent task villa-new (villa with pool, trees and skylight) with a reference and two live runs, third runs of homes-new; W0560 columns on the highest level that carry nothing (`bare_columns` in crates/bimowl-lint/src/lib.rs); `stats` counts pools and terraces; pool and paving in `forms site`; the word skylight in the prompt; docs/steps/phase-17/ 01 to 07
- Next step will use: `ways` and crates/bimowl-lint/src/access.rs (doors, rooms), `bent_skylights`, runs homes-new/haiku-3 and villa-new/haiku-1
- Run: `python3 scripts/eval.py villa-new homes-new`
- Decision: D-170 (what phase 17 is)
- Open: docs/RELEASE.md (owner); AutoCAD, Revit and phone trials (owner)

## Phase 16 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-size-before-shape](../steps/phase-16/01-size-before-shape.md) | done | 4305848 |
| [02-depths-and-punching](../steps/phase-16/02-depths-and-punching.md) | done | 9fb110b |
| [03a-holes-in-roofs](../steps/phase-16/03a-holes-in-roofs.md) | done | b751fd2 |
| [03b-openings-in-leaning-walls](../steps/phase-16/03b-openings-in-leaning-walls.md) | done | 7a9b455 |
| [04-outside-on-plans](../steps/phase-16/04-outside-on-plans.md) | done | 71c5210 |
| [05-phase-end](../steps/phase-16/05-phase-end.md) | done | 4ea6c4f |
