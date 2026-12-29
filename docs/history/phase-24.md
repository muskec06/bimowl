# Phase 24 history

### phase-24/01-corners-under-a-roof — done (226a25f)
- What exists: geom joins.rs `spans(p, walls, over)` (`over`: height of a wall under a roof at a point), `height`, `through`; walls of unequal height join
- Next step will use: bimowl-layout sets.rs (`wc`, `table`, `beds`), search.rs `Room::new`; draw section.rs (ground); lint limits.rs; cli heat.rs
- Run: `cargo test -q -p bimowl-cli --test dormers`
- Decision: D-227
- Also mended: partitions lower than the wall they end on were counted half a wall too long (residential-6, office, courtyard)
- Open: plans give no sizes for windows in a gable `under roof`; seams between coplanar walls in elevations

### phase-24/02a-what-the-runs-met — done (a5f633a)
- What exists: `furnish`: one toilet and basin in a wc of a home; the lowboard at most 5 m before the sofa, also on the wall beside; no table between them; nothing beside a doorway (`bimowl-layout` sets.rs, search.rs).
- Elevations draw the ground at `site ground at`. A house of one home: its stair counts as inside without `space stair` (`limits::sole`). `heat` names rooms without a slab (`Envelope.gaps`). `forms heating|stairs|dormer|…` lead to a topic. W0590: no layer of 50 mm over the pipes of a boiler.
- Next step will use: `annotate` in bimowl-draw/src/lib.rs, `labels::Field::take`, `say::title`.
- Run: `cargo test -p bimowl-cli --test snags`
- Open: beds under knee walls and why `furnish` leaves something out are not done; D90 of the prompt (800 clear) still misses the 900 of `rules tr`, whose message says so.

### phase-24/02b-names-on-plans — done (499470e)
- What exists: names of rooms on plans choose the cheapest place among all lines and those without the use or the part under a slope; rooms of a home by their own word (`master`); no "0 m2"; marks keep off the sizes (`labels::Field::sizes`); sizes of gables under a roof.
- Next step will use: `bimowl_points::points`, `bimowl_pipes::nets`, `parts`.
- Run: `cargo test -p bimowl-draw --test plan names_in`
- Open: a stair on its ground level has its name over a line of the steps; ends of walls show as lines in some elevations.

### phase-24/03-water-pipes — done (c3dac46)
- What exists: `bimowl_pipes::water` (water.rs), `Medium`, `Source`; cold from a piece of shape `meter`, a written pipe of a medium `water` that ends in the home, or a `shaft … for water`; hot from the boiler. W0591. Parts `cold-16x2`, `hot-16x2` in plan (P-DOMW-COLD, P-DOMW-HOTW), `heat --pipes`, takeoff, cost and IFC (D-228).
- Next step will use: `bimowl_points::points` (sort `waste`), `way::Floor`, `Known` (storeys alike are laid once), `parts_of`.
- Run: `bimowl heat examples/villa --pipes`
- Decision: D-228
- Open: pipes of different kinds cross at one height; no pressure.
