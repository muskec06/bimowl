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
