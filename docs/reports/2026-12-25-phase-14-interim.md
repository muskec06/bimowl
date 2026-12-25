# bimowl progress report — 2026-12-25 — phase 14 interim

## Summary
Four of seven steps are done: agents need fewer round trips, every example stands on foundations, services are sized by what
the rooms take, and a price book gives weeks as well as money. The most important finding: checks written for our own
models also ran on imported IFC and warned there without reason (soil pressure); they now look at the geometry.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01-fewer-round-trips | c529cc8 | `edit` takes several places, finds moved lines and ends with the final test |
| 02-foundations-in-the-examples | d8d0968 | rafts, pads and strips in every example, pressed within the rule of each |
| 03-loads-of-services | e3e3dbb | `demand` lines, loads by shaft and run, speed in ducts and pipes (W0552) |
| 04-schedule | with this report | `bimowl schedule`: line of balance from quantities, money by month, the site at a week |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 340 passed, all script checks ok | 332 | green |
| tower-30: weeks of 6 days / sum | 85 / 313,316,205.80, equal to `cost` | none | sums agree |
| office: air / speed in the main duct | 1,236 m3/h / 2.4 m/s (hand calculation agrees) | none | — |
| Agent eval: recorded runs passed | 51 of 74 | 47 of 68 | — |

## New decisions
- D-148: loop of an agent around `edit`; D-149: what stands on a raft gets no footing of its own
- D-150: loads add up by the room a run serves, no default values; D-151: the order of works is in the price book

## Risks and open questions
- Output of crews and prices of the examples are made up: a schedule is as good as the book of the user
- Loads are sums: no simultaneity, pressure loss or circuits; an engineer sizes the services
- CI has a queue at the moment; each push is checked in full before it leaves the session

## Next
- 05 facades in front of floors, round roofs; 06 loose ends of phase 13; 07 phase end
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024 and Revit trials
