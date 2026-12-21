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
