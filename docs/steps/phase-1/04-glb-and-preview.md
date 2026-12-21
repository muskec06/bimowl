# Phase 1 / 04 — GLB export and axonometric SVG preview

**Goal:** A 3D file any viewer opens and a picture the agent can look at (D-016).

**To do**
- New crate `bimowl-glb` (no dependencies): glTF 2.0 binary writer — JSON chunk + BIN chunk,
  one mesh per element kind and type, one material per type (base colour from a small fixed
  palette by material word: concrete, masonry, glass, gypsum, …), metres, Y up, f32,
  deterministic buffer order. Triangulate prism caps (ear clipping, holes for slab voids).
- `bimowl build --glb out.glb`; node names are element IDs.
- `bimowl preview <file|dir> [-o out.svg] [--level L03]`: axonometric SVG (30°/30° or
  isometric), painter's order by depth, one `<g id>` per element with its ID, fills per
  material, hidden-line by ordering only. Small enough for an agent to read (< 500 KB for
  the tower, levels collapsed if needed).
- Golden tests: GLB header/JSON chunk of the house (binary not committed: compare a hash),
  SVG of the house committed.

**Done when:** check is clean; tower GLB and SVG build; house SVG looks right when rendered
in the session (screenshot only for checking, not committed); push.

**Out of scope:** Render bridge (phase 8), web viewer (phase 11), textures.
