# Phase 2 / 01 — Wall joins

**Goal:** Walls meet cleanly at corners and tees, so wall volumes and areas are not counted
twice where they overlap (a prerequisite for honest quantities).

**To do**
- In `bimowl-geom`: find wall ends that meet another wall on the same level (L: two ends at
  one point; T: an end on the other wall's centre line; X: crossing). Rule: the wall that
  continues keeps its full length; the joining wall is trimmed to the other wall's face; at
  an L the first wall in model order runs through, the second is trimmed (deterministic).
- Walls of different heights or levels are not joined. Openings keep their positions.
- Keep the prism-only model: trimming changes the wall rectangle, no boolean solids.
- Tests: house wall net volume drops by exactly the corner overlaps (hand-computed); a T and
  an X case; tower wall count unchanged; IFC golden updated with every difference explained
  in the commit message; ifc-validate volumes still agree.

**Done when:** check is clean (including `ifc: ok`), CI green, push.

**Out of scope:** Mitred corners, layered walls cleaning up by layer, curved walls.
