# Phase 8 / 03a — Looks

**Goal:** Every surface has a named look.

**To do**
- `look brick-red colour "9a4b3c" rough 0.9 [metal 0] [opacity 1]`, given to a type (`look`) or to
  one side of a wall type (`outside`, `inside`); built-in looks per material word.
- GLB writes them as PBR materials (colours in linear light), the preview uses the colour.
- Warning: a look no type uses. GLB through the glTF validator in CI.

**Done when:** the three examples have looks; the GLB passes the validator in CI; push.

**Out of scope:** Textures (step 06), looks in IFC.
