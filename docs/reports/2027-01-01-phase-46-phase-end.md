# bimowl progress report — 2027-01-01 — phase 46 phase end

## Summary
Phase 46 is done: facades show their boards, stairs have a material that is counted, and a garden has hedges, a fence, beds,
a table under a parasol and loungers by the pool. Two models made such a house from its brief in 32 and 43 calls. The most
important finding: one of them had a wall of masonry over 3.4 m of nothing, and only its own look at an elevation found it.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 46/00 to 03a | HASH172, HASH173, HASH174, HASH175 | see the interim report: studs in sums, joints, stairs, hedges |
| 46/03b | HASH177 | paving is a region, and what stands in the garden stands on it, on every plan and in pictures |
| 46/04 | HASH176 | the runs below |

## The live task `garden-new` (new; 40 calls allowed)
| Model | Calls | Right after | Tokens | Result |
| --- | --- | --- | --- | --- |
| Opus | 43 | 28 | 138,296 | its house is right; 3 calls too many, so it counts as failed |
| Sonnet | 32 | 23 | 106,824 | passes |

One run each: a direction, no statistics. Both used the hedge, the fence with its gate, the stair of wood and the joints at
their first write; what cost calls were topics of `forms` under other names, and the picture from behind the hedge.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 891 passed / clean | 890 | green |
| `garden-new` | 1 of 2 runs | – | both |

## Decisions, risks
- D-340 (paving as a region), D-341 (phase 47)
- A wall on nothing passes every check → first step of phase 47
- Paving is not read back from IFC, so what stands on it then stands on its level

## Next
- Phase 47, a house that holds on a second look. Chosen by the agent; the user may put another first
- Needed from the user: what docs/NEEDED.md lists, above all EN 1995-1-1 and kg of CO2 of materials with their source
