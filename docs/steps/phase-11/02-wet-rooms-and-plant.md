# Phase 11 / 02 — Wet rooms and plant rooms

**Goal:** The plan is judged for services before a pipe is drawn.

**To do**
- `needs wc, bath, kitchen water, drain` (a use needs media). `check` then warns, once per cause:
  - a room whose nearest shaft with that medium is farther than `rule room shaft max 6000` (no
    limit without the rule: the number is the project's, not ours);
  - a wet room that lies over a room of the uses named in `rule wet over not bedroom, living`.
- `bimowl services <model> [--json]` and the same MCP tool: per medium the shafts, the rooms on each
  with distance, rooms that reach none, wet rooms that do not lie over each other.
- Plant rooms are spaces of a use (`plant`); the brief can ask for them and for a share:
  `require space type plant area >= 2 % of gross`.

**Done when:** residential-6 is judged and its findings are repaired or explained in the example;
hand-computed distances in the tests; push.

**Out of scope:** Default limits or shares: a number needs a source from the owner (D-094).
