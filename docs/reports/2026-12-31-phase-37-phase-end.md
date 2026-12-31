# bimowl progress report — 2026-12-31 — phase 37 phase end

## Summary
Phase 37 is done: pipes one can run. The program tells what pump, boiler, tank and vessel a heating takes, what each room needs cooled, lays loops of warm floors, and writes water pipes for EPANET.
Two models gave a small office heating and cooling. **Both reached a right model; one within the 25 calls allowed, one not.**
No phase is left in docs/PROJECT.md: the owner chooses the next one (below).

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 06 a file for EPANET | 3efac95 | `heat --epanet`: cold and hot water; friction 1.01 of what EPANET says |
| 05b loops on the plan | 66a8652 | `shape manifold`: loops of 100 m at most, on the plan, in `qto` and the IFC, there and back |
| 07 phase end | 41c9b0e | live task `office-climate`; what it met is mended |

## The live task
| Run | Calls (25 allowed) | Right after |
| --- | --- | --- |
| claude opus (subagent) | 55 | 48 |
| claude sonnet (subagent) | 23 | 17 |

One run each: a sign, no proof. Mended after it or before it, by a trial of our own:
- the boiler of a building without homes was told 0 kW; loops far from their manifold came out at 133 m; tiles over a screed counted as no screed (W0590); a plant room was to be cooled
- `heat --rooms` counted a warm floor by area, 454 m, where 326 m are laid; the prompt did not name the topic `heat`

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 803 passed | 799 | green |

## Decisions, risks
- D-300: EPANET by hand, one file each for cold and hot; D-301: loops by a rule from a manifold
- Supply air is in no boiler's load; coolers have no pipes; EN 1264, 12828 and 12831 were not read.

## Next: the owner chooses phase 38
1. Drawings a permit asks (recommended): area tables and floor-area ratio by the Turkish rules one writes, sections of walls and roofs at 1:20, what else an office hands in
2. Air that is brought in: the unit, heat got back, ducts of supply found as those of extract are, its share of boiler and cooling
3. Fewer calls for a model: what the 190 recorded runs lose calls on, mended one by one
- Needed from the user: that choice, and what docs/NEEDED.md lists
