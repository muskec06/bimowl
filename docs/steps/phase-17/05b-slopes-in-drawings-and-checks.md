# Phase 17 / 05b — Ground that falls: drawings and checks

**Goal:** A house on a slope has a cellar that is a storey on one side; sections, elevations and checks must know.

**To do**
- The line of the ground in sections and elevations; the site plan with heights at the edges of the plot.
- Which storey is above ground is decided by the ground at the wall: `ways` (doors to the outside at their height), `plot::built`,
  the plan with the garden, facade under the ground, W0558 and what else reads `site.ground` (`p.earth(q)` instead of its elevation).
- A warning for a door or window that opens into the ground.

**Done when:** tests/fixtures/slope: section and elevation looked at, storeys and ways out as by hand; the examples unchanged; push.

**Out of scope:** Contours, terrain from a survey, earthworks and their cost, pictures (05c).
