# Phase 9 history

### phase-9/01-load-path — done (eb7f671)
- What exists: crate `bimowl-structure` (`path(p, g) -> Path{columns, walls, beams, slabs}` with `On::Ground|Element(i)`, `findings`); W0504, W0515, W0516, W0517 in `check`; `bimowl structure [--json]` and the MCP tool
- Next step will use: `Path.slabs[].on`, `Path.columns`, geometry prisms with holes; new language line for loads and `density` on types (core lang + LANGUAGE.md)
- Run: `cargo run -q -p bimowl-cli -- structure examples/tower-30`
- Decision: D-070
- Open: doors under a beam end, slab voids' edges and foundations are not looked at; a bearing wall that touches one column counts as carried

### phase-9/02-tributary-areas — done (046152b)
- What exists: `load <use>|* live … dead … [on <levels>]` (core `Project.loads`), `density` on types (`Types.density`, `model::density(word)`); structure loads.rs `take_down(p, g) -> TakeDown{feet: Vec<Foot{element, area, area_above, load: Weight, on_ground}>, total, lost, bare, unknown}`; `bimowl structure --loads [--json]`, MCP `loads`
- Next step will use: `Foot.load.sum()` over the column's section, `Path.beams` ends for spans, `Path.slabs[].on` and `away` for slab spans, brief `Subject`
- Run: `cargo run -q --release -p bimowl-cli -- structure examples/residential-6 --loads`
- Decision: D-071 (no GPU, owner), D-072
- Open: overlaps of slab, beam and column count twice (a little high); no live load on stairs; tower-30 has no `load` lines (148 of <150 source lines); --loads takes 1.2 s there
