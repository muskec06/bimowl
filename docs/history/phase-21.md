# Phase 21 history

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-one-answer](../steps/phase-21/01-one-answer.md) | done | 1a76014 |
| [02-plans-left-over](../steps/phase-21/02-plans-left-over.md) | done | 95df6c2 |
| [03-edges-and-points](../steps/phase-21/03-edges-and-points.md) | done | 9df1e61 |
| [04a-heat](../steps/phase-21/04a-heat.md) | done | fac60f7 |
| [04b-heat-limits](../steps/phase-21/04b-heat-limits.md) | done | d9592a5 |
| [05-ground-in-the-ifc](../steps/phase-21/05-ground-in-the-ifc.md) | done | 87d3943 |
| [06-phase-end](../steps/phase-21/06-phase-end.md) | done | 2390d97 |

### phase-21/01-one-answer — done (1a76014)
- What exists: core/resolve/mod.rs `besides` (faults beside lines that cannot be read), words of points in assets/words.txt; `forms a b c`, `<command> --help`, `draw --site|--all --tell` (tell.rs `site`, `all`), `furnish --with` among several rooms, `test --final` names the rooms with sheets; eval.py `right_after`
- Next step will use: draw/lib.rs (bubbles, `annotate`), labels.rs, outside.rs, tell.rs
- Run: `bimowl draw examples/villa --all --tell`; `python3 scripts/eval.py storey-new`
- Found: a path of `fitter-new` ends 125 mm before the street; only the words said so
- Open: runs recorded before a check came have no figure for "until right" (–)

### phase-21/02-plans-left-over — done (95df6c2)
- What exists: draw/lib.rs `apart`, `axis`, `axes` (bubbles of near axes, also in sections), no size written twice between two axes, outside.rs `guards_below`, labels.rs `pieces` (texts beside furniture), section.rs `storeys`; tell.rs `rails` and columns in rooms
- Next step will use: lint/flights.rs (`flights_of`), points/lib.rs (`wet`), draw/room.rs (`rows`)
- Run: `bimowl draw tests/fixtures/flats-40 --elevation south -o /tmp/f.png`
- Decision: equal storeys share one size where each has no room for its number; the level lines say the rest
- Open: a room smaller than its name keeps it over the wall (villa.pass-up)

### phase-21/03-edges-and-points — done (9df1e61)
- What exists: lint/flights.rs `landing` (W0577 round a landing too), points `wet` with its reach (W0576 for `power` over a bath), room.rs `rows` with the places of drains and lights from the walls; examples/house guards both sides of its stair and may cost 720,000
- Next step will use: model/types.rs (`density` as pattern), geom `outward`, qto net areas; the U-values of TS 825:2024 are in step 04b
- Run: `bimowl check examples/house`; `bimowl draw examples/villa --room villa.kitchen -o /tmp/k.png`
- Decision: two guards stay where two flights touch: each flight needs its own, one line would stand in the steps of the other
- Open: an IFC says nothing of the material of doors and windows, their weight is missing there

### phase-21/04a-heat — done (fac60f7)
- What exists: crate `bimowl-heat` (`envelope` → `Line {part, type_name, u, area, elements}`, `u`, `missing`; matter.rs `stuff`), `Types.u`, `Types.conducts`, `bimowl heat [--json]` and the MCP tool; examples/villa has layers GF (ground) and RT (roof)
- Next step will use: heat `envelope`, `missing(u, max)`; lint/limits.rs (`rule` lines, W0547), resolve `limits`, assets of `rules tr`; the TS 825:2024 values are in the step file
- Run: `bimowl heat examples/villa`
- Decision: D-207; a window or door without `u` counts a usual value and is marked so
- Open: masonry counts as solid brick until `conducts masonry …` says better; rooms beside unheated ones lose nothing

### phase-21/04b-heat-limits — done (d9592a5)
- What exists: `rule heat wall|roof|floor|window|door max U [for T] [in climate 2 to 3]` (`Project.heat`, `HEAT_PARTS`, `When.climate`), `site climate 3`, 13 lines in assets/rules/tr.bimowl; heat/limits.rs (`limit`, `missing`, `warnings` → W0578 with the layer that would do); ifc/status.rs writes `ThermalTransmittance` beside `Status`; column `u` in the lists of windows and doors
- Next step will use: ifc/ground.rs, ifcin/ground.rs, geom/site.rs (`site`, `Body`, `Piece`)
- Run: `bimowl heat examples/villa` after adding `rules tr` and `site climate 3`
- Decision: only what the model knows is judged and written into the IFC, usual values are not
- Open: a floor over open air is held against the limit for floors on the ground

### phase-21/05-ground-in-the-ifc — done (87d3943)
- What exists: geom site.rs `land` (ground, courts, streets, paving, pools; `Geometry.land` of a file read in), ifc/ground.rs writes them as IfcGeographicElement (sloped ground with holes as a clipping), ifcin/ground.rs `land` reads them; types of doors and windows carry Framing, Glazing and Finish; geom frames.rs `in_box` gives doors and windows of a file their frame and panes
- Next step will use: scripts/progress.py, docs/reports/TEMPLATE.md, docs/PROJECT.md §5
- Run: `bimowl build examples/villa -o v.ifc && bimowl preview v.ifc --site -o v.svg`
- Decision: D-208
- Open: the looks of walls and the top layer of roofs are not read back (a chalk wall shows its bricks); Revit has not seen the ground yet

### phase-21/06-phase-end — done (2390d97)
- What exists: task `warm-new` (a house with insulation) with a reference, runs of it and of `storey-new`; `forms heat`, `conducts` named where a layer has a value too much, `bimowl heat` says what each material counts; heat/lib.rs `covers` (a wall between rooms above is no roof)
- Next step will use: lint/limits.rs (stairs), brief (homes over two storeys), cli `furnish`, `preview`; the runs in evals/runs/warm-new
- Run: `python3 scripts/eval.py warm-new`
- Decision: D-209
- Open: `rules tr` holds a stair inside a home to the limits of shared stairs; trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md
