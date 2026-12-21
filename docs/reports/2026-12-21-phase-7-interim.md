# bimowl progress report — 2026-12-21 — phase 7 interim

## Summary
Phase 7 has 4 of 6 steps done. A model can now state relations instead of offsets: parameters,
named regions, rooms by width, and a massing that is judged before there are walls. tower-30
lost all 26 offset lines with a byte-identical IFC. In a new eval two models design an office
from an empty folder; both pass, but only one of them used the massing stage.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-7/01-parameters | 3316cf4 | `let`, expressions, and `--set` for one run. |
| phase-7/02-regions | 79ab695 | Named rectangles cut from each other; no offsets in tower-30. |
| phase-7/03-rooms-by-relation | 9763233 | `rooms in flat: …` places partitions, doors and spaces. |
| phase-7/04-progressive-design | 48edbca | Massing, stages, and brief lines that are answered later. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 110 passed + ifc, foreign, xlsx, ids, dxf, roundtrip | – | green |
| tower-30: source lines / elements / resolve time | 127 / 7,760 / 22 ms | – | <150 / ~20,000 / <2 s |
| Agent eval: recorded runs passing | 18/18 on 6 tasks | 15/15 on 5 | – |
| office-new (new task), Sonnet: calls / errors / tokens | 5 / 0 / 67,869 | – | ≤ 30 calls |
| office-new (new task), Haiku: calls / errors / tokens | 22 / 4 / 90,113 | – | ≤ 30 calls |

## New decisions
- D-052 parameters, D-053 regions, D-054 rooms by relation, D-055 massing and stages.

## Risks and open questions
- One run per model on office-new, so the call counts are examples, not averages.
  → More runs when the API may be used (owner's decision).
- Sonnet wrote the whole building at once and skipped the massing. Staging is offered, not forced.
- The CI eval failed for two commits (README table out of date) → `check.sh` now checks it.
- DXF files have not been opened in a real CAD program, nor a Revit or Archicad IFC read.

## Next
- phase-7/05-options (variants and `bimowl compare`), phase-7/06-phase-8-plan (phase-end report)
- Needed from the user: none
