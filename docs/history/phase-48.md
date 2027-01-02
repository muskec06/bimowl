# Phase 48

### phase-48/04-phase-end — done (4a11b6d)
- What exists: runs garden-new/opus-3 (21 calls) and sonnet-3 (27), both pass; docs/reports/2027-01-02-phase-48-phase-end.md; docs/steps/phase-49
- Next step will use: `crates/bimowl-cli/src/furnish.rs` (`of`: the sets of a room), `bimowl_layout::set_of`
- Run: `python3 scripts/eval.py garden-new`
- Decision: D-351
- Open: what the runs met is the list of docs/steps/phase-49/00-what-the-runs-met.md

### phase-48/03-halls-and-landings-furnished — done (150fabd)
- What exists: sets hall, landing, utility, store, dressing (`sets::furnish`; `set_of`: a hall of a home with a door out of it is a hall, others landings, `Project::across` says the rooms on both sides of a door); piece `mirror`; a bench under 600 high has no back; looks of oak, walnut, marble, cork … without `look`; shots from inside show what floors and walls wear, and one looks through guards of glass (`svg::Scene::glazed`, `Item::glazed`: panes in a frame of steel are glass in GLB too)
- Next step will use: `eval-live.py`, garden-new, one more live task
- Run: `bimowl furnish examples/bend entrance`
- Decision: D-350
- Open: windows are not seen through in `preview`; a hall in a model whose rooms name no home has no set

### phase-48/02-nothing-in-the-way-outside — done (3d85d4e)
- What exists: `site::trees` leaves out trees within 500 mm of paving, ways and pools; `borders::row` opens beds and hedges nearer than 1200 mm to the house before its doors; W0640 (`Project::misses`: paving before a part of a door, with the size that covers it); W0641 (a hedge or fence through trunks, with the `gap` of the trees); the hint of W0514 says the `gap` or `height` that fits
- Next step will use: `bimowl_layout::SETS`, `sets::furnish`, `set_of`
- Run: `bimowl check examples/villa`
- Decision: D-349
- Open: that paving without `at` lies before the middle is said in FORMS, not in `stats`

### phase-48/01-a-path-to-the-door — done (4d30521)
- What exists: `site path to <door> [width] [ramp] [look]` (`model::Approach`, `Project::approach`: a place before the door with its step or ramp, then paving to the street, laid as `Patch`es when the doors stand); `Project::leads_out` (where a door to the garden stands and the side it leads to); W0639 (`Project::astray`); the villa uses it, its gate hangs on it
- Next step will use: `leads_out`, `site::trees`, `borders::parts`, `p.patch`
- Run: `bimowl shots examples/villa site -o /tmp/pics`
- Decision: D-348
- Open: a path is straight and goes to the side the door is on, also where the street is on another; a door to the garden that steps onto lawn is not told

### phase-48/00-what-the-runs-met — done (c137756)
- What exists: `shots <model> [<name> …] -o <dir>` (`looks` in the CLI: shots, site, storeys, sides in one call); `stair within … from west straight` (`Clause::Straight`, `one_flight`); a `gate` without `at` hangs on the path (`borders::row`); W0635 for a hedge before terraces and pools (`shots::behind_hedges`); no second table in an open kitchen (`Room::meals`), one desk in a study of a home; `on centre`
- Next step will use: `terraces::paths`, `site::outer`, `garden::dark` (which patch reaches which street), `borders::row`
- Run: `bimowl shots examples/villa -o /tmp/pics`
- Decision: D-347
- Open: `furnish` of a living room with `dining` does not see a table that stands in the kitchen already

## Phase 48 steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the runs met | 00-what-the-runs-met.md | done |
| 01 A path to the door | 01-a-path-to-the-door.md | done |
| 02 Nothing in the way outside | 02-nothing-in-the-way-outside.md | done |
| 03 Halls and landings furnished | 03-halls-and-landings-furnished.md | done |
| 04 Phase end | 04-phase-end.md | done |
