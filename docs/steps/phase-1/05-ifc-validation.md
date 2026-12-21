# Phase 1 / 05 — IFC validation in CI

**Goal:** Prove the exported IFC is valid with an independent tool, on every push (D-010).

**To do**
- CI job `ifc-validate` (GitHub Actions, ubuntu): pip install a pinned `ifcopenshell`,
  `bimowl build` all three examples, then a script `scripts/ifc-validate.py` that opens each
  file, runs `ifcopenshell.validate`, and compares counts per IFC class with `bimowl stats
  --json` (walls, slabs, columns, …, storeys = levels).
- Same script runs in the session container when ifcopenshell installs there; when it does
  not, the job is the oracle and check.sh skips it with one line (D-007).
- Quantity spot check: IfcOpenShell geometry volume of house walls vs `bimowl-geom` volume,
  within 0.5 % (§7 criterion, first instance).
- IFC files are CI artifacts only, never committed beyond the small golden ones.

**Done when:** the CI job is green on main; a deliberately broken IFC (test fixture) fails it.

**Out of scope:** Revit import test (manual, phase 10), IFC reading (phase 6).
