# bimowl progress report — 2026-12-23 — phase 11 phase end

## Summary
Phase 11 is done: shafts, what rooms need from them, main ducts, pipes and trays by the rooms they pass,
clear heights, holes, IFC, prices and a sheet of their own. Agents can plan with it: 3 of 4 live runs
passed. The most important finding: the runs that cross cost agents the most calls, not the language.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 11/05b services drawings | b2d2b1b | Ducts, pipes and trays over a grey plan; colours by medium in pictures |
| 11/06 services eval | 9d56af4 | Eval task office-services, `bimowl forms`, branches beside columns |
| 11/07 phase 12 plan | fe6af2d | Twelve steps of phase 12, this report |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 261 passed, all script checks ok | 257 | green |
| 19,866 elements: to IFC / full `check` | 0.7–0.8 / 2.6–2.8 s | 0.8 / 3.4 s (phase 10) | <2 s / – |
| tower-30, office through IFC and back | within 0.5 % | the same | <0.5 % |
| office-services, live (25 calls allowed) | Haiku 2/2, Sonnet 1/2; 15 to 28 calls | – | pass |
| Agent evals (replayed) | 38 of 48 runs on 12 tasks | 34 of 43 on 11 | – |
| Language card | ~2,395 tokens | ~2,487 | <2,500 |

## Phase 11 against PROJECT.md §5 and §7
- §5 is met: shafts, plant rooms, ceiling void, main runs, clash, clear height, takeoff. Nothing is sized (D-094).
- §7 holds for speed, source length and round trip; "opens in Revit" is still not tried.

## New decisions
- D-108 services on their own sheet; D-109 topics outside the language card; D-110 branches stand beside columns.
- D-111 phase 12 begins with a check and pictures, publishing comes last and only on the owner's word.

## Risks and open questions
- A room without a door is not reported; one passing eval run shut its plant room → 12/01.
- The hint that names the `gap` came after the live runs: its effect is not measured.
- Two runs per model show a direction, not a rate.

## Next
- 12/01 rooms with doors, 12/02a–c staged pictures, 12/03a–c bimowl in the browser.
- Needed from the user: trials in AutoCAD and Revit; which odd shapes come before publishing.
