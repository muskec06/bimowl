# Phase 22 history

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01a-what-the-runs-met](steps/phase-22/01a-what-the-runs-met.md) | done | c3b40a2 |
| [01b-areas-on-plans](steps/phase-22/01b-areas-on-plans.md) | done | 1e4e920 |
| [02-looks-from-an-ifc](steps/phase-22/02-looks-from-an-ifc.md) | done | 52cf89a |
| [03a-gutters](steps/phase-22/03a-gutters.md) | done | 8eb3db3 |
| [03b-flat-roofs](steps/phase-22/03b-flat-roofs.md) | done | e233e3f |
| [04a-dormers](steps/phase-22/04a-dormers.md) | done | 68095ac |
| [04b-rooms-under-a-slope](steps/phase-22/04b-rooms-under-a-slope.md) | done | 914c74b |
| [05a-heat-by-room](steps/phase-22/05a-heat-by-room.md) | done | c72f273 |
| [05b-radiators](steps/phase-22/05b-radiators.md) | done | 9bfbf40 |
| [05c-walls-up-to-a-roof](steps/phase-22/05c-walls-up-to-a-roof.md) | done | 9bfbf40 |
| [06-phase-end](steps/phase-22/06-phase-end.md) | done | 9043fe8 |

## Handoff notes

### phase-22/01a-what-the-runs-met — done (c3b40a2)
- What exists: `rule stair … for home` (lint/limits.rs `inner`; `rules tr`: width and landing 1000), core rooms.rs `edges_along` (a door between rooms with corners), brief eval.rs `halves` (the `home … joins` line), `furnish --as` for the rooms of its uses, `preview -o x.png`, `forms sheets`; cli/tests/snags.rs holds each
- Next step will use: homes/area.rs (`Size.rooms`, `measure`), qto rows of spaces, draw/lib.rs labels, tell.rs, lists.rs
- Run: `cargo test -p bimowl-cli --test snags`
- Decision: a line of the model for all stairs holds inside homes too, before the one of the pack
- Open: steps inside a home stay at 160 without a lift: the article makes no exception; read in the text of 2017, later changes not seen

### phase-22/01b-areas-on-plans — done (1e4e920)
- What exists: homes `nets` (net area of every space, by the measure `homes` uses), qto `net_area`, IFC `NetFloorArea` beside `GrossFloorArea`; plans, coloured plans, lists, room sheets and `--tell` say the net one; cli/tests/areas.rs holds homes, words and IFC of the villa against each other
- Next step will use: ifc/elements.rs (`colour`, constituents of doors), ifcin/import.rs (`finish`, `worn`), core `Worn`, glb/lib.rs (what a part shows)
- Run: `cargo test -p bimowl-cli --test areas`
- Decision: D-210
- Open: a brief's `area` stays the outline as drawn, `net_area` is the word for the other; 22/02 idea: a property set of the type with IfcPropertyReferenceValue to the material of the look

### phase-22/02-looks-from-an-ifc — done (52cf89a)
- What exists: types with a `look` write the property set `Bimowl_Looks` (ifc/elements.rs `looks`, `matter`); ifcin/looks.rs reads it, colours of materials and of bodies of other tools; geom/dress.rs gives read bodies layers and sides; the villa's IFC grows by 0.2 %
- Next step will use: geom roofs (`pitched`), core `site`/openings for relations, draw plans, qto, price books
- Run: `cargo test -p bimowl-ifcin looks`
- Decision: D-211
- Open: panes of a window side by side are not read back (one pane instead); pieces are not read at all; other viewers show the material, not the look; leaning and curved walls show their outer look on both sides

### phase-22/03a-gutters — done (8eb3db3)
- What exists: `type drain`, `drain R100 on house [at A, C]`, `Kind::Drain` (`model::Drain{roof,part,side,ends}`); core model/drain.rs (`eaves`, `serve`, `takes`, `RAIN`), resolve/drains.rs (`drained`, `beneath`: walls, columns and what opens under a low side), geom/drains.rs, lint/rain.rs W0579 W0580, layer P-STRM, IFC `GUTTER`/`DOWNPIPE` in a STORMWATER system
- Next step will use: `Body::Drain`, `Side`, `beneath` for outlets at an edge of a flat roof; geom `foot` for their pipes; `DrainPart` gets outlet and overflow
- Run: `cargo test -p bimowl-cli --test drains`
- Decision: D-212
- Open: gutters and downpipes are not read back from an IFC (W0602 says so); a gutter's falls are not told; a dome has none

### phase-22/03b-flat-roofs — done (e233e3f)
- What exists: `drain R100 on plate to north [at B, D] [overflow south] [fall 2]`, `… into riser`; `DrainPart::{Outlet,Overflow}`, `Drain.side: Option<Look>` (`None`: down a shaft), model/drain.rs (`edge`, `cells`, `outlet_takes`), resolve/drains.rs (`Ways`, `rim`, `beside`), W0581 W0582, arrows with percent on plans (`draw::falls`), IFC `ROOFDRAIN`; villa and residential-6 drain
- Next step will use: `Pitched::whole`, `Face`, `eaves()` for a dormer's low sides
- Run: `cargo test -p bimowl-cli --test drains`
- Decision: D-213
- Open: the wedge of screed is not modelled; an overflow is a body on the parapet, not a hole in it; roofs of the other examples have no drains

### phase-22/04a-dormers — done (68095ac)
- What exists: `dormer W15 on house to south at B, C width … height … window F12 [gable 60 | fall 15] [inset …]`: core `model/dormer.rs` (`Dormer`, `Shape`), `resolve/dormers.rs` (roof, front, cheeks, window, hole), geom `Roof::dormer`/`cheek`, draw `dormers.rs` (`Outs`), fixture tests/fixtures/dormers
- Next step will use: `Slab.dormer`, `Wall.dormer` (name of its roof), `Shape::under(u, v)` (underside of the small roof), `Pitched::underside(q)`
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/dormers --elevation south --png -o /tmp/s.png`
- Decision: D-214 (expanded into kinds there are; carries nothing itself)
- Open: an elevation shows walls under a roof as boxes up to its ridge (as before this step); an IFC read back has the parts, not the `dormer` line; REVIT trial of the fixture not done

### phase-22/04b-rooms-under-a-slope — done (914c74b)
- What exists: geom `loft.rs` (`Item.loft`: pieces from the floor to a plane each; `Item::top`, `Item::higher(h)`), homes `highs`, `Size.low`, `aloft` (windows of dormers and gables on the level of the roof), qto `HighArea`, `Project::headroom`, heat `under_a_roof`
- Next step will use: heat `envelope_of` (`walls`, `plates`, `Room`) by room; `Item::net_volume` of a room for its air
- Run: `cargo run -q -p bimowl-cli -- homes tests/fixtures/dormers`
- Decision: D-215
- Open: a room read back from an IFC is as high as on the average (no `high_area`); wall and ceiling coats of `finish` still end at the storey; round roofs do not count

### phase-22/05a-heat-by-room — done (c72f273)
- What exists: `bimowl heat --rooms [--json]`: crate heat `rooms.rs` (`need(p, g, envelope, at, net)` → `Heat { at, rooms: Vec<Need> }`, `Need::watts`), `Envelope.between` and `.beside` (to unheated and to open rooms), `Line.rooms` (m2 before each room), `site cold -12`, `Project::least(measure, usage)` for `rule room temperature|air min`; a floor over air has the limit of roofs; MCP `heat` has `rooms`; villa has `site cold 0`
- Next step will use: `need` for W0583, `PiecePlace`, `furniture::stand`
- Run: `cargo run -q -p bimowl-cli -- heat examples/villa --rooms`
- Decision: D-216
- Open: heated rooms lose nothing to each other; a wall two storeys high counts for one of them; volume to the axes; wasm and the binary wrote 0 and -0 in GLB (fixed, 4f4362a)

### phase-22/05b-radiators — done (9bfbf40)
- What exists: `radiator` piece (`PieceType::heater`, `type piece … watts`, `Types::heats(name)` → W and whether its type says so), `PiecePlace::Under { window }` (`radiator under east-2`; geom `furniture::under`), W0583 (heat `limits::too_cold`), column `has` in `heat --rooms`, IFC `IfcSpaceHeater` with `OutputCapacity`; radiators in the villa
- Next step will use: live runs (`scripts/eval-live.py`), docs/reports/TEMPLATE.md
- Run: `cargo test -p bimowl-cli --test radiators`
- Decision: D-217
- Open: an IFC read back leaves radiators out like all pieces; they lie on the layer of furniture; no pipes; not tried in Revit

### phase-22/05c-walls-up-to-a-roof — done (9bfbf40)
- What exists: `under roof` reaches the roof on its own level or on the one over it (geom `roof_over`, resolve `Ctx::over`), lint `fit::heads` W0584 (door higher than its wall there) and `fit::through` W0585 (plain wall through a roof); wall and door between the attic rooms of tests/fixtures/dormers
- Next step will use: a live task with a pitched roof (`evals/tasks/attic-new`), scripts/eval-live.py
- Run: `cargo test -p bimowl-cli --test dormers`
- Decision: D-218
- Open: a wall along the eaves that stands 500 over the roof (a parapet before a gutter) is told by W0585 too; under round roofs it is not looked at

### phase-22/06-phase-end — done (9043fe8)
- What exists: task `attic-new` (a house under a pitched roof) with a reference, runs of it and of `warm-new` by Opus and Sonnet; docs/steps/phase-23
- Next step will use: draw section.rs `facade`; what the runs met is listed in phase-23/02a and 02b
- Run: `python3 scripts/eval.py attic-new`
- Decision: D-220
- Open: both tasks are far over their 25 calls; trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md
