# Phase 8 / 03 — Looks and site

**Goal:** Every surface has a named look, and the building stands on a site.

**To do**
- `look brick-red colour 9a4b3c rough 0.9 [texture <asset name>]`, given to a type
  (`type wall W25 … look brick-red`) or to one side of it (`outside`, `inside`).
- Built-in looks per material word as today's colours; GLB writes them as PBR materials.
- `site` block: ground outline, streets, neighbours as plain masses, north angle and location
  (latitude, longitude) for the sun. IFC gets the location and true north.
- Lint: a look no type uses, a site smaller than the building.

**Done when:** the three examples have a site and looks; the GLB passes the validator in CI; push.

**Out of scope:** Textures themselves (step 06), terrain that is not flat.
