# Phase 8 / 04 — Shots

**Goal:** Cameras and light are part of the model, so a picture can be made again after a change.

**To do**
- `shot street from sw distance 40000 eye 1700 lens 28 sun 06-21 17:00 size 1920x1080`, and
  `shot living in L03/space/flat-1.living look s`: named by side, space or grid reference, not by
  raw coordinates.
- `path tour through shots a, b, c seconds 20` for video.
- Sun position from date, time and location, in our own code, tested against published values.
- `bimowl shots <model>` lists them; `preview --shot street` draws the same view as SVG, so an
  agent can check the framing without a renderer.
- Lint: a camera inside a wall, a view that misses the building.

**Done when:** each example has two shots, their SVG previews are golden or size-checked; push.

**Out of scope:** Rendering.
