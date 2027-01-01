# Phase 45

### phase-45/02-sizes-of-timber — done (HASH167)
- What exists: limits by material (`Default.of`), timber beams 13, floors 28, columns 6 N/mm2, walls 3 N/mm2 and 25 times as high as thick, masonry walls 1 N/mm2 and 27 (`presize.rs`), `rule wall stress|height/thickness`, `between_holes` (what doors and windows leave of a wall)
- Next step will use: `bimowl_draw::detail`, hatches of materials, looks (`types.rs`), `bears`
- Run: `bimowl structure examples/villa`
- Decision: rules without types are for concrete and only tighten others (D-333)
- Open: studs are asked for height only; no vibration, no fire of timber; villa says 1.4 N/mm2 for its piers

### phase-45/01-walls-that-carry — done (HASH166)
- What exists: `bears` and `bears no` on a type of wall (`types.bears`), walls of timber carry on a level without columns as masonry does (`bearing_walls`), `LoadBearing` in Pset_WallCommon of the IFC, E0151
- Next step will use: `presize::{DEFAULTS, limits, check}`, `TakeDown.feet`, `bearing_walls`
- Run: `bimowl structure evals/tasks/carbon-less/start`
- Decision: studs and brick carry only if their type says so, as most are partitions or facings (D-332)
- Open: `bears` is not read back from an IFC; no wind bracing of walls of timber

### phase-45/00-what-the-carbon-runs-met — done (HASH165)
- What exists: W0634 (`held_by_nothing` in crates/bimowl-structure/src/lib.rs: a slab over rooms and nothing that carries), topics `structure` and `carbon` in docs/FORMS.md, `wood` = `timber` in maps of a book (`of_material`)
- Next step will use: `bearing_walls`, `type_props` in lang/parser.rs, `types.density` as a pattern for `bears`
- Run: `bimowl forms structure`
- Open: walls of timber do not carry yet; W0634 is silent as soon as one wall or column carries
