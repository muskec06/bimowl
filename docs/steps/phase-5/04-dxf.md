# Phase 5 / 04 — Layered DXF

**Goal:** The same drawings as DXF that opens in AutoCAD, BricsCAD and LibreCAD with layers,
line types and real dimension entities.

**To do**
- Crate `bimowl-dxf`: own DXF writer (AC1015/R2000 ASCII), TABLES (LAYER, LTYPE, STYLE,
  DIMSTYLE), ENTITIES (LWPOLYLINE, HATCH, TEXT/MTEXT, DIMENSION with block), handles
  deterministic; units mm.
- `bimowl draw … --dxf plan.dxf`; MCP argument.
- CI oracle: `ezdxf` (MIT, pinned in scripts/requirements-ci.txt) audits every example DXF
  with zero errors and checks layer names and entity counts against the `Drawing`.
- DECISIONS line: writer choice and the ezdxf fallback.

**Done when:** ezdxf audit clean in CI on every example; push.

**Out of scope:** DWG (phase 10 converter), paper space layouts beyond one sheet.
