# Phase 47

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
