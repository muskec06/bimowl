# Phase 22 history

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
