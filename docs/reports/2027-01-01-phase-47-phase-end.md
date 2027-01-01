# bimowl progress report — 2027-01-01 — phase 47 phase end

## Summary
Phase 47 is done: a wall on nothing is told, wide glass slides, gates have leaves, and a garden has lamps and a planting plan.
Two models wrote the house with a garden again and used all of it at their first write. The most important finding: both
passed every check with a way in that does not work, a path to a blank wall and a gate beside the path.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 47/00 to 03 | 6ec898a, ef9dfb5, 8018e23, c43b59b | see the interim report: walls on nothing, sliding doors, lamps, planting plan |
| 47/04 | 011ba65 | the runs below |

## The live task `garden-new` (40 calls allowed)
| Model | Calls | Phase 46 | Tokens | Result |
| --- | --- | --- | --- | --- |
| Opus | 54 | 43 | 153,288 | fails: calls; the gate stands on the lawn, the path goes through a hole in the fence |
| Sonnet | 51 | 32 | 118,019 | fails: calls; the path ends at a wall 3.2 m beside the door |

One run each: a direction, no statistics. More words did not save calls: 20 and 14 of them were drawings and pictures, as
there is more to look at, and the placing of things outside by numbers is what went wrong.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 899 passed / clean | 891 | green |
| `garden-new` | 0 of 2 runs | 1 of 2 | both |

## Decisions, risks
- D-342 to D-346 (limits of a wall on nothing, sliding glass, lamps, plants, phase 48)
- The task got harder to pass as models draw more; the limit of 40 calls stays, so that runs can be compared

## Next
- Phase 48, from the street to the door. Chosen by the agent; the user may put another first
- Needed from the user: what docs/NEEDED.md lists, above all EN 1995-1-1 and kg of CO2 of materials with their source
