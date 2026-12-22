# Phase 10 / 02 — Clean export for Twinmotion, D5 and Lumion

**Goal:** A GLB that a renderer opens with usable names and materials.

**Facts (2026-12-22):** Twinmotion's documentation names glTF/GLB among its files; its 2026.2
preview drops DXF, DAE and STL. The formats of D5 and Lumion were not confirmed: look them up first.

**To do**
- One material per look with a readable name, one node per level and kind, so that a user can swap
  a material once; panes apart from frames; the ground and trees as their own nodes.
- Only what is missing beside `build --glb` and the Blender bridge; no second writer.
- A page in docs/: which program takes which file, with sources, and what was not tried.
- If D5 or Lumion needs another format (FBX is proprietary), say so instead of adding one.

**Done when:** the Khronos validator passes; a check reads names, counts and size in metres back
with Blender or an own reader; push.

**Out of scope:** Plug-ins, Datasmith, opening the programs (owner's computer, optional).
