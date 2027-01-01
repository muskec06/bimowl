# Phase 45

## Steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the carbon runs met | 00-what-the-carbon-runs-met.md | done |
| 01 Walls that carry | 01-walls-that-carry.md | done |
| 02 Sizes of timber | 02-sizes-of-timber.md | done |
| 03a Timber on plans | 03a-timber-on-plans.md | done |
| 03b What the timber runs met | 03b-what-the-timber-runs-met.md | done |
| 03c A house of timber | 03c-a-house-of-timber.md | done |
| 04 Phase end | 04-phase-end.md | done |

### phase-45/04-phase-end — done (HASH169)
- What exists: runs `carbon-less/opus-2` (15 calls) and `sonnet-2` (17), both pass; report; steps of phase 46
- Next step will use: `qto --by layer`, `carbon::left_out`, `assets` of `forms` (docs/FORMS.md)
- Run: `python3 scripts/eval.py carbon-less`
- Decision: D-335
- Open: see 46/00

### phase-45/03c-a-house-of-timber — done (HASH171)
- What exists: examples/timber-house (walls and floors of CLT, glued beams and posts, four shots), in the gallery, the README's table and every check that walks the examples
- Next step will use: `carbon-less` with timber that is sized
- Run: `bimowl structure examples/timber-house`; `bimowl test examples/timber-house --final`
- Open: the style's paint covers walls of timber inside, a `finish … walls` shows them; stairs have no material

### phase-45/03b-what-the-timber-runs-met — done (HASH170)
- What exists: `model::kin` (glulam, clt, lvl, larch, spruce, pine, fir are timber to sizes, heat, damp, weight, cost, hatches and briefs), timber from 60 mm carries beside columns too, a wall under a slope counts with its mean height, W0635 trees before a shot (`shots::behind_trees`)
- Next step will use: `timber-new/opus-1`, its model worked over as examples/timber-house
- Run: `bimowl check <model>`
- Decision: D-334 (changes D-332)
- Open: `--also` does not take `draw … -o`; no strip footing under a row of posts; `eaves` go round all sides; nothing in `furnish` for a hall

### phase-45/03a-timber-on-plans — done (HASH168)
- What exists: a grain for timber and studs on plans, sections and details (SVG pattern `timber`, DXF colour 31), walls of timber that carry are dark on sales plans (`colour::heavy` by `bearing_walls`), `-o plan.dxf|dwg|lsp` tells the format (`Format::named`)
- Next step will use: `evals/tasks/timber-new`, an example house of timber
- Run: `bimowl draw <model> --detail <wall type>`
- Open: a detail is taken where an inner wall runs along the cut, if that is the middle of the wall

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
