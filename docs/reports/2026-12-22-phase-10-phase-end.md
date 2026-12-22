# bimowl progress report — 2026-12-22 — phase 10 phase end
## Summary
Phase 10 is done: one verdict for agents, export to renderers, DWG, AutoLISP and rules for Revit.
Most of its 24 steps went to buildings that are no prisms and to what walls, floors and facades are
made of. The bridges are tested by our own checks, not yet in the programs they lead to.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-10/05db-finishes-in-the-model | f654fef | Layers and ceilings are drawn, exported and checked. |
| phase-10/05ea-panels | d6cbd19 | Glass and panels in a row, `bimowl facade`. |
| phase-10/05eb-ribbon-windows | 02aa5e1 | Ribbon windows round corners; partial basement, ground by plan. |
| phase-10/06-phase-11-plan | PENDING1006 | New eval task, phase 11 in seven steps, this report. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 237 passed + the script checks | 225 passed | green |
| tower-30: source lines / elements | 149 / 5,016 | 149 / 5,016 | <150 / – |
| 19,866 elements to IFC / full `check` | 0.8 / 3.4 s | – / 2.6 s | <2 s / – |
| facade-new, live | Sonnet 12 calls, 73,714 tokens; Haiku 7, 87,459; both pass | – | 30 calls |
| Agent eval: recorded runs passing | 34/43 on 11 tasks | 31/40 on 10 | – |

## Phase 10 against PROJECT.md §5 and §7
- Renderer export, DWG by converter and AutoLISP exist; the Revit bridge is a recipe and rules (D-093).
- §7 holds for speed, source length and round trip; "opens in Revit" is still not tried.

## New decisions
- D-097: a ceiling is a body in its room. D-098: panels are a row. D-099: ribbon windows get a type per width.

## Risks and open questions
- `check` on the large tower is slower than in 05b (3.4 s against 2.6 s): cause not looked at → 11/01.
- The check of facade-new was widened after the first run: it knew `board`, not `gypsum`. Limits stayed.
- The language card is at 2,449 of 2,500 tokens → phase-11/06 says what leaves it.

## Next
- phase-11/01-shafts, 02-wet-rooms-and-plant, 03-main-runs.
- Needed from the user: DWG and AutoLISP opened in AutoCAD 2024, tower-30.ifc linked in Revit; and which
  shapes come before publishing: rotated grid (3 sessions), split levels (2), leaning walls, radius per
  level, walls and railings along ramps, domes (not estimated). None is needed for ordinary housing.
