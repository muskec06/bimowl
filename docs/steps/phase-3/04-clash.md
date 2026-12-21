# Phase 3 / 04 — Clash detection

**Goal:** Find elements that occupy the same space when they should not.

**To do**
- `bimowl clash <model> [--json]`: pairwise prism intersection (2D polygon overlap + z
  overlap) with a grid-bucket index so the tower runs well under 1 s; tolerance 1 mm.
- Expected contacts are not clashes: wall joins (D-027), hosted doors/windows/openings in
  their host, beams framing into columns and walls at their ends, slabs on walls/columns.
- Output: summary by kind pair, then the first N clashes with both element IDs and overlap
  volume; located on the source statements.
- Tests: a model with a beam through a wall and a duplicated column; examples clash-free.

**Done when:** check is clean; examples have zero clashes; tower clash < 1 s release; push.

**Out of scope:** MEP clashes (no MEP yet), soft clearances.
