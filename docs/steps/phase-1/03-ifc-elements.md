# Phase 1 / 03 — IFC elements, types and materials

**Goal:** Every model element in the IFC file with the right class, geometry and relations.

**To do**
- Classes: IfcWall, IfcSlab (FLOOR / ROOF on the top level), IfcColumn, IfcBeam,
  IfcOpeningElement + IfcRelVoidsElement, IfcDoor / IfcWindow + IfcRelFillsElement, IfcSpace
  (IfcRelAggregates under the storey), IfcStair (one flight).
- Geometry from `bimowl-geom`: IfcExtrudedAreaSolid over IfcArbitraryClosedProfileDef /
  IfcRectangleProfileDef / IfcCircleProfileDef; IfcLocalPlacement relative to the storey.
- Types: IfcWallType, IfcSlabType, IfcColumnType, IfcBeamType, IfcDoorType, IfcWindowType with
  IfcRelDefinesByType; IfcMaterial per type material + IfcRelAssociatesMaterial
  (IfcMaterialLayerSet for walls and slabs with the type thickness).
- Pset_*Common basics (IsExternal for facade walls is a later step; skip unknowns).
- CLI: `bimowl build <file|dir> [-o out.ifc]` writes IFC and prints `wrote out.ifc: N entities,
  M elements, K bytes`.
- Golden test: house IFC committed (text, small); tower IFC only via `bimowl build` + counts.

**Done when:** check is clean; tower-30 IFC builds in under 2 s (release, §7); push.

**Out of scope:** Validation in CI (step 05), quantities (phase 2).
