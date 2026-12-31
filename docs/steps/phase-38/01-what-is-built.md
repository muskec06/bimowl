# Phase 38 / 01 — What is built

**Goal:** One command tells how much is built, level by level and by use, so that the parts add up to the whole.

**To do**
- `bimowl areas <model> [--json] [--csv f]`: each level with cellars, balconies and terraces, less courts and light wells; homes, other rooms by use, stairs, shafts, and what no room names.
- Walls are shared out as for homes: half to each side, all of an outer wall. New crate `bimowl-areas` over `bimowl_homes::measure` and `bimowl_geom::plot`.
- The definition comes from PAİY 4 (yapı inşaat alanı, brüt alan).

**Done when:** the parts of every example add up to its levels; a small building is met by hand in a test.

**Out of scope:** What counts for the floor ratio (02); sheets (04).
