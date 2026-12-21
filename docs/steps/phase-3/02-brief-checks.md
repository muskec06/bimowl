# Phase 3 / 02 — `bimowl test`: brief as tests

**Goal:** Evaluate a brief against the model and report like a test runner, short enough
for an agent.

**To do**
- Evaluator over project, qto takeoff and (when asked) cost: each requirement gives pass or
  fail with the measured value; per-level requirements report the failing levels (merged
  `L03..L07`).
- `bimowl test <model> [--brief <file>]` (default `<dir>/brief.req`): failures as
  diagnostics located on the brief line (`brief.req:7:1 error T0001 space office area is
  41,230 m2, required >= 45,000 m2`) plus one summary line `12 passed, 1 failed`; exit 1
  on any failure; `--json`.
- Example briefs pass; a golden with a deliberately failing brief.
- CI runs `bimowl test` on every example.

**Done when:** check is clean; CI green with the new step; push.

**Out of scope:** Code-compliance rule packs (regional, phase 11), egress analysis.
