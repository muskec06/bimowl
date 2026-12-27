# Phase 19 / 01 — A way to every door, no hole without a guard

**Goal:** A passing check means one gets from the street into the house and falls into no hole. The live runs of phase 18 pass and show what no check says:
- `slope-new/sonnet-1`: the path to the entrance is level and dug into the slope; it ends at the wall that holds the earth on the street side, 1.8 m under the street. The hole of the stair in the hall has no guard.
- Our own reference of `slope-new`, before it was mended: the entrance opened over the hole of the stair.

**To do**
- Warn of a door or opening that leads over a hole in the floor (not where a stair arrives, not a lift or a shaft).
- Warn of an edge of a hole in a room where one can fall more than 600 mm, with no wall, railing or arriving flight there.
- On a plot with a street: warn if no way leads from it to an entrance; steps of more than 200 mm between ground, paving and floor stop it, walls and guards of terraces too.
- Run over all examples, fixtures and recorded eval runs: a run that now fails keeps its place, marked as such.

**Done when:** the findings above are named by the check, examples are clean, a test by hand for each warning.

**Out of scope:** Ways for wheelchairs (`rules` packs).
