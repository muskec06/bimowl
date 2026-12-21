# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** 04-example-buildings
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** none
**Completed phases:** none

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | in progress |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | planned |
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

## Phase 0

| Step | Status | Commit |
| --- | --- | --- |
| [01-model-core](steps/phase-0/01-model-core.md) | done | 5b8bb3a |
| [02-language-v0](steps/phase-0/02-language-v0.md) | done | db97882 |
| [03-resolve-and-check](steps/phase-0/03-resolve-and-check.md) | done | f1249db |
| [04-example-buildings](steps/phase-0/04-example-buildings.md) | pending | |
| [05-phase-1-plan](steps/phase-0/05-phase-1-plan.md) | pending | |

## Handoff notes (last 3)

### 03-resolve-and-check — done (f1249db)
- What exists: `bimowl_core::resolve` — `load(entry, &dyn Loader) -> (Option<Project>, Vec<Diagnostic>)`,
  `FsLoader`/`MemLoader`, `summary(project, diags)`, `count`, `dump(&Project)`, `expand_range`;
  resolve/elements.rs (templates, overrides, hosts, type checks). CLI `bimowl check <file|dir>`.
- Next step will use: `resolve::load` + `Project::count_by_kind` for `bimowl stats`.
- Run: `cargo run -q -p bimowl-cli -- check tests/golden/lang/tower-30.bimowl`
- Decision: D-022. Codes E0101–E0116, W0101–W0104 each covered in tests/golden/resolve/.
- Open: tower-30 design file gives 4,842 elements; the §7 target (~20,000) needs facade detail.

### 02-language-v0 — done (db97882)
- What exists: docs/LANGUAGE.md (grammar + naming rules), `bimowl_core::lang::parse(file, src)
  -> (ast::File, Vec<Diagnostic>)`, `lang::ast` (`StmtKind`, `BodyKind`, `ElemStmt`, `Clause`,
  `AnchorPat`, `NameItem`, `Selector`, `File::summary`), golden tests tests/golden/lang/*.bimowl.
- Next step will use: `ast::File` → model; the naming/semantics rules in LANGUAGE.md "Elements".
- Run: `BLESS=1 cargo test -p bimowl-core --test lang_golden` to regenerate goldens.
- Decision: D-021. Design test tests/golden/lang/tower-30.bimowl: 97 lines, parses clean.
- Open: parser checks clause allow-lists and required clauses; combos (e.g. `to` without
  `from`, `between` without `on`) are for the resolver.

### 01-model-core — done (5b8bb3a)
- What exists: `bimowl_core::model` — `Project` (`level`, `level_above`, `storey_height`, `element`,
  `elements_on`, `elements_of`, `count_by_kind`, `wall_endpoints`), `Grid` (`axis`, `point`, `resolve`,
  `intersections`), `GridRef::parse("A/1")`, `Anchor{grid,dx,dy}`, `Element{level,name,data}`, `Kind`,
  `ElementId` (`L03/column/C-2`), `ifc_global_id(ns, &id)`, `Types`, `ProjectBuilder`.
- Next step will use: `ProjectBuilder`/`Project` fields as the AST→model target; `Kind::parse`.
- Run: `cargo test -q -p bimowl-core model`
- Decision: D-018 (Mm alias), D-019 (GlobalId), D-020 (placement conventions).
- Open: builder does no validation; duplicate IDs and unknown refs are for 03-resolve-and-check.

## Tried and rejected
- (none yet)
