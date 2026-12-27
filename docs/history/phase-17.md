# Phase 17 history

### phase-17/01-what-nobody-warned-of — done (b4da193)
- What exists: crates/bimowl-lint/src/rooms.rs (`Plan`: the rooms and gaps of a level and which touch, `way`; W0562 no entrance, W0563 through a bedroom or bath), `open_roofs` (W0564) and W0561 overlapping openings in lib.rs; `foot` in access.rs
- Mended: examples/house (hall reaches the second bedroom; its brief asks 45 m2 of bedrooms), the tutorial, fixtures wing and savoye, the reference of podium-new (open lift shaft). curves and expand of tests/golden/resolve keep overlapping windows: they are not linted
- Next step will use: `p.site.ground`, bimowl-homes `Size` for areas, `rules tr` (docs/RULES.md)
- Run: `target/release/bimowl check examples/house`
- Decision: D-171
- Open: evals/tasks/house-clash still starts with the old house (W0563), its score does not ask for that

### phase-17/02-plot-rules — done (daa191a)
- What exists: `bimowl_geom::plot::built(p, g) -> Option<Built>` (plot, covered, storeys, free per side; exact, by a sweep over the outlines); a line in `stats`; briefs take `coverage`, `floor ratio`, `setback [side]` (`Brief::limits`, `eval::Ask`); `draw --site` has a table and the line up to which one may build (`bimowl_draw::Allowed`, layer C-SETB)
- By hand: villa 15.305 x 10.505 m twice, bend by the corners of its plate; both in tests of plot.rs
- Next step will use: the table of `draw --site` (`table` in outside.rs) as a pattern for lists on sheets
- Run: `target/release/bimowl test examples/villa`, `target/release/bimowl draw examples/villa --site -o site.svg`
- Decision: D-172
- Open: towns count balconies, cellars and shafts otherwise; no switches for that

### phase-17/03-lists — done (2efe2b3)
- What exists: crates/bimowl-draw/src/lists.rs (`lists(p, g) -> Vec<List { name, sheets, csv }>`; rows from `takeoff`), `draw --lists [--csv]`, also in `--all`; layer A-OPNG; `opens turn|tilt|tilt-turn|slide|fixed` on window types (`WINDOW_OPENS`); bimowl-draw now depends on bimowl-qto
- Next step will use: `jobs` in `draw` of main.rs (name, kind) as the order of the set; `Sheet::table` for a list of sheets; the title block at the end of `svg::svg`
- Run: `target/release/bimowl draw examples/villa --lists -o out`
- Decision: D-173
- Open: `opens` of windows does not go to the IFC; rooms stand in the order of the model, not of the names

### phase-17/04-drawing-set — done (df0beaf)
- What exists: crates/bimowl-draw/src/set.rs (`View`, `draw`, `together` one paper and scale, `Entry`, `words`, `cover`); `svg::Paper` (A3, A2, A1; `scale` if given) on every `Drawing`, `svg::stamped` with a `Stamp`; statement `title` (`Project.title`); `draw --all [--paper A1] [--cover picture]`, a cover in folder and PDF
- Mended: on the site plan dimensions stand clear of the name of a neighbour; a title block holds no absolute path
- Next step will use: `site_on` and `section_on` for the line of the ground; `on_ground` in outside.rs, `plot::built` and `ways` for which storey is above ground
- Run: `target/release/bimowl draw examples/villa --all -o villa.pdf`
- Decision: D-174
- Open: working drawings are in English also with `language tr`; DXF and DWG have no title block and no cover

### phase-17/05a-ground-that-falls — done (ac23dbd)
- What exists: `site ground … at H falls D side` (`Ground.falls`), `Project::earth(q)`, `earth_ends()`, `lie()` (point and climb); crates/bimowl-geom/src/site.rs `Body.pieces` (`Piece`, `Lean`; empty on level ground), `Body::slices()`, `under` (storeys in the ground); GLB, previews, cameras, `stats`
- By hand: tests/fixtures/slope, 2764.8 less 384 less 91.8 m3 of ground, in tests of site.rs
- Next step will use: `p.earth(q)` in place of `site.ground.elevation` in access.rs:221, fit.rs:90, facade.rs:114, structure lib.rs:266, plot.rs:101, outside.rs:87 and section.rs:993
- Run: `target/release/bimowl preview tests/fixtures/slope --shot low -o low.svg`
- Decision: D-175; step 05 split in 05a, 05b (drawings, checks) and 05c (surroundings in rendered pictures)
- Open: until 05b drawings and checks take the ground as level at `at`, until 05c pictures by Blender put the surroundings at one height

### phase-17/05b-slopes-in-drawings-and-checks — done (931b154)
- What exists: bimowl-geom site.rs `earth_on` (lowest, highest ground of a level), `meets`, `Piece::top`; section.rs `soil` (ground in a section), `above` (elevation cut at the ground of each face); outside.rs `open`, `trees_at`, heights at the edges of the site plan
- Checks: `paint` (doors lead out where the ground is within 1.5 m), W0565 (door or window into the ground) in fit.rs, `plot::built`, facade and `Earth` of bimowl-structure take the ground at the place
- Next step will use: `Around.z` and `lawns` in crates/bimowl-render/src/around.rs, scripts of Blender in the same crate, `Project::earth(q)`
- Run: `target/release/bimowl draw tests/fixtures/slope --all -o set.pdf`
- Decision: D-176; W0558 compares footings with each other and needs no ground
- Open: the garden on the plan of a cellar covers the uphill side too; a label of the site plan may stand on a tree

### phase-17/05c-slopes-in-pictures — done (5172254)
- What exists: crates/bimowl-render: `Around.fall` and `Lawn` in around.rs; `earth(x, y)` and `laid` (flat pieces parted where the slope begins and ends) in outside.py; blocks and neighbours have a base down to the lowest ground
- Looked at: slope, shots low and high; villa `evening` as a draft is the same picture as before, pixel by pixel
- Heights on the site plan now read `-6.15 m` and stand clear of trees
- Next step will use: `homes` (daylight), bimowl-draw catalogue.rs and sales.rs, `Patch` in site.rs (depth of a pool)
- Run: `target/release/bimowl render tests/fixtures/slope --shot high --draft -o high.png`
- Open: past the plot the land is level, so a street and the houses along it stand level there too; no retaining walls

### phase-17/06-shown-to-a-buyer — done (27730ed)
- What exists: bimowl-draw offer.rs `Offer` (sun, prices) in catalogue.rs and board.rs, `--sun --prices` of `catalogue` and `board`; bimowl-homes `under` (room below a skylight), `Light.up`, side `up`; bimowl-geom site.rs `WATER`, `pool.N.basin`; section.rs `out_to_pools`
- Goldens: examples/villa has a pool 1400 deep and a section through it (two more lines); nothing else changed
- Looked at: villa (garden, section S, site plan) and bend (catalogue and board with prices)
- Fixed: rooms in pictures failed in CI since 05c (`laid` twice in the scripts for Blender); a test refuses two functions of one name
- Next step will use: docs/PROJECT.md §5, docs/RELEASE.md
- Run: `bimowl catalogue examples/bend --sun --prices examples/homes.prices -o flats.pdf`
- Decision: D-177

### phase-17/07-phase-end — done (83d3038)
- What exists: agent task plot-new (house on a narrow plot, limits of a town) with a reference and two live runs, fourth runs of homes-new; steps of phase 18
- Found by looking: three of the four runs pass and have stairs one cannot get on or a door under a landing (docs/EVALS.md, step phase-18/01)
- Next step will use: `paint` and `foot` in crates/bimowl-lint/src/access.rs, rooms.rs `Plan`, runs homes-new/haiku-4, plot-new/haiku-1, plot-new/sonnet-1
- Run: `python3 scripts/eval.py plot-new homes-new`
- Decision: D-178 (what phase 18 is)
- Open: docs/RELEASE.md (owner); AutoCAD, Revit and phone trials (owner)

## Phase 17 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-nobody-warned-of](../steps/phase-17/01-what-nobody-warned-of.md) | done | b4da193 |
| [02-plot-rules](../steps/phase-17/02-plot-rules.md) | done | daa191a |
| [03-lists](../steps/phase-17/03-lists.md) | done | 2efe2b3 |
| [04-drawing-set](../steps/phase-17/04-drawing-set.md) | done | df0beaf |
| [05a-ground-that-falls](../steps/phase-17/05a-ground-that-falls.md) | done | ac23dbd |
| [05b-slopes-in-drawings-and-checks](../steps/phase-17/05b-slopes-in-drawings-and-checks.md) | done | 931b154 |
| [05c-slopes-in-pictures](../steps/phase-17/05c-slopes-in-pictures.md) | done | 5172254 |
| [06-shown-to-a-buyer](../steps/phase-17/06-shown-to-a-buyer.md) | done | 27730ed |
| [07-phase-end](../steps/phase-17/07-phase-end.md) | done | 83d3038 |
