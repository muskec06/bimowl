# bimowl progress report — 2026-12-31 — phase 35 phase end

## Summary
Phase 35 is done: one can plan for quiet. Types say the dB of a test, `sound` estimates what is heard from room to room with the ways round and steps from above, `check` names loud beside quiet and rooms over the limit, `rules tr` holds class C of the Turkish regulation, a plan and a table show it.
Two agents made a block of flats quiet. Both reached or nearly reached it, **neither within the 32 calls allowed**; what they met was mended, among it a wrong choice of the room that listens.
Phase 36 (warmth) is planned.

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04 noisy beside quiet | 82d3012 | W0614 from the plan alone |
| 05 rules and a list | 93d47cf | W0615, limits of the regulation as changed in 2018, `draw --sound`, `sound --csv` |
| 06 phase end | fee61b6 | live task `residential-quiet`, `forms sound`, phase 36 |

## The live task
| Run | Result |
| --- | --- |
| claude opus (subagent) | fails: 73 calls, one W0615 left; that one came from our mistake (a small hall listened to a large flat) |
| claude sonnet (subagent) | fails: all right, but only after 33 calls; 39 in all |

A first pair of runs is void and not counted: we started it before the new program was built, so the agents met one that knew no sound. It was thrown away and both were run again with one unchanged program.
Mended: the home listens beside a stair or shop; `check` says where a door leads to a place that is no room; `sound` prints what is asked beside each value; hints for a wall under a crossing beam.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 770 passed | 752 (phase 34) | green |
| `tower-30` and token counts | not measured again; see README | | |

## New decisions
- D-281 to D-285: dB are typed, ways round, `dLw`, what W0614 asks by itself, `rules tr`
- D-286: the home listens

## Risks and open questions
- No measured building was compared; EN ISO 12354 was not read, the method comes from open texts. Ways by light walls are only named.
- Two walls one behind the other count side by side; walls that cross under beams have to be cut by hand.

## Next
- Phase 36: 01 damp in a wall, 02 what a year needs, 03 EnergyPlus, 04 gbXML, 05 what a certificate asks, 06 phase end
- Needed from the user: trials in AutoCAD 2024, Revit and on a phone; IES or LDT files of lamps; answers to docs/RELEASE.md
