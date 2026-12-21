# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-1/02-step-writer
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-0-phase-end.md
**Completed phases:** 0

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | in progress |
| 2 | Quantities and cost | planned |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | planned |
| 4 | Agent tooling (MCP, prompt, evals) | planned |
| 5 | Drawings (SVG, DXF) | planned |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 1

| Step | Status | Commit |
| --- | --- | --- |
| [01-geometry](steps/phase-1/01-geometry.md) | done | f4846a0 |
| [02-step-writer](steps/phase-1/02-step-writer.md) | pending | |
| [03-ifc-elements](steps/phase-1/03-ifc-elements.md) | pending | |
| [04-glb-and-preview](steps/phase-1/04-glb-and-preview.md) | pending | |
| [05-ifc-validation](steps/phase-1/05-ifc-validation.md) | pending | |
| [06-phase-2-plan](steps/phase-1/06-phase-2-plan.md) | pending | |

## Handoff notes (last 3)

### phase-1/01-geometry — done (f4846a0)
- What exists: crate `bimowl-geom` — `build(&Project) -> Geometry{items: Vec<Item>}`,
  `Item{id, kind, material, solids, voids}`, `Prism{profile, z0, z1}`, `Profile::{Polygon{outer,
  holes}, Circle}`, `area`, `volume`, `net_volume`; `TOP_STOREY` 3000, `MAX_RISER` 175.
- Next step will use: `Geometry::items` in model order; wall voids = hosted doors/windows/openings.
- Run: `cargo test -q -p bimowl-geom`
- Decision: all elements are vertical prisms in world coordinates (beams too); stairs are
  stacked step blocks; doors/windows carry the same box as their void.
- Open: no wall joins (corners overlap); tower geometry 0.07 s in a release test.

### 05-phase-1-plan — done (e0a4a04)
- What exists: docs/steps/phase-1/01…06; phase 0 table and notes in docs/history/phase-0.md.
- Phase 0 vs PROJECT.md §5: all listed outcomes exist. Missing vs §7: tower-30 has 7,617
  elements (target ~20,000, needs facade detail); a level cannot `use` two templates.
- Next step will use: `resolve::load` → `Project`; `Project::wall_endpoints`, `storey_height`.
- Run: `cargo run -q -p bimowl-cli -- stats examples/tower-30`
- Decision: D-023 (number format), D-024 (phase 1 crates).
- Open: BuildingML not read yet; phase-1/02 reads it before writing the STEP writer.

### 04-example-buildings — done (9d2040c)
- What exists: examples/{house,residential-6,tower-30}/main.bimowl; `bimowl stats [--json]`;
  `resolve::load_sources` (files + line counts), `resolve::thousands`; tests/golden/examples/;
  scripts/readme-numbers.py (`--check` in check.sh); CI checks every example.
- Next step will use: `resolve::load` → `Project` as the input of the phase-1 IFC writer.
- Run: `cargo run -q -p bimowl-cli -- stats examples/tower-30`
- Decision: `as` on a multi-element statement names them `name.1`, `name.2` (was E0107).
- Open: one template per level; tower-30 at 7,617 elements (target ~20,000) — see report.

### 04-example-buildings — done (9d2040c)
- What exists: examples/{house,residential-6,tower-30}/main.bimowl; `bimowl stats [--json]`;
  `resolve::load_sources` (files + line counts), `resolve::thousands`; tests/golden/examples/;
  scripts/readme-numbers.py (`--check` in check.sh); CI checks every example.
- Next step will use: `resolve::load` → `Project` as the input of the phase-1 IFC writer.
- Run: `cargo run -q -p bimowl-cli -- stats examples/tower-30`
- Decision: `as` on a multi-element statement names them `name.1`, `name.2` (was E0107).
- Open: one template per level; tower-30 at 7,617 elements (target ~20,000) — see report.

### 03-resolve-and-check — done (f1249db)
- What exists: `bimowl_core::resolve` — `load(entry, &dyn Loader) -> (Option<Project>, Vec<Diagnostic>)`,
  `FsLoader`/`MemLoader`, `summary(project, diags)`, `count`, `dump(&Project)`, `expand_range`;
  resolve/elements.rs (templates, overrides, hosts, type checks). CLI `bimowl check <file|dir>`.
- Next step will use: `resolve::load` + `Project::count_by_kind` for `bimowl stats`.
- Run: `cargo run -q -p bimowl-cli -- check tests/golden/lang/tower-30.bimowl`
- Decision: D-022. Codes E0101–E0116, W0101–W0104 each covered in tests/golden/resolve/.
- Open: tower-30 design file gives 4,842 elements; the §7 target (~20,000) needs facade detail.

## Tried and rejected
- (none yet)
