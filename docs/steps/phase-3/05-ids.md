# Phase 3 / 05 — IDS (Information Delivery Specification)

**Goal:** The exported IFC can be checked against buildingSMART IDS files, the standard way
clients state information requirements.

**To do**
- Choose the oracle: IfcTester (IfcOpenShell project, LGPL-3.0, out of process) pinned in
  scripts/requirements-ci.txt — licence and offline use checked, DECISIONS line with the
  fallback.
- Sample IDS files under tests/fixtures/ids/: one the examples meet (storeys named, walls
  typed, base quantities present) and one they fail; CI job runs IfcTester on the example
  IFCs and expects pass / fail accordingly.
- `bimowl ids` is not built now; note in the handoff what a native subset reader would need
  (XML parser without dependencies, entity/attribute/property facets).

**Done when:** the CI job passes and fails as expected; push.

**Out of scope:** Native IDS evaluation, BCF issue export.
