# Phase 1 / 02 — IFC4 STEP writer and spatial structure

**Goal:** An own, dependency-free IFC4 STEP (ISO 10303-21) writer and the spatial tree.

**To do**
- First read how BuildingML writes IFC4 STEP (MIT): entity numbering, header, unit setup.
  Borrow ideas only; if any code is adapted, attribute it in NOTICE.md (D-010).
- New crate `bimowl-ifc`: `StepWriter` (entity ids `#n` in write order, strings escaped per
  ISO 10303-21, enums `.X.`, `$`, lists), number format of D-023.
- Header (FILE_DESCRIPTION, FILE_NAME with a fixed timestamp from the model or
  `1970-01-01T00:00:00` so output is byte-identical, FILE_SCHEMA(('IFC4'))).
- IfcProject with millimetre length unit, IfcGeometricRepresentationContext, IfcSite,
  IfcBuilding, one IfcBuildingStorey per level (Elevation), IfcRelAggregates, IfcGrid with
  IfcGridAxis per axis.
- GlobalIds from `ifc_global_id` (D-019) for every rooted entity; containers use
  `<project>/site`, `<project>/building`, `<level>` paths.
- Golden test: house spatial structure as a STEP text file; writing twice gives identical bytes.

**Done when:** check is clean; golden STEP file committed (small, text); push.

**Out of scope:** Element geometry (step 03), validation tooling (step 05).
