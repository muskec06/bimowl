# bimowl progress report — 2026-12-21 — phase 3 interim

At most 40 lines. Raw data: `python3 scripts/progress.py`.

## Summary
Four of six phase-3 steps are done: a building can now be tested against its client brief
(`bimowl test`), linted for geometric mistakes inside `bimowl check`, and searched for clashes
(`bimowl clash`). Lint and clash both found real mistakes in our own examples (stairs into
walls, beams through cores and partitions), which were fixed in the models.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-3/01-brief-format | de73820 | Brief file format and parser (`require <subject> <op> <value>`). |
| phase-3/02-brief-checks | 694a1d9 | `bimowl test` evaluates the brief; failures located on the brief. |
| phase-3/03-geometric-lint | c7f38fa | W0501–W0507 lint inside `check`, located via source origins. |
| phase-3/04-clash | (this push) | `bimowl clash`: prism overlaps beyond expected contacts, tower in ~0.5 s. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 67 passed + ifc + xlsx oracles | 59 passed | green |
| tower-30: source lines / elements / compile time (from phase 0/04) | 113 / 7,760 / 21 ms resolve | 105 / 7,617 | <150 / ~20,000 / <2 s |
| tower-30 clash run (release, incl. load) | ~0.5 s, 0 clashes | – | <1 s |
| Agent eval: tokens per task / success rate (from phase 6) | – | – | |

## New decisions
- D-031: brief format (`brief.req`, subjects, units, codes E0301–E0309).
- D-032: lint runs inside `check`; resolver keeps element origins.
- D-033: clash rules are built-in expected contacts; walls are not trimmed under beams.

## Risks and open questions
- Expected-contact rules are heuristics; a real clash between e.g. a column and a wall end
  is hidden → widen tests as agents produce models (phase 4 evals).
- Non-convex against non-convex outlines (slab vs slab) are not measured → only slabs are
  non-convex today; revisit if outlines gain other kinds.

## Next
- phase-3/05-ids: IDS checks with IfcTester as an out-of-process oracle (licence check first).
- phase-3/06-phase-4-plan: phase-end report and agent-tooling step files.
- Needed from the user: none.
