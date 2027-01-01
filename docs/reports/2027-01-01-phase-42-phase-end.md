# bimowl progress report — 2027-01-01 — phase 42 phase end

## Summary
Phase 42 is done: bimowl says which rooms one reaches from the street on wheels and, where one does not, what ends the way:
a step, a narrow door, a slope, a place without room to turn, a lift too small. Ramps for people with their landings are a word
each, and a sheet draws the ways. The most important finding: a rule that meets nothing is silent. Opus wrote
`rule ramp slope max 6` without `for people`, `check` was content, and the ramp stayed at 8 % until `access` was read.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 00 to 02b | d6a64e3, 8d7d767, 7ad26b8, 7a992e9 | the way, room to turn, room beside the handle (W0628 to W0630) |
| 03a, 03b | HASH147, HASH148 | ramps for people at the door and between floors, landings by themselves |
| 04 | HASH149 | bays with room for a chair and metres to a lift that takes it (W0631) |
| 05 | HASH150 | `draw --level L00 --access`, in `--all`, in en, tr and de |
| 06 phase end | HASH151 | the runs below |

## The live task `access-new` (35 calls allowed)
| Model | Calls | Right after | Result |
| --- | --- | --- | --- |
| Opus | 30 | 28 | passed, 18 of 18 rooms from the street |
| Sonnet | 14 | 14 | passed, 14 of 14 rooms |

One run each: a direction, no statistics. About five rounds of Opus went on the rule above. Both guessed the words of `rule door beside`; no topic has them.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 857 passed / clean | 842 | green |
| podium-tower, residential-6: rooms and homes reached on wheels | 76 of 76, 43 of 43 | not told | all |

## Decisions, risks
- D-320 to D-324. All numbers (chair 700 x 1200 mm, doors 800 clear, 8 %) are bimowl's own, no standard's
- Not looked at: shut doors, holes in floors, room under a basin, doors of two leaves

## Next
- Phase 43, daylight one can measure: the sky through a window, hours of sun, a sheet. Chosen by the agent (D-324); step 00 first mends what the runs met
- Needed from the user: what docs/NEEDED.md lists, above all TS 9111
