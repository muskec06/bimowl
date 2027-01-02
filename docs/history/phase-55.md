# Phase 55

### phase-55/03-phase-end — done (HASH221)
- What exists: docs/reports/2027-01-02-phase-55-phase-end.md, runs `podium-new` and `slope-new` of both models (all pass); `narrow` in crates/bimowl-cli/src/lay.rs: columns that leave a little too little for one bay more
- Next step will use: `open_roof` (crates/bimowl-lint), `core` (crates/bimowl-cli/src/core.rs), `site ground` heights (`stats`)
- Run: `python3 scripts/eval.py podium-new`
- Decision: D-376
- Open: the commands of this phase were hardly used in the runs; `structure --mend` in none

### phase-55/02-sizes-at-once — done (HASH220)
- What exists: crates/bimowl-cli/src/sizes.rs (`run`, `sized`, `shapes`, `thinner`), `bimowl_structure::wanted`, `Lines::swap`; `structure --mend`, MCP `structure` with `mend` and `write`; docs/reports/2027-01-02-phase-55-interim.md
- Next step will use: `cars --lay`, `structure --mend`, `core` in live runs (scripts/eval-live.py)
- Run: `bimowl structure <model> --mend`
- Decision: D-375
- Open: footings that press the soil too hard are not resized; cost is told as m3, not as money; types for the upper storeys are proposed, not made

### phase-55/01b-a-ramp-at-once — done (HASH222)
- What exists: crates/bimowl-cli/src/down.rs (`ways`, `Down`, `has_way`): a straight ramp along a side towards an outer wall, hole, guard, gate, beams over it taken out; `Ramp::shut`, `ends` in bimowl-cars: W0625 names what stands before the foot or head
- Next step will use: `presize::check`, `worst`, `size` (crates/bimowl-structure/src/presize.rs), `hints::Lines`, `hints::told`
- Run: `bimowl cars <model> --lay B1` on a model without a ramp
- Decision: D-374
- Open: rooms on the storey above that the drive runs into are named, not cut; no curved ramp; `podium-new` without its ramps: 30 and 41 bays (live, by hand: 30 and 33)

### phase-55/01a-rows-at-once — done (73e8b4d)
- What exists: `bimowl_cars::lay::lay` (`Plan`, `Line`; lanes moved by 250 mm both ways, each driven), crates/bimowl-cli/src/lay.rs (`text`, `put`), `cars --lay`, MCP tool `cars`, `parking::add`; `hints::all_warnings` on all processors, used by `core`
- Next step will use: `Ready` (crates/bimowl-cars/src/lib.rs: where cars come onto a level), `lay::run`
- Run: `bimowl cars <model> --lay B1`
- Decision: D-373
- Open: on the two live basements 30 and 34 bays (by hand 30 and 33), 4 to 18 s; bays for chairs are not laid out

### phase-55/00-ground-and-roof — done (455ca3f)
- What exists: `Project::on_ground` (bimowl-core/src/model/site.rs): pictures of a model without a plot stand on grass 12 m round its axes; `bimowl_lint::open_roof`: a note for a stair that comes out on the last level; the house over it in `forms stairs`
- Next step will use: `hints::Lines`, `hints::helped`, the ways of cores.rs; bimowl-cars (rows, lanes, what is reached); W0522, W0625
- Run: `cargo test -p bimowl-cli --test snags a_building`
- Decision: D-372
- Open: `core` does not write the house (it would need a level of its own); GLB and renders of a model without a plot have no ground yet


## Phase 55 steps

| Step | File | Status |
| --- | --- | --- |
| 00 Ground and roof | 00-ground-and-roof.md | done |
| 01a Rows at once | 01a-rows-at-once.md | done |
| 01b A ramp at once | 01b-a-ramp-at-once.md | done |
| 02 Sizes at once | 02-sizes-at-once.md | done |
| 03 Phase end | 03-phase-end.md | done |
