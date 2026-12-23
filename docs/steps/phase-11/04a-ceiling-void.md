# Phase 11 / 04a — Ceiling void and clear height

**Goal:** `check` says whether the runs fit and how much height is left under them.

**Split:** 04a clash, warnings, clear height, sections. 04b openings where runs pass walls.

**To do**
- `clash` covers runs: against beams, slabs, columns and each other. A run through a wall is no
  clash (its opening is 04b), and through a bearing wall or a beam it is a warning.
- Warnings: a run below the ceiling of its room; clear height under runs or ceiling lower than
  `rule room height min 2500 [for corridor]`.
- `services` lists per storey the lowest clear height and what makes it.
- Sections show it: runs cut and named.

**Done when:** a duct crossing a deep beam, one below its ceiling and one through a core wall each
give exactly one located message; the clean office gives none; push.

**Out of scope:** Automatic rerouting, insulation, hangers.
