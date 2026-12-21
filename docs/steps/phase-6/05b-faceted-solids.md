# Phase 6 / 05b — Faceted solids

**Goal:** Read the geometry that is not swept: breps, tessellations and tilted extrusions,
the most common reason for a skipped element after 05a.

**To do**
- IfcFacetedBrep, IfcTriangulatedFaceSet, IfcPolygonalFaceSet, and extrusions that are
  neither vertical nor horizontal → closed mesh → stack of vertical prisms: exact where the
  sides are vertical, layers of at most 100 mm sampled at half height elsewhere.
- A mesh that is not closed is refused with a reason, never guessed.
- foreign-ifc.py: brep and tessellated elements, a pitched roof slab, a stair; volumes
  against the IfcOpenShell kernel within 0.5 %.
- Decide whether D-047 (no IFClite) needs another look.

**Done when:** the foreign building is read without a W0601 in CI; push.

**Out of scope:** Curved surfaces (IfcAdvancedBrep, revolved and swept-disk solids).
