# Phase 9 / 02 — Tributary areas and load take-down

**Goal:** Every column knows the floor area it carries and a rough load at its foot.

**To do**
- Tributary area per column and level from the load path (nearest support inside the slab, voids
  cut out); the sum must equal the slab area.
- `type … density` for materials with documented defaults; loads per usage in the model:
  `load office live 3.0 dead 1.5` (kN/m2). No built-in national code values: the user gives them.
- Take-down from the roof to the lowest level: self weight, dead and live, unfactored, listed
  apart. `bimowl structure --loads` prints the largest per column stack.

**Done when:** the areas add up to the slab areas within 0.1 % on all examples; a hand-worked
column of residential-6 is in the test with its arithmetic; push.

**Out of scope:** Wind, earthquake, load factors, reduction of live load.
