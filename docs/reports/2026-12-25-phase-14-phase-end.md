# bimowl progress report — 2026-12-25 — phase 14 phase end

## Summary
Phase 14 is done: a model now has foundations, loads of its services, an order of building, round roofs and a facade in front of
its floors. Both models met the new task (a market hall under a vault, offices behind a glass skin) at the first run: Haiku in
7 calls, Sonnet in 19. The most important finding is a miss: Haiku drew 936 m2 where the brief of the health centre asks for about
300 m2 of rooms, and learned it only from the cost. The next phase makes the size visible before the shape.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 05-cladding-and-domes | fd93fc5 | vaults, domes, a skin past the slab edges, fins and louvres |
| 06-loose-ends | 70649b7 | headroom over stairs, corridors behind rooms, persons a metre of stair; every open line of phase 13 answered |
| 07-phase-end | with this report | a new agent task, four live runs, the plan of phase 15 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase |
| source under 150 lines, typical floor in one edit | holds: tower-30 has 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI; faces of round roofs and covers of screens do not come back |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 55/79 runs pass on 17 tasks |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 344 passed, all script checks ok | 340 | green |
| Live runs, hall-new; wing-new again | Haiku 1/1, 0/1; Sonnet 1/1, 1/1 | —; 0/1, 1/1 | — |

## New decisions
- D-152: round roofs are flat faces, a screen is its blades; D-153: headroom checked at 2000 mm without a rule; D-154: order of phase 15

## Risks and open questions
- The new W0554 found steps under a floor in our own reference model of podium-new (corrected); the agents' runs had none
- One or two runs for each task and model show what happens, not how often; how thick a shell must be is for an engineer

## Next
- phase 15: 01 PDF, 02 presentation boards, 03 a villa, 04 footings at two depths and punching, 05 size before shape
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024 and Revit trials; other order of phase 15 if wanted
