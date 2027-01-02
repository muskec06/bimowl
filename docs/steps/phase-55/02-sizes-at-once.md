# Phase 55 / 02 — Sizes at once

**Goal:** Slabs, beams and columns that are slim get their sizes together.

**To do**
- `bimowl structure <model> --mend [--write]`: types take the size their worst member asks, in steps of 10 or 50 mm, until no pre-sizing warning is left; columns keep the side that faces a parking bay.
- A type used by walls and columns on few levels only is split when that saves much, and this is said.

**Done when:** a start model with slim members is clean after one call, and its cost before and after is told.

**Out of scope:** Design to a code, reinforcement (D-009).
