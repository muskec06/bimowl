# Phase 8 / 04b — Shot previews

**Goal:** An agent can check the framing of a shot without a renderer.

**To do**
- `preview --shot street` draws the view of `bimowl_geom::shots::camera` as SVG in perspective:
  clip at the camera, faces turned away by the eye point, order from the depth buffer (minus one
  over depth is linear on the picture), shade from the sun if there is one.
- Site included, as in the GLB. Same tests as the axonometric preview: painted is what is in front.

**Done when:** the shots of the examples draw, their SVG is golden or size-checked; push.

**Out of scope:** Shadows, rendering.
