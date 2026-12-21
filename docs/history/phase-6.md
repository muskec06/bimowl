# Phase 6 — older handoff notes

### phase-6/01-step-reader — done (a3dbe7f)
- What exists: crate bimowl-ifcin, src/step.rs (`parse(file, text) -> Result<StepFile,
  Diagnostic>`, `StepFile::{get, follow, of_type, counts, schema}`, `Entity{id, name, args,
  line}`, `Value::{as_id, as_str, as_f64, as_list, as_enum}`), E0601–E0604.
- Next step will use: `StepFile` as the reference the IFClite adapter must match.
- Run: `STEP_TIMES=1 cargo test -q --release -p bimowl-ifcin -- --nocapture` (tower 0.19 s)
- Decision: D-046. Complex instances `#1=(A()B())` give E0601 (none in IFC4 from common tools).

### phase-6/02-ifclite-adapter — done, not adopted (9292f08)
- What exists: decision D-047 only (no code): IFClite v35, MPL-2.0, but very fast major
  churn and a transitive Unicode-3.0 crate (not on the allowed list → owner decision).
- Next step will use: `bimowl_ifcin::step` as the only reader.
- Run: `grep D-047 docs/DECISIONS.md`
- Open: revisit for geometry if 05 shows many skipped non-extruded solids.

### phase-6/03-ifc-to-model — done (29107f4)
- What exists: crates/bimowl-ifcin/src/{import,solid}.rs (`import(file, text) -> Result<Import,
  Diagnostic>`, `Import{project, geometry, source, schema, entities, diags}`; E0605–E0607,
  W0601–W0604), CLI `import [--stats]`, tests/golden/ifcin/foreign.ifc (hand-made).
- Next step will use: `Import.project` + `Import.geometry` in place of `load_sources` + `build`.
- Run: `cargo run -q -p bimowl-cli -- import tests/golden/ifcin/foreign.ifc --stats`
- Decision: D-048. Open: never tried on a file from a real foreign tool (step 05).

### phase-6/04-foreign-takeoff-checks — done (b44edf6)
- What exists: crates/bimowl-cli/src/load.rs (`model(path) -> Model`, `load_ok`), ifcin
  src/recover.rs (lines, sizes, types from prisms), `Import.source: Vec<Source{guid, id, line}>`,
  scripts/ifc-roundtrip.py (0.5 % table, in check.sh and CI), `svg::write_geometry`.
- Next step will use: `bimowl import x.ifc --stats` and `check x.ifc` on IfcOpenShell files.
- Run: `python3 scripts/ifc-roundtrip.py examples/*/` (needs a release build)
- Decision: D-049. Open: sections of an .ifc (no grid is read); preview yes, GLB of an .ifc no.

### phase-6/05a-foreign-fixtures — done (fd66f05)
- What exists: scripts/foreign-ifc.py (building by IfcOpenShell in m and mm, volumes against
  its kernel; in check.sh and CI), solid.rs `Solids::item(e, at, &mut Body, depth)`,
  `Body{solids, cuts}`, `half_space`, `pushed`, `layers`; check.sh runs the oracles in parallel.
- Next step will use: `Solids::item` (new branches for breps), `layers`.
- Run: `python3 scripts/foreign-ifc.py --keep /tmp/f` (needs a release build)
- Decision: D-050. Open: preview ignores voids of non-wall items; public sample files were not
  fetched (no licence-checked source chosen).

### phase-6/05b-faceted-solids — done (4ec56da)
- What exists: crates/bimowl-ifcin/src/mesh.rs (`Mesh::{face, pushed, prisms, largest_side}`,
  `layers`), breps and tessellations in solid.rs `faces`; qto handles stacked solids
  (`plan`, `stacked`, `risers`); foreign-ifc.py has no skipped geometry left.
- Next step will use: nothing of it; phase 7 works on the language (docs/PROJECT.md §5).
- Run: `python3 scripts/foreign-ifc.py` (needs a release build)
- Decision: D-051. Open: never tried on a Revit or Archicad export (needs a file from the owner);
  a leaning beam's length is its plan length.

### phase-6/06-phase-7-plan — done (80b7275)
- What exists: docs/steps/phase-7/01–06 (parameters, regions, rooms by relation, progressive
  design, options, phase-8 plan); phase 6 report; phase 6 table and notes in docs/history/phase-6.md.
- Next step will use: crates/bimowl-core/src/lang/{lexer,parser}.rs (numbers and lengths).
- Run: `cat docs/steps/phase-7/01-parameters.md`
- Open: evals were last run at phase-5/05a (15/15); rerun when the language changes.

## Phase 6 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-step-reader](../steps/phase-6/01-step-reader.md) | done | a3dbe7f |
| [02-ifclite-adapter](../steps/phase-6/02-ifclite-adapter.md) | done (not adopted) | 9292f08 |
| [03-ifc-to-model](../steps/phase-6/03-ifc-to-model.md) | done | 29107f4 |
| [04-foreign-takeoff-checks](../steps/phase-6/04-foreign-takeoff-checks.md) | done | b44edf6 |
| [05a-foreign-fixtures](../steps/phase-6/05a-foreign-fixtures.md) | done | fd66f05 |
| [05b-faceted-solids](../steps/phase-6/05b-faceted-solids.md) | done | 4ec56da |
| [06-phase-7-plan](../steps/phase-6/06-phase-7-plan.md) | done | 80b7275 |
