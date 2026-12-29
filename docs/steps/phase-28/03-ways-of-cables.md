# Phase 28 / 03 — Ways of cables

**Goal:** Metres of cable per circuit, along ways an electrician would take.

**To do**
- From the board up to the ceiling, along walls through doors' lintels to each point, down the wall square to it; the lattice of `bimowl-pipes/src/way.rs` with heights of its own, not a second one.
- `circuits` says metres per circuit and the farthest point; `qto` and `cost` count cable by circuit kind.

**Done when:** lengths of one circuit of the villa agree with those measured by hand on the plan within 5 %.

**Out of scope:** Voltage drop, conduit sizes, trays (they are `tray` runs already).
