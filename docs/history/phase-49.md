# Phase 49

### phase-49/04-phase-end — done (8d6614d)
- What exists: runs garden-new opus-4 and sonnet-4, flat-interior opus-1 and sonnet-5; joints of boards on the layer `room::JOINTS` at every scale of an elevation; the hint of W0542 names `into <room>` before it moves a door; docs/reports/2027-01-02-phase-49-phase-end.md
- Next step will use: `borders::gate`, `bimowl_layout`, `draw` of plans with a garden
- Run: `python3 scripts/eval.py garden-new flat-interior`
- Decision: D-353
- Open: ceilings are dark grey in every picture, crowns are drums, a wardrobe may fill a side of a picture (50/01 to 50/03)

### phase-49/03-elevations-with-a-garden — done (94aca4a)
- What exists: `draw --elevation south --garden` (`section::garden_on`, `beside`: trees, hedges and fences beside and behind the building and somebody 1750 tall; what stands before the front stays away), `shots` draws elevations so; `site tree at patio.se` (`model::Beacon`), also `pool.nw`, `house.ne`
- Next step will use: `scripts/eval-live.py`, tasks garden-new and flat-interior
- Run: `cargo run -q -p bimowl-cli -- draw examples/villa --elevation south --garden`
- Decision: D-352
- Open: terraces and the cut of a pool are not on elevations, as they lie in the ground line; `draw --all` keeps plain elevations, for a permit

### phase-49/02-windows-one-sees-through — done (e16e63d)
- What exists: `write_shot` lets one see through windows and doors from indoors, joints of boards and seams on walls and roofs in `shots` (`view::divided`, `svg::within`), W0635 also for the terrace or pool hidden most (trees too) and for the door to the street (`shots::behind_rows`); the villa's 12 pictures take 1.7 s
- Next step will use: `section::facade`, `site::trees`, `borders::blocks`
- Run: `cargo run -q -p bimowl-cli -- shots examples/villa -o pics`
- Decision: none
- Open: from outside glass stays flat, also at dusk; revit-check lets a model gain elements when a level rises (one step more), and two old runs of Sonnet are recorded as failed since phase 48

### phase-49/01-a-wall-behind-it — done (6aa852c)
- What exists: W0642 (what hangs has nothing behind it: `Level::backed` in usable.rs), `furnish` puts neither that nor a lowboard, shelf or wardrobe there (`BACKED` in search.rs), coats only where 900 mm stay free to a wall or a stair (`Trial::passes`), curtains drawn aside before glass doors too, a picture `over sofa` on the wall and not over its middle
- Next step will use: `write_shot` of bimowl-glb, `view::seen`, `shots::behind_hedges`
- Run: `cargo test -p bimowl-layout`
- Decision: none
- Open: a lowboard by a window wall when the wall across from the sofa is open

### phase-49/00-what-the-runs-met — done (b6b7962)
- What exists: `bimowl_layout::share` (each room takes the uses of `--as` that suit it, one nobody takes is refused), `furnish … --anew --write` in place of what stands there (`take_out`; radiators and meters stay), hints for `type 3+1` and `lounger x2`
- Next step will use: `usable::stands` (`on.built`), `Trial` of bimowl-lint, `Around::windows`
- Run: `cargo run -q -p bimowl-cli -- furnish examples/villa living kitchen --as living,dining,kitchen --anew --write`
- Decision: none
- Open: `--anew` without `--write` is refused, one sees the lines by `furnish` of an empty room only

## Phase 49 steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the runs met | 00-what-the-runs-met.md | done |
| 01 A wall behind it | 01-a-wall-behind-it.md | done |
| 02 Windows one sees through | 02-windows-one-sees-through.md | done |
| 03 Elevations with a garden | 03-elevations-with-a-garden.md | done |
| 04 Phase end | 04-phase-end.md | done |
