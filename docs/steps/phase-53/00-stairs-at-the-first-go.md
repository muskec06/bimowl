# Phase 53 / 00 — Stairs at the first go

**Goal:** A stair for any height of a storey, with its guards, is right when it is first written.

**To do**
- `forms stairs` is a topic of its own: a clean model with a well, a flight, its guards and the floor before its first step. What walls are made of stays in `layers`.
- The least region for any height of a storey is said by a rule one can apply, not by a list of heights (4.0 m was guessed, 4280 is right).
- W0572 says which edge lacks a guard by its ends, and its hint is the line to write.
- `beam … to <wall>` ends at a round wall by its name; the clash of a beam with the wall of a round room has that as its hint.

**Done when:** the two models of `shapes-new` of phase 52 can be written without a failed round for a stair or a beam; each has a test.

**Out of scope:** Winders and spiral stairs.
