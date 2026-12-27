# Phase 20 / 06 — Guards of flights, quick checks

**Goal:** A stair is safe over its whole length, and `check` answers a tall tower as fast as a house of flats.

**To do**
- Flights without a wall beside them get a guard by a word on the stair (`rail left`, `both`), drawn, counted and exported; `check` names an open side (as W0572 does for holes); ramps too.
- `check` of tower-30: 0.58 s for 6,030 elements while flats-40 takes 0.89 s for 20,081; find out why, bring it under 0.3 s.
- Warnings on the page come after about 2 s for flats-40: under 1 s.

**Done when:** examples have their guards or a reason; times by scripts in the repo; outputs of models without the word byte-identical.

**Out of scope:** Threads in the compiler.
