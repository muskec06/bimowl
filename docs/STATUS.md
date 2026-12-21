# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-5/06-phase-6-plan
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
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
| [05b-elevations](steps/phase-5/05b-elevations.md) | done | 5dd5594 |
| [06-phase-6-plan](steps/phase-5/06-phase-6-plan.md) | pending | |

## Handoff notes (last 3)

### phase-5/05b-elevations — done (5dd5594)
- What exists: section.rs `elevation(p, g, Look)` (every element projected, outline unless a
  strictly nearer wall/column/slab covers it; ground line, levels, axes); `axes(p, family, …)`;
  CLI/MCP `draw --elevation north|south|east|west`; `--all` = plans + sections + 4 elevations.
- Next step will use: phase 5 is complete: docs/PROJECT.md §5 phase 6 for the step files.
- Run: `cargo run -q -p bimowl-cli -- draw examples/tower-30 --elevation south -o /tmp/e.svg`
- Decision: D-045. Open: interior seen through glazing is not drawn (cover ignores openings).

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

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
