# Phase 11 / 05 — Services in the outputs

**Goal:** Runs arrive in IFC, drawings, 3D and cost like every other element.

**To do**
- Take the exception for runs out of scripts/ifc-roundtrip.py and the note out of `build`.
- IFC: `IfcDuctSegment`, `IfcPipeSegment`, `IfcCableCarrierSegment` with quantities, grouped in an
  `IfcDistributionSystem` per medium and shaft; validated by scripts/ifc-validate.py in the
  IfcOpenShell kernel and by the Revit rules (D-093). Our import reads them back.
- Drawings: a services plan per level (`draw --level L01 --services`), the building in grey, runs in
  their own layers with size labels; DXF, DWG and AutoLISP follow.
- GLB, preview and `render` with a look per medium; price book lines by type and medium.

**Done when:** round trip within 0.5 %, the DXF check knows the new layers, a picture of the office
corridor is looked at; push.

**Out of scope:** Fittings, port connections, schematic diagrams.
