# Phase 19 history

### phase-19/01-a-way-to-every-door — done (c1337eb)
- What exists: bimowl-lint falls.rs (W0571 doors, W0572 edges of holes; `drop`: how far one falls at a point), street.rs (W0573; `Walk`: raster of the plot with all heights to stand on), stairs.rs (W0566 sees railings too)
- Mended: five examples lacked guards (house, office, courtyard, podium-tower, round-tower), seven references, two blocks of docs/FORMS.md; four recorded runs fail now
- Next step will use: `at` of doors on a `loop` (north and west count from the far end), `into`, bimowl-geom doors.rs `leaves`
- Run: cargo test -p bimowl-lint falls; bimowl check examples/house
- Decision: D-188
- Open: paving with a level far from the storey is missing on its plan (slope-new/reference, L00); savoye fixture has open ramp edges, left as it is; no guard on the flights themselves

### phase-19/02-doors-as-one-means-them — done (ad7bea2)
- What exists: core resolve/elements.rs (`Count`, `far`, `ends_on`: walls on an axis, also sides of a `loop`; `hangs_on`), `Door.hinge`, geom doors.rs `swing` (corner, way it opens, `Hung`), ifc `placed` + one IfcDoorType per swing, ifcin `swing` reads it, `check --recount`
- Mended: examples villa and bend, four references; all 291 drawings are byte for byte as before
- Next step will use: `site paving` (model/site.rs `Patch`, `beside`), qto and stats of terraces, crates/bimowl-ifc/src/elements.rs
- Run: cargo test -p bimowl-core --test resolve_golden; bimowl draw tests/golden/resolve/door-from.bimowl --level L
- Decision: D-189
- Open: a door in a leaning wall has no swing in the IFC; two leaves come back from IFC as one

### phase-19/03a-the-way-down-to-the-garden — done (afa4c93)
- What exists: core model/site.rs `Way`, `Path`, `Tread`, `Project::path(patch, way)`; resolve `check_ways` (E0031); geom terraces.rs `paths`, `way` (treads, cheeks, guard), `Down` in `Terrace.ways`; draw outside.rs `parts`, `arrows`
- Next step will use: `terraces::terraces(p)` (length, volume, guard, cut, fill, ways) and the bodies `terrace.<n>.<side>`, `steps.<n>.<side>`, `drive.<n>.<side>` of `site::site`
- Run: cargo run -q -p bimowl-cli -- stats tests/fixtures/slope
- Decision: D-190
- Open: a plan shows paving with its walls when it lies under the cut, all of it or nothing; beside steps down the guard is a piece for each tread

### phase-19/03b-terraces-in-price-and-ifc — done (bed2313)
- What exists: geom terraces.rs `parts` (`Part`, `Sort`) in `Geometry.site`, `Piece.band` (a foot that goes with the top), `rail`; qto `Takeoff.site` (`Ground`); cost `Map.site`, `site_shares`, `Line.site`, `Cost::site()`; ifc ground.rs, ifcin ground.rs; the scripts for IFC, round trip and XLSX check them too
- Next step will use: `draw --lists` and boards (bimowl-draw), `coats` of bimowl-geom finishes.rs
- Run: cargo test -p bimowl-cli --test cli terraces; bimowl cost tests/fixtures/slope --prices examples/sample.prices
- Decision: D-191
- Open: terraces have no `Status` in the IFC of a model with `works`; an IFC read in shows no terraces in pictures; not tried in Revit

### phase-19/04-walls-of-a-room — done (9c229af)
- What exists: `sheets rooms …` (`StmtKind::Sheets`, `Project.sheets`, `rooms_called`); bimowl-draw room.rs `sheets(p, g, words, largest)` (`View`, `Wall`, `Side`, layer `JOINTS`); cli `draw --room`, rooms from 801 in `--all`, `--since`; MCP `room`; geom `clear` ends rooms at walls under a roof
- Next step will use: `since.rs`, works.rs of bimowl-draw, `Status` of bimowl-ifc
- Run: bimowl draw examples/villa --room L00/kitchen --paper A2; cargo test -p bimowl-draw --test room
- Decision: D-192
- Open: round walls are not unrolled; windows of leaning walls only as outline; a room too large for A3 falls to 1:50 unless `--paper A2`; not tried in AutoCAD

### phase-19/05a-works-in-the-drawings — done (571d5ac)
- What exists: bimowl-draw works.rs (`Worked::levels`, `Worked::upright`, `section`, `elevation`, `lost`), section.rs (`Reach`, `cut_on`, `facade`), `PieceType::fitted()`, fixture tests/fixtures/lower
- Next step will use: `Worked::of(p, g)` and the state before (`build --before`) for the page
- Run: `bimowl draw tests/fixtures/lower --all -o <folder>/`
- Decision: D-193
- Open: a shaft or lift cannot change below `works` (E0103 when its top level goes)

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-a-way-to-every-door](../steps/phase-19/01-a-way-to-every-door.md) | done | c1337eb |
| [02-doors-as-one-means-them](../steps/phase-19/02-doors-as-one-means-them.md) | done | ad7bea2 |
| [03a-the-way-down-to-the-garden](../steps/phase-19/03a-the-way-down-to-the-garden.md) | done | afa4c93 |
| [03b-terraces-in-price-and-ifc](../steps/phase-19/03b-terraces-in-price-and-ifc.md) | done | bed2313 |
| [04-walls-of-a-room](../steps/phase-19/04-walls-of-a-room.md) | done | 9c229af |
| [05a-works-in-the-drawings](../steps/phase-19/05a-works-in-the-drawings.md) | done | 571d5ac |
| [05b-works-on-the-page](../steps/phase-19/05b-works-on-the-page.md) | done | 833a08b |
| [06-large-models-on-the-page](../steps/phase-19/06-large-models-on-the-page.md) | done | 1acfb21 |
| [07-phase-end](../steps/phase-19/07-phase-end.md) | done | 59aa049 |

### phase-19/05b-works-on-the-page — done (833a08b)
- What exists: `works::bodies` (bimowl-changes: `Bodied`, `Fate`), bimowl-glb works.rs (`write`), `build --glb … --works`; web/page.mjs (`look_at`, `states`, `fates`), viewer.mjs (`only`, ghosts); `shaft` replaced below `works` (files.rs `replace_named`)
- Next step will use: `compile` and `put` in web/page.mjs, `upload` and `corners` in web/viewer.mjs
- Run: `node scripts/viewer-check.mjs --only works` (after scripts/site.sh)
- Decision: D-194; example `refit` in the list of the page
- Open: a lift that loses a stop counts as standing

### phase-19/06-large-models-on-the-page — done (1acfb21)
- What exists: scripts/page-times.mjs; viewer.mjs (`lean`, `hide`, `broad`, `drawn`), page.mjs (two workers, `check`); `glb::write_built`, `Solid::look`; `access::painted`; `elements::numbered`/`on_level`; usable.rs `Good`
- Next step will use: docs/reports/2026-12-27-phase-19-interim-2.md for the phase report
- Run: `NODE_PATH=$(npm root -g) node scripts/page-times.mjs` (after scripts/site.sh)
- Decision: D-195; `build --glb … --no-ifc`; flats-40 is in the list of the page
- Open: `check` of tower-30 takes 0.58 s for 6,030 elements; not looked at. No real phone tried

### phase-19/07-phase-end — done (59aa049)
- What exists: evals task fitter-new (sheets of two rooms) with reference; live runs of it and of slope-new (`opus-2`, `sonnet-2`); docs/steps/phase-20; the phase report
- Next step will use: evals/runs/fitter-new/*.jsonl (`python3 scripts/eval.py fitter-new --verbose`): which answers cost a round
- Run: python3 scripts/eval.py fitter-new slope-new
- Decision: D-196
- Open: trials of the owner (AutoCAD, Revit, phone) and the questions of docs/RELEASE.md
