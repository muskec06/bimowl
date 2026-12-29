# bimowl progress report — 2026-12-29 — phase 23 interim 2

## Summary
Rooms under a slope wear their real surfaces, furniture and gutters come back from an IFC of ours, and one word (`boiler`) lays the pipes of all radiators: found, sized, drawn, counted, priced and in the IFC. The most important finding: each comparison found a fault nobody had seen, a lamp hanging in the air in an attic and an upper floor of our villa without a screed for its pipes.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 03 coats under a slope | be421d5 | floors, plaster, paint and ceilings of attics by their true area |
| 04 furniture from an IFC | 9f457c9 | villa with 72 pieces and 3 drains written, read and written again is the same; pieces of others are boxes |
| 05a pipes for heating | f2ef8af | the way from the boiler to each radiator along walls and through doors, `heat --pipes`, sheet of services |
| 05b pipes beyond the plan | HASH235B | the same metres in IFC, takeoff and cost; floors too thin to take them are named |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 592, green | 575 (last interim) | green |
| Agent eval, recorded runs that still pass every check | 66 of 130 on 26 tasks | 66 of 130 | |
| Pipes of the villa, flow and return | 204 m for 14 radiators, 2 walls drilled | – | |
| Laying a building of 100 radiators | 0.1 s | – | |

## New decisions
- D-222: coats under a slope; D-223: what a piece from an IFC is; D-224: pipes of radiators are found, not written

## Risks and open questions
- Sizes of pipes and boilers are first estimates (10 degrees, 0.5 m/s), said so wherever they stand → an engineer sizes the heating
- Sockets, lights and coats are not read back from an IFC → told as W0602
- CI was red for 05a: the AutoLISP check did not know the new dashed layer, and the local list had no villa → 05b mends it, villa is in the local lists of AutoLISP and Revit checks now
- Pipes run only square to the axes and only where rooms are defined → W0589 names radiators without a way

## Next
- 06 phase end: live runs `attic-new` and one other, plan of the next phase
- Needed from the user: nothing for 06; trials in AutoCAD and Revit are still open
