# bimowl progress report — 2027-01-01 — phase 46 interim

## Summary
Four steps of phase 46 are done: walls of studs are whole in every sum, facades show their boards and seams, a stair
can be of a material, and the plot has hedges, fences and beds. The most important finding came from a picture: a path
that reached the street closed every hole of the ground, so the villa's pool was lawn. No test had a path and a pool together.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 46/00 What the runs met | 0037798 | Studs with a material are in quantities, cost, weight and U; `test` names what has no price |
| 46/01 Facades in detail | 7ab18f6 | `joints` of a look on elevations and in `render` |
| 46/02 Stairs one can build | 4768356 | `type stair`: cast, or treads between strings; volume, weight, IFC and back |
| 46/03a Hedges, fences, beds | 667ef71 | Rows of the plot that open where a path goes through; in lists, cost, IFC and pictures |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 890, green | 885 | green |
| Agent eval (recorded runs) | 99 of 217 pass on 44 tasks | 99 of 217 | |

## New decisions
- D-336: a stud layer names what its studs are of. D-337: joints are drawn, not modelled.
- D-338: a stair may name its type; without one nothing changes.
- D-339: hedges, fences and beds are rows of the plot, counted and priced, never elements.

## Risks and open questions
- Pictures find what tests do not → each step of this phase looks at its renders before it lands.
- The prices of `examples/sample.prices` are made up, those of hedges too → a real book is with the user.

## Next
- 46/03b furniture outdoors, 46/04 phase end with a live task for two models.
- Needed from the user: none now; the list in docs/NEEDED.md stands (EPD values, EN 1995-1-1 among it).
