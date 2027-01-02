# Phase 55

### phase-55/00-ground-and-roof — done (HASH218)
- What exists: `Project::on_ground` (bimowl-core/src/model/site.rs): pictures of a model without a plot stand on grass 12 m round its axes; `bimowl_lint::open_roof`: a note for a stair that comes out on the last level; the house over it in `forms stairs`
- Next step will use: `hints::Lines`, `hints::helped`, the ways of cores.rs; bimowl-cars (rows, lanes, what is reached); W0522, W0625
- Run: `cargo test -p bimowl-cli --test snags a_building`
- Decision: D-372
- Open: `core` does not write the house (it would need a level of its own); GLB and renders of a model without a plot have no ground yet
