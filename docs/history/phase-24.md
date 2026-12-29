# Phase 24 history

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-corners-under-a-roof](steps/phase-24/01-corners-under-a-roof.md) | done | 226a25f |
| [02a-what-the-runs-met](steps/phase-24/02a-what-the-runs-met.md) | done | a5f633a |
| [02b-names-on-plans](steps/phase-24/02b-names-on-plans.md) | done | 499470e |
| [03-water-pipes](steps/phase-24/03-water-pipes.md) | done | c3dac46 |
| [04-waste-pipes](steps/phase-24/04-waste-pipes.md) | done | 4202ac8 |
| [05a-services-in-works](steps/phase-24/05a-services-in-works.md) | done | 17a4d1d |
| [05b-services-from-ifc](steps/phase-24/05b-services-from-ifc.md) | done | b7dc15c |
| [06-phase-end](steps/phase-24/06-phase-end.md) | done | 3f10402 |

## Handoff notes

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

### phase-24/04-waste-pipes — done (4202ac8)
- What exists: `bimowl_pipes` waste.rs (`waste` in `water_on`, `steep`, `WASTE`, `UNITS`, `FALL`), `Medium::Waste`, `Medium::name`, `OnLevel::depth`; W0592. A shaft up to 500 wide is the casing of a stack (no W0529). The holes of a shaft carry `Bimowl_Shaft` in IFC and the import has its shafts again.
- Next step will use: `parts` after the elements of a takeoff, `Homes`, `props` of the import.
- Run: `bimowl heat examples/villa --pipes`
- Decision: D-229
- Open: the stack itself, vents and beams in the way; pipes lie level in IFC, their fall is only told.

### phase-24/05a-services-in-works — done (17a4d1d)
- What exists: `Works::pipes` and `Laid` (bimowl-changes works.rs): found pipes count in `works`, `cost`, `schedule` and as `Status` in IFC by how much of their way is new or goes; `bimowl_pipes::nearest`: of several boilers in a home each feeds what is nearest, hot water too.
- Next step will use: `import.rs` of `bimowl-ifcin` (the list of skipped classes), `points.rs` of `bimowl-ifc`, `PointItem::On`.
- Run: `cargo test -p bimowl-changes --test works pipes`
- Open: plans of works do not show pipes.

### phase-24/05b-services-from-ifc — done (b7dc15c)
- What exists: `bimowl-ifcin` fitted.rs (`read`, `lines`): sockets, lights and all other points of an IFC of ours come back as `points` lines, worked out from their boxes; maker, code and price of a type too (`Bimowl_Piece` has `Price`).
- Next step will use: `scripts/eval-live.py prepare|finish`, docs/EVALS.md.
- Run: `cargo test -p bimowl-ifcin --test import points`
- Decision: D-230
- Open: finishes of rooms are not read back, but how far a ceiling hangs is, where a light tells it.

### phase-24/06-phase-end — done (3f10402)
- What exists: runs `attic-new` opus-3, sonnet-3 (clean after 29 and 28 calls) and `house-pipes` opus-1, sonnet-1 (28 and 17; Sonnet passes); the task `house-pipes`; docs/steps/phase-25.
- Next step will use: `help_of`, `SWITCHES`, `forms` (bimowl-cli main.rs), `bare` and `steep` (bimowl-pipes), `host` (resolve/elements.rs).
- Run: `python3 scripts/eval.py house-pipes`
- Decision: D-231
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md
