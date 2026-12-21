# Phase 5 history

Handoff notes moved out of STATUS.md.

### phase-5/01-plan-cut — done (3adc0fb)
- What exists: crate `bimowl-draw` (`plan(&Project, &Geometry, level, cut) -> Option<Drawing>`,
  `Drawing{title, prims}`, `Prim{layer, id, shape}`, `Shape::{Line, Polygon, Hatch, Circle,
  Arc, Text}`, `LAYERS`, `counts`, `bounds`, `dump`, `r1`; `merged_outline`, `Frame`).
- Next step will use: `Drawing.bounds()` for the sheet, layer names for CSS classes, Hatch
  `class` = material word, Arc angles CCW in degrees (SVG y axis flips).
- Run: `cargo test -q -p bimowl-draw` (goldens tests/golden/draw/)
- Decision: D-040. Open: door swing side is fixed (+normal), beams above the cut not drawn.

### phase-5/02-plan-svg — done (8fdcaf1)
- What exists: bimowl-draw/src/svg.rs (`svg(&Drawing, subtitle) -> String`, `scale`,
  `SCALES`, A3 sheet, title block); CLI `bimowl draw <model> --level L [-o f] | --all [-o dir]`;
  MCP `draw`; goldens tests/golden/draw/house-L00.svg; CI artifact out/plans/.
- Next step will use: `Shape` enum (add a dimension shape), `Place` paper transform in svg.rs,
  qto rows for room labels.
- Run: `cargo run -q -p bimowl-cli -- draw examples/tower-30 --level L05 -o /tmp/p.svg`
- Decision: D-041. Tower plans 1:200, ~80 KB each.

### phase-5/03-dimensions — done (5a6560f)
- What exists: bimowl-draw `Shape::Dim(a, b, off)`, `dim_text`, layers A-ANNO and A-DIMS,
  `dimensions()` (facade, grid and overall chains, level mark), `Labels::place` (collision
  shifts), door/window tags; svg.rs `dim()` (ticks, turned text) and `fit_scale(w, h)`.
- Next step will use: `Drawing.prims` incl. Dim (DXF DIMENSION or line+text), `LAYERS` (13).
- Run: `cargo test -q -p bimowl-draw` (dimension test checks grid spacing and qto length)
- Decision: D-042. Open: tiny 300 mm wall-end texts crowd at corners; facade chains of a
  non-rectangular footprint only use the extreme sides.

### phase-5/04-dxf — done (f3b2dc0)
- What exists: crate bimowl-dxf (`dxf(&Drawing, subtitle) -> String`: R2000 tables, LTYPE
  CENTER/DASHED, layers with colour/weight, HATCH SOLID/ANSI31, DIMENSION + *Dn blocks, XDATA
  ids, LAYOUT objects); CLI/MCP `draw --dxf`; scripts/dxf-check.py (ezdxf audit) in check.sh + CI.
- Next step will use: `Drawing` → `svg::svg` and `bimowl_dxf::dxf` unchanged for sections.
- Run: `python3 scripts/dxf-check.py examples/*/` (needs target/release/bimowl, ezdxf)
- Decision: D-043. Step file said `--dxf plan.dxf`; `--dxf` is a switch with `-o`, so `--all` works.
- Open: not opened in AutoCAD/BricsCAD/LibreCAD (no such program here); ezdxf is the only oracle.

## Phase 5 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-plan-cut](../steps/phase-5/01-plan-cut.md) | done | 3adc0fb |
| [02-plan-svg](../steps/phase-5/02-plan-svg.md) | done | 8fdcaf1 |
| [03-dimensions](../steps/phase-5/03-dimensions.md) | done | 5a6560f |
| [04-dxf](../steps/phase-5/04-dxf.md) | done | f3b2dc0 |
| [05a-sections](../steps/phase-5/05a-sections.md) | done | 0615716 |
| [05b-elevations](../steps/phase-5/05b-elevations.md) | done | 5dd5594 |
| [06-phase-6-plan](../steps/phase-5/06-phase-6-plan.md) | done | 607ac7b |

### phase-5/05a-sections — done (0615716)
- What exists: core `section` statement (ast `StmtKind::Section`, `Project.sections:
  Vec<SectionCut>`, `Look`, E0117–E0120); bimowl-draw/src/section.rs (`section(p, g, name)`,
  `Plane` cut/extent, `rect_minus`, `Behind::project`, `levels`, `axes`); CLI `--section`.
- Next step will use: `Plane` with look = −facade normal for elevations, `levels`, `axes`.
- Run: `cargo run -q -p bimowl-cli -- draw examples/house --section S1 -o /tmp/s.svg`
- Decision: D-044. Step 05 split into 05a/05b (elevations). Examples declare S1 at file end
  (eval runs edit by line number). Open: cut stair shows one step only.

### phase-5/05b-elevations — done (5dd5594)
- What exists: section.rs `elevation(p, g, Look)` (every element projected, outline unless a
  strictly nearer wall/column/slab covers it; ground line, levels, axes); `axes(p, family, …)`;
  CLI/MCP `draw --elevation north|south|east|west`; `--all` = plans + sections + 4 elevations.
- Next step will use: phase 5 is complete: docs/PROJECT.md §5 phase 6 for the step files.
- Run: `cargo run -q -p bimowl-cli -- draw examples/tower-30 --elevation south -o /tmp/e.svg`
- Decision: D-045. Open: interior seen through glazing is not drawn (cover ignores openings).

### phase-5/06-phase-6-plan — done (607ac7b)
- What exists: docs/steps/phase-6/01–06 (own STEP reader, IFClite adapter decision, IFC to
  geometry, takeoff/checks/drawings on .ifc, foreign fixtures from IfcOpenShell, phase-7
  plan); phase 5 report; phase 5 table and notes in docs/history/phase-5.md.
- Next step will use: our IFC writer output (crates/bimowl-ifc) as the first parser input.
- Run: `cat docs/steps/phase-6/01-step-reader.md`
