# Phase 54 / 02 — A core at once

**Goal:** A stair, a lift and a lobby in an empty core are one command.

**To do**
- `bimowl core <model> <region> --persons 8 [--write]`: of the ways to lay stair, lift shaft and lobby out in the walls of a region the best, with doors, holes and guards as lines of the model; says what is missing if it is too small.
- It keeps to the `rule` lines of the model (width of the stair, car, doors).

**Done when:** the core of `core-stair` is clean after one call, and in a narrower and a turned one.

**Out of scope:** Two stairs in one core, pressurised lobbies.
