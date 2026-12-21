# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-8/01c-preview-order
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-7-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | done |
| 5 | Drawings (SVG, DXF) | done |
| 6 | IFC in (own reader) | done |
| 7 | Constraints and options | done |
| 8 | Visualization (photoreal stills and video) | in progress |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 8

| Step | Status | Commit |
| --- | --- | --- |
| [01a-railings](steps/phase-8/01a-railings.md) | done | 65b34ad |
| [01b-balconies](steps/phase-8/01b-balconies.md) | done | 225edcc |
| [01c-preview-order](steps/phase-8/01c-preview-order.md) | pending | |
| [02-frames-and-curtain-walls](steps/phase-8/02-frames-and-curtain-walls.md) | pending | |
| [03-looks-and-site](steps/phase-8/03-looks-and-site.md) | pending | |
| [04-shots](steps/phase-8/04-shots.md) | pending | |
| [05-blender-bridge](steps/phase-8/05-blender-bridge.md) | pending | |
| [06-material-library](steps/phase-8/06-material-library.md) | pending | |
| [07-walkthrough-video](steps/phase-8/07-walkthrough-video.md) | pending | |
| [08-phase-9-plan](steps/phase-8/08-phase-9-plan.md) | pending | |

## Handoff notes (last 3)

### phase-7/01b-balconies — done (225edcc)
- What exists: resolve/balconies.rs (`B::balcony`, E0127), rooms.rs `half_on`, `Slab.balcony`,
  `Draft.balcony` (`remove/replace balcony`), `at` with `each bay`, doors `each bay`; qto
  `Summary.balcony`; lint W0509; IFC ObjectType BALCONY out and in; draw `balcony_points`;
  residential-6: 25 balconies, 145 → 132 m of railing to stay inside its budget.
- Next step will use: bimowl-glb/src/svg.rs (`faces`, coverage raster, `write_geometry`).
- Run: `cargo run -q -p bimowl-cli -- check examples/residential-6`
- Decision: D-058.
- Open: preview paints some hidden walls over roofs (older than this step) → 01c; wide doors are
  drawn as one leaf; balconies only on the outermost axes.

### phase-7/01a-railings — done (65b34ad)
- What exists: `Kind::Railing` (last kind), model `Railing{railing_type, path}`, `RailingType`,
  `Infill`; geom `railing(t, a, b, z)`; IFC `IfcRailing` out and in; layer A-HRAL; lint W0508;
  sample price item RAILING; goldens lang/err-railings, resolve/railings. Step 01 split in 01a/01b.
- Next step will use: elements.rs `ElementData::Railing` and `B::hosted` (each bay), qto summary.rs
  `summary`, lint W0507 `GRID_MARGIN`.
- Run: `cargo run -q -p bimowl-cli -- preview tests/golden/resolve/railings.bimowl -o /tmp/r.svg`
- Decision: D-057.
- Open: no example uses a railing yet; no curved or sloping (stair) rails; clash ignores railings.

### phase-7/06-phase-8-plan — done (591d80f)
- What exists: docs/steps/phase-8/01–08 (railings and balconies, frames and curtain walls, looks
  and site, shots, Blender bridge, material library, video, phase-9 plan); phase 7 report.
- Next step will use: resolve/elements.rs `B` (wall and slab placement), model/element.rs `Kind`,
  bimowl-qto/src/summary.rs (balconies must not hide the facade behind them).
- Run: `cat docs/steps/phase-8/01a-railings.md`
- Decision: none. download.blender.org, Poly Haven and ambientCG answer from the container (HTTP 200).
- Open: no live eval run used `option` or `compare` yet.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
