# Phase 13 history

### phase-13/01a-stairs-with-landings — done (e36fe18)
- What exists: `stair [width 1200] within <region> from south turn right [tread 280] as st`: two flights and a landing (`turning` in crates/bimowl-core/src/resolve/elements.rs, E0145), `Stair.back` (`Back {beside, landing}`), `Project::climb` (risers, riser, tread, walking line)
- Solids (`turning` in crates/bimowl-geom/src/lib.rs), plan with arrow, IFC HALF_TURN_STAIR and back, quantities, W0506, W0547 with `rule stair landing min`
- courtyard and round-tower have such stairs; the shaft is the hole of the stair only, the rest of the well is floor
- Next step will use: `region flight of stair-well north 5650 inset 300x200`, `shaft stair-well within flight …`
- Run: `bimowl draw examples/round-tower --level L05 -o plan.svg`
- Decision: D-138
- Open: in a tall ground storey the length of the region follows the longest flight, so landings above are deep (2.9 m); no handrail between the flights

### phase-13/01b-stairs-in-the-examples — done (9aaadfa)
- What exists: tower-30, podium-tower, office and house have stairs that turn; the cores of the towers have a stair well with a floor before the steps, a lobby and lift doors that open from it
- docs/TUTORIAL.md and the card in docs/AGENT-PROMPT.md show `region` + `stair within` + `void within`
- Goldens and hand calculations follow (the hole in the house is 3.24 x 2.00 m now)
- Next step will use: examples/residential-6/floors/typical.bimowl (core in bay C-D), docs/RULES.md (its answers are written by a test)
- Run: `bimowl draw examples/tower-30 --level L05 -o plan.svg`
- Decision: none
- Open: residential-6 keeps its straight stair until 02; the start models of old eval tasks stay as recorded

### phase-13/02-examples-by-the-rules — done (18bd8c2)
- What exists: examples/residential-6 has `rules tr` in the model and nothing against it: flats 6.0 m deep, doors D100, a hall with stair and lift, slab 250, columns 450; `bimowl forms rules`; docs/RULES.md judges the house instead
- The building is 1.8 m deeper; the hand calculation of a corner column in bimowl-structure follows (9.0 m2)
- Next step will use: the raster in crates/bimowl-lint/src/access.rs (`regions`, OUT cells are stairs, ramps, outside)
- Run: `bimowl check examples/residential-6 && bimowl forms rules`
- Decision: none
- Found: a stair or lift without a door on a level is not told (the ground floor of this example had none for a while): in 03
- Open: the lift shaft has a closed space behind it; flats 2, 4 and 5 have no rooms yet
