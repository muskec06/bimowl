# Phase 10 / 01d — A mixed building as example and eval

**Goal:** The fourth example is no prism, and an agent can design one.

**To do**
- `examples/podium-tower`: two parking levels, a wide podium, a set-back tower with a cut corner,
  smaller columns upwards, at least one transfer beam; brief, cost, plans, section, `test --final`.
- Add it to the scripts that go through the examples (IFC, DXF, GLB, labels, structure).
- An eval task on it with a reference run and one live run per model; limits set before the first.
- List what such buildings still need (rotated grid, inclined columns, sloped slabs, round slabs,
  curved walls) with an estimate each, for the phase 11 plan.

**Done when:** check.sh and CI cover the example; runs are in the README table; push.

**Out of scope:** Free-form geometry (PROJECT.md §8).
