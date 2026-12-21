# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-5/05b-elevations
**Report counter:** 1 completed step (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-5-interim.md
**Completed phases:** 0, 1, 2, 3, 4

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | done |
| 5 | Drawings (SVG, DXF) | in progress |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 5

| Step | Status | Commit |
| --- | --- | --- |
| [01-plan-cut](steps/phase-5/01-plan-cut.md) | done | 3adc0fb |
| [02-plan-svg](steps/phase-5/02-plan-svg.md) | done | 8fdcaf1 |
| [03-dimensions](steps/phase-5/03-dimensions.md) | done | 5a6560f |
| [04-dxf](steps/phase-5/04-dxf.md) | done | f3b2dc0 |
| [05a-sections](steps/phase-5/05a-sections.md) | done | 0615716 |
| [05b-elevations](steps/phase-5/05b-elevations.md) | pending | |
| [06-phase-6-plan](steps/phase-5/06-phase-6-plan.md) | pending | |

## Handoff notes (last 3)

### phase-5/05a-sections — done (0615716)
- What exists: core `section` statement (ast `StmtKind::Section`, `Project.sections:
  Vec<SectionCut>`, `Look`, E0117–E0120); bimowl-draw/src/section.rs (`section(p, g, name)`,
  `Plane` cut/extent, `rect_minus`, `Behind::project`, `levels`, `axes`); CLI `--section`.
- Next step will use: `Plane` with look = −facade normal for elevations, `levels`, `axes`.
- Run: `cargo run -q -p bimowl-cli -- draw examples/house --section S1 -o /tmp/s.svg`
- Decision: D-044. Step 05 split into 05a/05b (elevations). Examples declare S1 at file end
  (eval runs edit by line number). Open: cut stair shows one step only.

### phase-5/04-dxf — done (f3b2dc0)
- What exists: crate bimowl-dxf (`dxf(&Drawing, subtitle) -> String`: R2000 tables, LTYPE
  CENTER/DASHED, layers with colour/weight, HATCH SOLID/ANSI31, DIMENSION + *Dn blocks, XDATA
  ids, LAYOUT objects); CLI/MCP `draw --dxf`; scripts/dxf-check.py (ezdxf audit) in check.sh + CI.
- Next step will use: `Drawing` → `svg::svg` and `bimowl_dxf::dxf` unchanged for sections.
- Run: `python3 scripts/dxf-check.py examples/*/` (needs target/release/bimowl, ezdxf)
- Decision: D-043. Step file said `--dxf plan.dxf`; `--dxf` is a switch with `-o`, so `--all` works.
- Open: not opened in AutoCAD/BricsCAD/LibreCAD (no such program here); ezdxf is the only oracle.

### phase-5/03-dimensions — done (5a6560f)
- What exists: bimowl-draw `Shape::Dim(a, b, off)`, `dim_text`, layers A-ANNO and A-DIMS,
  `dimensions()` (facade, grid and overall chains, level mark), `Labels::place` (collision
  shifts), door/window tags; svg.rs `dim()` (ticks, turned text) and `fit_scale(w, h)`.
- Next step will use: `Drawing.prims` incl. Dim (DXF DIMENSION or line+text), `LAYERS` (13).
- Run: `cargo test -q -p bimowl-draw` (dimension test checks grid spacing and qto length)
- Decision: D-042. Open: tiny 300 mm wall-end texts crowd at corners; facade chains of a
  non-rectangular footprint only use the extreme sides.

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
