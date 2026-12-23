# Phase 10 history

### phase-10/00-autocad-opens-dxf — done (a6d756c)
- What exists: bimowl-dxf `plain` (`\U+XXXX`), plot styles, multiline style, CLASSES, more header variables; scripts/dxf-check.py `raw` (handles, plot styles, classes, ASCII)
- Next step will use: crates/bimowl-draw (`Shape::Text`, `Shape::Dim`, `text_size`), bimowl-dxf `dim_geom`
- Run: `python3 scripts/dxf-check.py examples/residential-6`
- Decision: D-077
- Open: confirmed 2026-12-22: the owner's AutoCAD 2024 opens the new residential-6 L01; the other drawings and other CAD programs are untried; labels collide (00b)

### phase-10/00b-plan-labels — done (f734250)
- What exists: crates/bimowl-draw/src/labels.rs (`Field::take`, `settle_dims`, `collisions`, `dim_text_at`), `annotate` and `spots` in lib.rs; test `labels_do_not_collide` (0 on every level of the three examples)
- Next step will use: `fn test` and `fn clash` in crates/bimowl-cli/src/main.rs, `test` in crates/bimowl-mcp/src/lib.rs, docs/AGENT-PROMPT.md, scripts/eval-live.py
- Run: `cargo test -q -p bimowl-draw`
- Decision: D-078
- Open: thin lines (grid, slab edge) may still pass under a text; sections and elevations keep the old placement; the text width in AutoCAD was estimated from one screenshot

### phase-10/01-one-verdict — done (e1158fb)
- What exists: `Finish::of`, `Finish::verdict`, `clash_lines`, `lints` in crates/bimowl-cli/src/main.rs; `--final` in CLI, MCP and `--json` (`done`, `left`); live runs haiku-3 (12 calls) and sonnet-3 (9 calls), both pass
- Next step will use: crates/bimowl-glb, crates/bimowl-render, docs/PROJECT.md renderer part
- Run: `bimowl test examples/tower-30 --final`; `python3 scripts/eval.py office-frame`
- Decision: D-079; rust-version is now 1.88 (the code already needed it)
- Open: one run per model shows the direction, not a rate; office-frame live runs now pass 3 of 6

### phase-10/01b-transfer-beams — done (6c2b614)
- What exists: crates/bimowl-structure/src/transfer.rs (`Beams::follow`, `moments`, `OnBeam`), `take_down_on`, `TakeDown::on_beams`; `Rule::measure`, `rule_measures`; clash rule for a column on a beam's line
- Next step will use: `Stair` in crates/bimowl-core/src/model/element.rs, lang/parser.rs and resolve/elements.rs, bimowl-geom, bimowl-draw `ups`, bimowl-ifc stairs, `region`
- Run: `cargo test -q -p bimowl-structure`
- Decision: D-080
- Open: shear and the floor on a transfer beam are not looked at; live agents have not used one yet (01d)

### phase-10/01ca-ramp — done (ac47fff)
- What exists: `Kind::Ramp`, `Ramp` (model/element.rs); crates/bimowl-geom/src/slope.rs (`Slope`, `Item::slope`); `Solid::lean` (bimowl-glb); `headroom`, W0520, W0521 (bimowl-lint); tests/fixtures/ramp in check.sh and CI
- Next step will use: `ElementData::Space` and `region` as models for a row of bays, `Kind::ALL`, bimowl-brief subjects, `annotate` in bimowl-draw
- Run: `cargo run -q -p bimowl-cli -- check tests/fixtures/ramp`
- Decision: D-081; 01c split into 01ca and 01cb
- Open: no "down" mark on the upper plan; walls and columns seen through a ramp in section are not hidden; not opened in Revit or AutoCAD yet

### phase-10/01cb-parking-bays — done (b62c688)
- What exists: `Kind::Parking`, `Parking` (model/element.rs); crates/bimowl-geom/src/parking.rs (`bays`, `aisle`); W0522, W0523; layer A-PRKG; `require parking >= N`; the row in tests/fixtures/ramp
- Next step will use: `ramp`, `parking`, transfer beams (`rule beam bending`), scripts/eval-live.py, the trial model described in 01b
- Run: `cargo run -q -p bimowl-cli -- qto tests/fixtures/ramp`
- Decision: D-082
- Open: docs/AGENT-PROMPT.md does not mention `ramp` and `parking` yet (01d); headroom above bays is not checked; bay sizes are our defaults, the regulation text was only read on secondary pages

### phase-10/01d-podium-example — done (9bc5df4)
- What exists: examples/podium-tower (16 levels, ramps, bays, cut corner, transfer beams) in check.sh, CI and the tests over examples; evals/tasks/podium-new; `seen_file` in scripts/eval-live.py; W0502 knows ramps; `Drawing::bounds` and section bubbles fixed
- Next step will use: bimowl-glb writer, examples/podium-tower as test model
- Run: `cargo run -q -p bimowl-cli -- test examples/podium-tower --final`
- Decision: D-083
- Open: live runs on podium-new: Sonnet 1 of 2 (the failure is a lost record, not the design), Haiku 0 of 2 (parking layout; first run also the transfer beams, before the W0504 hint named the level); `check` does not see whether a car can turn into a ramp; tower-30 reaches its stairs through the lift shaft
- Open: what such buildings still need, with estimates, is in docs/steps/phase-10/06-phase-11-plan.md

### phase-10/01e-round-outlines — done (6d50585)
- What exists: `Arc` (`between`, `edges`, `through`), `ArcEdge` (bimowl-core model/arc.rs); `arc <rise>` in `outline`, `circle … radius …`; `Item::arcs`, `Drawing::arcs`; tests/fixtures/round in check.sh and CI
- Next step will use: `Arc::new`, `WallPath`, `joins` (bimowl-geom), `Curtain`, `wall_hole`, `Arc::edges` in the IFC and DXF writers
- Run: `cargo run -q -p bimowl-cli -- qto tests/fixtures/round`
- Decision: D-084
- Open: a round floor has no round façade or edge beam yet (01f); shading in the GLB is faceted; an imported IFC keeps chords, not arcs

### phase-10/01f-curved-walls — done (6b0dc12)
- What exists: `Track` (`at`, `local`, `strip`, `points`), `WallPath::Arc`, `Project::wall_track` (bimowl-core); `arc` and `circle` for walls and railings; `bows` in ifcin recover.rs; `bends` (true arcs in plan and DXF)
- Next step will use: bimowl-glb writer, examples/podium-tower and tests/fixtures/round as test models
- Run: `cargo run -q -p bimowl-cli -- preview tests/fixtures/round -o /tmp/round.svg`
- Decision: D-085
- Open: no live agent has built a curved wall yet; no dimensions on arcs; `rooms` between curved walls see the straight way; a slab's arcs are chords after an import; elevations show slab edges dashed (D-045), also where they overhang

### phase-10/01g-curved-beams — done (7379e9e)
- What exists: `Beam::rise`, `Project::beam_track`; structure works on `Track` (spans, levers, analytical pieces); `R <mm>` labels in draw `annotate`; tests/fixtures/round with an arched edge beam
- Next step will use: `Slope` (bimowl-geom slope.rs) and its uses in IFC, GLB, section; `posts`, `take_down_on` (bimowl-structure)
- Run: `cargo run -q -p bimowl-cli -- structure tests/fixtures/round`
- Decision: D-086
- Open: twisting of curved beams is not looked at; ring beams are written in pieces

### phase-10/01h-inclined-columns — done (e8ac572)
- What exists: `Column::lean`, `Item::rake` (bimowl-geom rake.rs: `at(z)`, `edges`, `slices`), `Solid::{low,high,side}` in glb, `Body::footed` in structure, rule `push`; tests/fixtures/raking (leaning colonnade, V columns)
- Next step will use: `Slope` and `Solid::lean` for faces that fall; `Plane::exact`, `whole` in draw section.rs
- Run: `cargo run -q -p bimowl-cli -- structure tests/fixtures/raking`
- Decision: D-087
- Open: beams meet a leaning column at its head only; what holds the push is not looked at

### phase-10/01i-pitched-roofs — done (d7a9aa5)
- What exists: `Slab::pitch`, `Wall::under`; bimowl-geom roof.rs (`Roof::new`, `wall`, `Pitched`, `Face`), `Item::pitched`; `Solid::level_foot` in glb; `meets_roof` in structure; W0525; tests/fixtures/roofs (gable with an attic window, single pitch, hip)
- Next step will use: `Track` for the way, `Slope` for the straight case (geom slope.rs and all its uses)
- Run: `cargo run -q -p bimowl-cli -- preview tests/fixtures/roofs -o /tmp/roofs.svg`
- Decision: D-088
- Open: no voids or chimneys in a roof; the sideways push of a gable roof is not looked at; elevations do not cut wall heads off behind eaves

### phase-10/01j-curved-ramps — done (f9cfadd)
- What exists: `Ramp::rise`, `Project::ramp_track`; `Slope::{line, sides, arcs, winding}` in bimowl-geom; `chain` puts cut pieces together in sections; `winding` in ifcin recover.rs finds the arc again; tests/fixtures/winding
- Next step will use: `Item::worn` and the material looks (glb lib.rs `Solid`, `worn`), shots and tours, for a GLB a renderer can take
- Run: `cargo run -q -p bimowl-cli -- check tests/fixtures/winding`
- Decision: D-089
- Open: whether a car can take the bend is not checked; sections along an arc show a slight wave (some 20 mm) from the triangles; one turn at most

### phase-10/02-renderer-export — done (3eb7bba)
- What exists: `Tree` in glb.rs (storey, kind, element), `TEXCOORD_0` in metres, docs/RENDERERS.md; scripts/glb-check.js reads names, counts, volumes and image scale back against `bimowl qto`
- Next step will use: `bimowl draw --dxf` (bimowl-dxf) as the file a converter takes
- Run: `NODE_PATH=target/node/node_modules node scripts/glb-check.js examples/house`
- Decision: D-090
- Open: not opened in Twinmotion, D5 or Lumion; GLB files are larger by the texture coordinates

### phase-10/03-dwg-converter — done (3f27ed2)
- What exists: bimowl-dwg (`Converter::find`, `convert`, `version`), `draw --dwg [--converter program]`; scripts/setup-libredwg.sh, scripts/dwg-check.py (122 drawings there and back: no entity, text, dimension, hatch or element id changed)
- Next step will use: element ids as XDATA `BIMOWL` in DXF and DWG
- Run: `bash scripts/setup-libredwg.sh && python3 scripts/dwg-check.py examples/house`
- Decision: D-091
- Open: no DWG of ours was opened in AutoCAD; ODA File Converter was not run (its agreement is the owner's to accept), its arguments are from the ezdxf source; dwg2dxf warns about hatch handles in files that dxf2dwg wrote; no `dwg` in the MCP tool

### phase-10/04-autolisp — done (c14350b)
- What exists: bimowl-dxf/src/lisp.rs (`lisp(drawing, subtitle, key)`), `draw --lisp`, scripts/lisp-check.py (evaluator, 122 files equal to their DXF), docs/AUTOCAD.md
- Next step will use: nothing of this; 05 starts from the IFC (stable ids, D-011) and scripts/ids-check.py
- Run: `python3 scripts/lisp-check.py examples/house`
- Decision: D-092
- Open: not run in AutoCAD or LT; every plan lies at the project's zero, so one storey per drawing; no `lisp` in the MCP tool
- Remind the owner at the end of phase 10 (asked for): open house-L00.dwg, round-L00.dwg and house-L00.lsp in AutoCAD 2024

### phase-10/05-revit-bridge — done (ac4c89a)
- What exists: docs/REVIT.md (what arrives as what, recipe beside Autodesk's MCP preview), tests/fixtures/ids/revit.ids, scripts/revit-check.py; bimowl-ifc writes `LoadBearing` for columns (`bearing`), material colours (`colour`), balconies as FLOOR
- Next step will use: open points of all phase-10 handoffs (docs/history/phase-10.md) for the phase-11 plan
- Run: `python3 scripts/revit-check.py examples/house && python3 scripts/ids-check.py tests/fixtures/ids/revit.ids examples/house`
- Decision: D-093
- Open: nothing was run in Revit; rooms arrive as generic models; doors and windows have no material in the IFC; Autodesk's MCP preview has no tool for IFC import, its terms were not found
- Remind the owner at the end of phase 10 (asked for): open house-L00.dwg, round-L00.dwg and house-L00.lsp in AutoCAD 2024; link tower-30.ifc in Revit if there is one

### phase-10/05b-review-fixes — done (8a8dc09)
- What exists: `Storeys` (structure/lib.rs) remembers what stands at a height; one `Near` per height and room boxes in loads.rs; `clashes` skips pairs on other storeys; `warnings_on` for callers that have path and measures
- Next step will use: scripts/eval-live.py, evals/tasks/podium-new
- Run: `bimowl clash examples/tower-30`
- Decision: D-094 (building services are phase 11, productization phase 12)
- Open: tower of 119 typical storeys (19,866 elements, not in the repo), best of three, before and after: clash 4.2 → 0.4 s, structure 4.1 → 1.4 s, check 3.4 → 2.6 s; tower-30: 271 → 43, 845 → 321, 477 → 365 ms. What is left grows with the floor area; IFC of that tower takes 0.7 s (§7 asks for 2 s)

### phase-10/05c-live-runs-on-shapes — done (8ba44f3)
- What exists: evals/tasks/shapes-new (sonnet 2/2, haiku 0/2), podium-new round 3 (sonnet pass, haiku fail); `parking::short`, `rule parking aisle`, shape line in `show`; docs/reports/2026-12-22-famous-buildings.md with fixtures `savoye`, `guggenheim`
- Fixed: windows in curved walls in GLB and preview (`chords`, `band_pieces`); outer face at a terrace or without floors (`Faces`); false W0507/W0102 at a bowed front
- Next step will use: `Type` in crates/bimowl-core/src/model/project.rs, `Sides` in bimowl-geom, the takeoff in bimowl-qto
- Run: `python3 scripts/eval.py shapes-new`
- Decision: D-095 layers and facades before services; hard tasks go to Sonnet or above
- Open: partial basement, ground cut as a rectangle, W0516 on skylights (all in 05eb)

### phase-10/05da-wall-layers — done (1ecbca1)
- What exists: `Layer`, `core()`, `RoomFinish` in crates/bimowl-core/src/model/types.rs; `Takeoff.layers` (`Face`, `by_layer`), crates/bimowl-qto/src/finishes.rs; `map … layer on …` in bimowl-cost; examples/office with its own price book
- Changed: `Measure::CoreVolume`; prices, briefs and concrete totals use `Row::of_material`, so `volume` of a layered wall priced by material is that of its core
- Next step will use: `p.types.finishes`, `finishes::clear` (height to the ceiling), `Sides`/`Faces` in bimowl-geom, `types()` in bimowl-ifc/src/elements.rs
- Run: `cargo run -q -p bimowl-cli -- qto examples/office --by layer`
- Decision: D-096
- Open: finishes have no body and no weight; the order of layers in IFC does not follow the outside yet

### phase-10/05db-finishes-in-the-model — done (f654fef)
- What exists: crates/bimowl-geom/src/layers.rs (`Strip`, `Item.layers`, `layer_bodies`, `Slabs::headroom`, ceilings as `parts` of the space); `fill_wall` in bimowl-draw, layers A-WALL-LAYR and A-CLNG; `coverings`, `laid` (IfcMaterialLayerSetUsage) in bimowl-ifc; W0526 in bimowl-lint
- Changed: straight layered walls have a placement along their centre line in IFC; floor and ceiling finishes leave out slab openings
- Checked: scripts/ifc-validate.py compares ceilings in the IfcOpenShell kernel with `qto --by layer`, and body and layer usage of each wall and slab
- Next step will use: `Item.layers`, `outside()`/`Faces`, `Curtain` in bimowl-core
- Run: `cargo run -q -p bimowl-cli -- draw examples/office --section S1 -o /tmp/s.svg`
- Decision: D-097
- Open: curved layered walls have the order in their type only; finishes have no weight; our IFC import does not read coverings

### phase-10/05ea-panels — done (d6cbd19)
- What exists: `Curtain.{panels,shift,head}` and `Types::glass()` in bimowl-core; `Part.{glass,own}` and `outward()` in bimowl-geom; `Face::{Glass,Panel}` and crates/bimowl-qto/src/facade.rs (`Skin`, `facade`); `bimowl facade` and the MCP tool; W0527 in bimowl-lint
- Prices: named glass is in the wall's `glass_area` and never reported as unpriced; solid panels are (`map … layer on panel`)
- Next step will use: `wall_hole`, `Hole` and `parts` in bimowl-geom (windows), W0503 in bimowl-lint
- Run: `cargo run -q -p bimowl-cli -- facade examples/tower-30`
- Decision: D-098; step 05e is split into 05ea and 05eb
- Open: IFC still gives a curtain wall one material and one style; floor edges are not in the facade

### phase-10/05eb-ribbon-windows — done (02aa5e1)
- What exists: `type window RB height … every …`, clause `along` (`Target::Along`, `stretch`, `ribbon` in resolve/elements.rs), `Window.corner` with its post (geom), `poly::union` (ground cut to the floors), `Earth` in bimowl-structure (beside a partial basement), parapets and skylights that lie on a floor
- Next step will use: the open list below and docs/reports/2026-12-22-famous-buildings.md for the owner's choices
- Run: `bimowl preview tests/fixtures/savoye --shot approach`
- Decision: D-099
- Open: ribbons go round right-angled corners of straight walls only; a courtyard is cut out of the ground; ifc-validate on savoye reads its 28 cm round columns 0.56 % small (kernel facets, limit 0.5 %; so before this step too)

### phase-10/06-phase-11-plan — done (158fba9)
- What exists: docs/steps/phase-11/01 to 07; eval task facade-new (reference, sonnet, haiku: all pass); facade forms in docs/AGENT-PROMPT.md; phase-end report with what the owner may choose
- Next step will use: slab holes in bimowl-geom, `region`, `Project`, the lint crate
- Run: `python3 scripts/eval.py facade-new`
- Decision: none
- Open: `check` on 19,866 elements takes 3.4 s (2.6 s in 05b); AutoCAD and Revit trials by the owner; both live runs first forgot to declare the looks of the panels, the card now says so

## Phase 10 steps

| Step | Status | Commit |
| --- | --- | --- |
| [00-autocad-opens-dxf](../steps/phase-10/00-autocad-opens-dxf.md) | done | a6d756c |
| [00b-plan-labels](../steps/phase-10/00b-plan-labels.md) | done | f734250 |
| [01-one-verdict](../steps/phase-10/01-one-verdict.md) | done | e1158fb |
| [01b-transfer-beams](../steps/phase-10/01b-transfer-beams.md) | done | 6c2b614 |
| [01ca-ramp](../steps/phase-10/01ca-ramp.md) | done | ac47fff |
| [01cb-parking-bays](../steps/phase-10/01cb-parking-bays.md) | done | b62c688 |
| [01d-podium-example](../steps/phase-10/01d-podium-example.md) | done | 9bc5df4 |
| [01e-round-outlines](../steps/phase-10/01e-round-outlines.md) | done | 6d50585 |
| [01f-curved-walls](../steps/phase-10/01f-curved-walls.md) | done | 6b0dc12 |
| [01g-curved-beams](../steps/phase-10/01g-curved-beams.md) | done | 7379e9e |
| [01h-inclined-columns](../steps/phase-10/01h-inclined-columns.md) | done | e8ac572 |
| [01i-pitched-roofs](../steps/phase-10/01i-pitched-roofs.md) | done | d7a9aa5 |
| [01j-curved-ramps](../steps/phase-10/01j-curved-ramps.md) | done | f9cfadd |
| [02-renderer-export](../steps/phase-10/02-renderer-export.md) | done | 3eb7bba |
| [03-dwg-converter](../steps/phase-10/03-dwg-converter.md) | done | 3f27ed2 |
| [04-autolisp](../steps/phase-10/04-autolisp.md) | done | c14350b |
| [05-revit-bridge](../steps/phase-10/05-revit-bridge.md) | done | ac4c89a |
| [05b-review-fixes](../steps/phase-10/05b-review-fixes.md) | done | 8a8dc09 |
| [05c-live-runs-on-shapes](../steps/phase-10/05c-live-runs-on-shapes.md) | done | 8ba44f3 |
| [05da-wall-layers](../steps/phase-10/05da-wall-layers.md) | done | 1ecbca1 |
| [05db-finishes-in-the-model](../steps/phase-10/05db-finishes-in-the-model.md) | done | f654fef |
| [05ea-panels](../steps/phase-10/05ea-panels.md) | done | d6cbd19 |
| [05eb-ribbon-windows](../steps/phase-10/05eb-ribbon-windows.md) | done | 02aa5e1 |
| [06-phase-11-plan](../steps/phase-10/06-phase-11-plan.md) | done | 158fba9 |
