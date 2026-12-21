# Phase 6 — older handoff notes

### phase-6/01-step-reader — done (a3dbe7f)
- What exists: crate bimowl-ifcin, src/step.rs (`parse(file, text) -> Result<StepFile,
  Diagnostic>`, `StepFile::{get, follow, of_type, counts, schema}`, `Entity{id, name, args,
  line}`, `Value::{as_id, as_str, as_f64, as_list, as_enum}`), E0601–E0604.
- Next step will use: `StepFile` as the reference the IFClite adapter must match.
- Run: `STEP_TIMES=1 cargo test -q --release -p bimowl-ifcin -- --nocapture` (tower 0.19 s)
- Decision: D-046. Complex instances `#1=(A()B())` give E0601 (none in IFC4 from common tools).
