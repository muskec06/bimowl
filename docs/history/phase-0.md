# Phase 0 history

Older handoff notes, moved from STATUS.md.

### planning — done (45c9be6)
- What exists: session structure (CLAUDE.md, docs/), cargo workspace, `bimowl-core::diag`
  (`Diagnostic`, `Severity`, `Display` in the D-006 format), CLI `bimowl --version|--help`, CI.
- Next step will use: `bimowl_core::diag::Diagnostic::{error, warning, with_hint}`.
- Run: `bash scripts/check.sh`
- Decision: D-001 … D-013.
- Open: questions in docs/PROJECT.md §9 (none blocks phase 0).

### 01-model-core — done (5b8bb3a)
- What exists: `bimowl_core::model` — `Project` (`level`, `level_above`, `storey_height`, `element`,
  `elements_on`, `elements_of`, `count_by_kind`, `wall_endpoints`), `Grid` (`axis`, `point`, `resolve`,
  `intersections`), `GridRef::parse("A/1")`, `Anchor{grid,dx,dy}`, `Element{level,name,data}`, `Kind`,
  `ElementId` (`L03/column/C-2`), `ifc_global_id(ns, &id)`, `Types`, `ProjectBuilder`.
- Next step will use: `ProjectBuilder`/`Project` fields as the AST→model target; `Kind::parse`.
- Run: `cargo test -q -p bimowl-core model`
- Decision: D-018 (Mm alias), D-019 (GlobalId), D-020 (placement conventions).
- Open: builder does no validation; duplicate IDs and unknown refs are for 03-resolve-and-check.

### 02-language-v0 — done (db97882)
- What exists: docs/LANGUAGE.md (grammar + naming rules), `bimowl_core::lang::parse(file, src)
  -> (ast::File, Vec<Diagnostic>)`, `lang::ast` (`StmtKind`, `BodyKind`, `ElemStmt`, `Clause`,
  `AnchorPat`, `NameItem`, `Selector`, `File::summary`), golden tests tests/golden/lang/*.bimowl.
- Next step will use: `ast::File` → model; the naming/semantics rules in LANGUAGE.md "Elements".
- Run: `BLESS=1 cargo test -p bimowl-core --test lang_golden` to regenerate goldens.
- Decision: D-021. Design test tests/golden/lang/tower-30.bimowl: 97 lines, parses clean.
- Open: parser checks clause allow-lists and required clauses; combos (e.g. `to` without
  `from`, `between` without `on`) are for the resolver.


## Phase 0

| Step | Status | Commit |
| --- | --- | --- |
| [01-model-core](../steps/phase-0/01-model-core.md) | done | 5b8bb3a |
| [02-language-v0](../steps/phase-0/02-language-v0.md) | done | db97882 |
| [03-resolve-and-check](../steps/phase-0/03-resolve-and-check.md) | done | f1249db |
| [04-example-buildings](../steps/phase-0/04-example-buildings.md) | done | 9d2040c |
| [05-phase-1-plan](../steps/phase-0/05-phase-1-plan.md) | done | e0a4a04 |


### 03-resolve-and-check — done (f1249db)
- What exists: `bimowl_core::resolve` — `load(entry, &dyn Loader) -> (Option<Project>, Vec<Diagnostic>)`,
  `FsLoader`/`MemLoader`, `summary(project, diags)`, `count`, `dump(&Project)`, `expand_range`;
  resolve/elements.rs (templates, overrides, hosts, type checks). CLI `bimowl check <file|dir>`.
- Next step will use: `resolve::load` + `Project::count_by_kind` for `bimowl stats`.
- Run: `cargo run -q -p bimowl-cli -- check tests/golden/lang/tower-30.bimowl`
- Decision: D-022. Codes E0101–E0116, W0101–W0104 each covered in tests/golden/resolve/.
- Open: tower-30 design file gives 4,842 elements; the §7 target (~20,000) needs facade detail.


### 04-example-buildings — done (9d2040c)
- What exists: examples/{house,residential-6,tower-30}/main.bimowl; `bimowl stats [--json]`;
  `resolve::load_sources` (files + line counts), `resolve::thousands`; tests/golden/examples/;
  scripts/readme-numbers.py (`--check` in check.sh); CI checks every example.
- Next step will use: `resolve::load` → `Project` as the input of the phase-1 IFC writer.
- Run: `cargo run -q -p bimowl-cli -- stats examples/tower-30`
- Decision: `as` on a multi-element statement names them `name.1`, `name.2` (was E0107).
- Open: one template per level; tower-30 at 7,617 elements (target ~20,000) — see report.


### 05-phase-1-plan — done (e0a4a04)
- What exists: docs/steps/phase-1/01…06; phase 0 table and notes in docs/history/phase-0.md.
- Phase 0 vs PROJECT.md §5: all listed outcomes exist. Missing vs §7: tower-30 has 7,617
  elements (target ~20,000, needs facade detail); a level cannot `use` two templates.
- Next step will use: `resolve::load` → `Project`; `Project::wall_endpoints`, `storey_height`.
- Run: `cargo run -q -p bimowl-cli -- stats examples/tower-30`
- Decision: D-023 (number format), D-024 (phase 1 crates).
- Open: BuildingML not read yet; phase-1/02 reads it before writing the STEP writer.

