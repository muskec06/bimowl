# Phase 17 history

### phase-17/01-what-nobody-warned-of — done (b4da193)
- What exists: crates/bimowl-lint/src/rooms.rs (`Plan`: the rooms and gaps of a level and which touch, `way`; W0562 no entrance, W0563 through a bedroom or bath), `open_roofs` (W0564) and W0561 overlapping openings in lib.rs; `foot` in access.rs
- Mended: examples/house (hall reaches the second bedroom; its brief asks 45 m2 of bedrooms), the tutorial, fixtures wing and savoye, the reference of podium-new (open lift shaft). curves and expand of tests/golden/resolve keep overlapping windows: they are not linted
- Next step will use: `p.site.ground`, bimowl-homes `Size` for areas, `rules tr` (docs/RULES.md)
- Run: `target/release/bimowl check examples/house`
- Decision: D-171
- Open: evals/tasks/house-clash still starts with the old house (W0563), its score does not ask for that
