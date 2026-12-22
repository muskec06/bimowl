# Phase 10 / 05db — Layers and finishes one can see

**Goal:** What 05da counts is also in the drawings, the picture and the IFC.

**To do**
- Ceilings as bodies: `drop` below the slab, thickness from the finish or 12.5 mm; in GLB, preview,
  sections and as IfcCovering (CEILING) of the space; floors and walls as IfcCovering without a
  body, with areas, so that a second program can take them off.
- Layer lines in plans and sections at 1:50 and larger, hatch per layer; the core stands out.
- The order of layers in IFC follows the outside of each wall (IfcMaterialLayerSetUsage).
- A layered slab shows its top layer from above and its lowest from below; a ramp and stair stay.
- A ceiling lower than a door or window head, or below the beams it should hide: a warning.

**Done when:** examples/office shows all of it in DXF, GLB and IFC, IfcOpenShell measures the same
ceiling areas as `qto --by layer`; push.

**Out of scope:** Raised floors, ceiling grids, tiles one by one; services in the ceiling (phase 11).
