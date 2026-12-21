# Phase 8 history

### phase-8/01a-railings — done (65b34ad)
- What exists: `Kind::Railing` (last kind), model `Railing{railing_type, path}`, `RailingType`,
  `Infill`; geom `railing(t, a, b, z)`; IFC `IfcRailing` out and in; layer A-HRAL; lint W0508;
  sample price item RAILING; goldens lang/err-railings, resolve/railings. Step 01 split in 01a/01b.
- Next step will use: elements.rs `ElementData::Railing` and `B::hosted` (each bay), qto summary.rs
  `summary`, lint W0507 `GRID_MARGIN`.
- Run: `cargo run -q -p bimowl-cli -- preview tests/golden/resolve/railings.bimowl -o /tmp/r.svg`
- Decision: D-057.
- Open: no example uses a railing yet; no curved or sloping (stair) rails; clash ignores railings.

### phase-8/01b-balconies — done (225edcc)
- What exists: resolve/balconies.rs (`B::balcony`, E0127), rooms.rs `half_on`, `Slab.balcony`,
  `Draft.balcony` (`remove/replace balcony`), `at` with `each bay`, doors `each bay`; qto
  `Summary.balcony`; lint W0509; IFC ObjectType BALCONY out and in; draw `balcony_points`;
  residential-6: 25 balconies, 145 → 132 m of railing to stay inside its budget.
- Next step will use: bimowl-glb/src/svg.rs (`faces`, coverage raster, `write_geometry`).
- Run: `cargo run -q -p bimowl-cli -- check examples/residential-6`
- Decision: D-058.
- Open: preview paints some hidden walls over roofs (older than this step) → 01c; wide doors are
  drawn as one leaf; balconies only on the outermost axes.
