# bimowl progress report — 2026-12-31 — phase 38 phase end

## Summary
Phase 38 is done: drawings a permit asks. A model tells what is built and what counts for the floor ratio, who owns what, earth, cars and trees, and draws the sheet of areas and its walls, roofs and windows at 1:20 and 1:10.
Two models designed six flats within a ratio. **Both reached a right model; one within the 30 calls allowed, one not.**
**No office has yet held a real permit next to it**, and no phase is left in docs/PROJECT.md: the owner chooses the next one (below).

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 05 walls and roofs at 1:20 | 7f9caf2 | `draw --detail <type>`: an outer wall from footing to roof with the layers of all it cuts |
| 06 where parts meet | d9ba599 | sill, head and jamb of a window type at 1:10 |
| 07 earth, cars and trees | bbb5cd9 | `site pit`, `rule cars`, `rule trees`; bays of cars on the plot beside a building |
| 08 phase end | 50b3801 | live task `ratio-new`; what it met is mended |

## The live task
| Run | Calls (30 allowed) | Right after |
| --- | --- | --- |
| claude opus (subagent) | 27 | 21 |
| claude sonnet (subagent) | 50 | 45 |

One run each: a sign, no proof. Mended after it:
- `forms areas` (also `ratio`, `parking`) has the lines both looked for in vain; `%` is told as `percent`
- a wall that crosses under a beam is no clash any more (D-307): both had taken the beams away to be rid of it
- `draw --site --tell` counts the bays on the plot; a balcony that runs into a floor with `margin` gets a hint; a side of the plot may have several rows of trees

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 820 passed | 810 | green |

## Decisions, risks
- D-305: a wall at 1:20 is a cut of the section; D-306: sums of lines the model says; D-307 above
- A landing called `stairs` leaves the ratio unnoticed; nobody looks whether a car gets from the street to its bay on the plot

## Next: the owner chooses phase 39
1. Fewer calls for a model (recommended): what the recorded runs lose calls on, mended one by one; in the last two phases one of two runs went over the limit
2. Air that is brought in: the unit, heat got back, ducts of supply, its share of boiler and cooling
3. The plot one can drive on: ways of cars and fire engines, gates, walls of the plot, its water
- Needed from the user: that choice, and what docs/NEEDED.md lists
