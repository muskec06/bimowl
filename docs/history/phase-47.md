# Phase 47

### phase-47/04-phase-end — done (011ba65)
- What exists: `garden-new` again: opus 54 of 40 calls, sonnet 51, both count as failed; phase report; phase 48 planned
- Next step will use: `garden-new/opus-2` (a `gate` without `at` beside the path) and `sonnet-2` (the path ends at a wall)
- Run: `python3 scripts/eval.py garden-new`
- Decision: D-346
- Open: what the runs met is the list of docs/steps/phase-48/00-what-the-runs-met.md

### phase-47/03-a-planting-plan — done (c43b59b)
- What exists: `plant "…"` on `site trees`, `hedge` (`3 per m`) and `bed` (`7 per m2`, more than one); `geom::plants` (`planted`, `cover`, `named`), `draw --planting` (`outside::planting`, list `planting` in a set, MCP too); `Measure::Plants`, `Sort::Tree` for named trees, IFC and back; the villa names its plants
- Next step will use: task `garden-new`, `scripts/eval-live.py` with a frozen binary
- Run: `bimowl draw examples/villa --planting`
- Decision: D-345
- Open: marks are not on the coloured plan, which shows the same beds and trees; names and numbers of plants do not come back from IFC as lines of the model

### phase-47/02-a-garden-by-night — done (8018e23)
- What exists: `site lights paving|trees|pool|doors [north] [every 3000] [lamp POST]` (`Outdoors`, `Lights` in core; `geom::garden::lamps`, `dark`): posts, spots, lamps under water, one beside each garden door; in pictures at dusk (`render.py outdoors`), layer `L-LITE` on plans, `light` in `qto`/`cost`, IFCLIGHTFIXTURE and back, watts in `stats`; W0638 a way in that stays dark
- Next step will use: `geom::borders`, `site::trees`, the bodies of `site::site`, `outside::draw` for the plan
- Run: `bimowl render examples/villa --shot evening --draft`
- Decision: D-344
- Open: garden lamps hang on no circuit of a board and have no cable; lumens of the usual ones are a guess; `light` does not count them

### phase-47/01-doors-that-slide — done (ef9dfb5)
- What exists: `type door … opens slide infill glass panes 3x1` is sashes on two tracks (`Frame::tracks`, `frames::sliding`): every other one slides, `DoorType::passage` is what opens, for `access` and `rule door width`; on plans with an arrow, in schedules, glass in `qto`, pictures and IFC; the `gate` of a fence has leaves (`borders::gates`), counted with its length; garden furniture is left out of elevations and sections; `forms doors` leads to `layers`
- Next step will use: `geom::borders`, `site paving`, the lamps of `bimowl-light`; `mood dusk` in render
- Run: `bimowl draw examples/villa --level L00`
- Decision: D-343
- Open: the number of sashes does not come back from IFC; no pocket doors, no leaf for a gate in a hedge; a tree on a path is not told (the villa had one)

### phase-47/00-what-the-runs-met — done (6ec898a)
- What exists: W0637, a wall of masonry from 150 mm on that carries and goes over more than 2 m with neither wall nor beam below (`structure::Path::leaps`, `leap`); concrete and massive timber span as beams, thinner masonry is a partition; W0635 names the `eye` that sees over the row; a missing home with a `study` says that it counts as a room; `forms stairs|facades|terrace|hedge …`; `draw --view` names `--elevation`
- Next step will use: `openings` of `type door` (`opens slide`), `model::Edging::gates`
- Run: `bimowl check` of a house with a wall over an open kitchen
- Decision: D-342
- Open: furniture before a door to the garden was told already (W0542, W0543); before a window it is not
