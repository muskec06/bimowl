# Phase 49

### phase-49/01-a-wall-behind-it — done (HASH189)
- What exists: W0642 (what hangs has nothing behind it: `Level::backed` in usable.rs), `furnish` puts neither that nor a lowboard, shelf or wardrobe there (`BACKED` in search.rs), coats only where 900 mm stay free to a wall or a stair (`Trial::passes`), curtains drawn aside before glass doors too, a picture `over sofa` on the wall and not over its middle
- Next step will use: `write_shot` of bimowl-glb, `view::seen`, `shots::behind_hedges`
- Run: `cargo test -p bimowl-layout`
- Decision: none
- Open: a lowboard by a window wall when the wall across from the sofa is open

### phase-49/00-what-the-runs-met — done (HASH188)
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
