# bimowl progress report — 2027-01-01 — phase 43 interim 1

## Summary
Every room now tells its daylight and its hours of sun, and a rule can ask for both. The most important finding: in four rooms
held against Radiance the mean daylight lies within 2 % where a window looks into the open, 5 % with a house before it and 10 %
under a deep roof, without a weather file and without rays by chance.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 43/00 | 5f3c329 | A rule that meets no ramp is told (W0005), a topic `access`, hints the two models had missed |
| 43/01 | 545d5ae | `light --day`: percent of the light outside by room, new crate `bimowl-day`, `scripts/day-check.py` |
| 43/02 | 863a6ca | Light thrown back; `rule room daylight min`, W0632 says how many m2 of glass are missing |
| 43/03 | 67ed090 | `light --sun`: hours of rooms, paving and pools; `rule room sun min … on 03-21`, W0633 names what is in the way |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 865 passed / clean | 858 | green |
| Mean daylight against Radiance, four rooms | 1, 2, 5 and 10 % apart | – | told |
| podium-tower `light --day`, release build | about 5 s | – | seconds |
| Agent eval: success rate | no new runs | 94 of 209 | – |

## New decisions
- D-325, D-326: daylight through each window by geometry, light thrown back by the box of `bimowl-lux`; no limit of our own
- D-327: one way to look at the sun for rooms and garden; 21 March without a word

## Risks and open questions
- podium-tower had lost a bay its brief asks for, and the IFC check stopped at the new ramps: both were found by the check before
  main and mended (5dff4da); the daily tests do not run briefs → they stay in `scripts/check.sh`
- Under a deep roof daylight is 10 % too bright; houses around count alike, whatever their colour

## Next
- 43/04 the sheet of daylight, 43/05 what it saves of the lamps, 43/06 a live task and the end of the phase
- Needed from the user: nothing new; docs/NEEDED.md when it suits
