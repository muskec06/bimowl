# Phase 11 history

### phase-11/01-shafts — done (c399c32)
- What exists: `shaft <name> within <region> levels B1..RF [for air, water]` (parser, `B::shafts` in resolve/elements.rs), `Project.shafts` (`Shaft {name, levels, boundary, media}`, `outline(p)`), W0528/W0529 (`shafts` in bimowl-lint), cross and name on plans, a line each in `stats`
- Next step will use: `Shaft.media` (empty = lift or stair well) and `Shaft.outline(p)` for the distance from a wet room to a drain shaft
- Run: `bimowl check examples/tower-30`; goldens lang/shaft, resolve/shaft, resolve/err-shaft
- Decision: D-100 a shaft makes ordinary slab openings
- Speed: `check` on 19,866 elements 3.4 s -> 2.6 s; `outward` and W0527 went through all elements for every wall, now by level (`Floors` in bimowl-geom)
- Quantities: tower-30 and podium-tower unchanged; residential-6 has 12.7 m2 more slab, its ground slab had a hole under the stair with nothing below
- Open: shafts are rectangles along the axes; `within` cannot follow a round or cut core
