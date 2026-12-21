# Phase 6 / 05a — Models from other tools

**Goal:** Prove the import on IFC files that bimowl did not write.

**To do**
- CI generates foreign fixtures with IfcOpenShell (`ifcopenshell.api`, already a CI oracle):
  a small building with walls, slabs, openings, doors, windows and two storeys, written by
  a script in scripts/ (no IFC files in git).
- Optional public samples with a permissive licence, downloaded in CI by pinned URL and
  checksum; skipped offline.
- Read what the fixtures show missing: mapped items, clipped walls, steel profiles,
  sideways extrusions (split from step 05; breps are 05b).
- Report: what was read, what was skipped and why; README line from a script.

**Done when:** foreign fixtures import with zero errors in CI and the skip counts are
reported; push.

**Out of scope:** Revit-specific quirks beyond what the fixtures show (phase 10 bridges).
