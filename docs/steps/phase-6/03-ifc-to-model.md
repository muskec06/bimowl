# Phase 6 / 03 — IFC to model geometry

**Goal:** Turn a foreign IFC4 file into the same `Geometry` (items of prisms) and element
list that our own model produces, so every later tool works on it unchanged.

**To do**
- Map IfcProject/IfcBuilding/IfcBuildingStorey → levels (name, elevation); IfcWall,
  IfcSlab, IfcColumn, IfcBeam, IfcDoor, IfcWindow, IfcSpace, IfcStair, IfcOpeningElement
  (voids via IfcRelVoidsElement) → items with kind, material and GlobalId.
- Geometry: IfcExtrudedAreaSolid (rectangle, arbitrary closed, circle profiles) with
  IfcLocalPlacement chains and IfcAxis2Placement3D, vertical extrusion only; anything else
  (Brep, CSG, swept, tilted) → one W06xx warning per element kind with a count, element
  skipped.
- `bimowl import <file.ifc> [--stats]`: summary of storeys, elements by class, skipped.
- Tests: round trip of the three examples (our IFC → import → same element count per
  kind, same volumes within 0.1 %).

**Done when:** round trip green; push.

**Out of scope:** Writing imported models back as `.bimowl` text (later), IFC2X3.
