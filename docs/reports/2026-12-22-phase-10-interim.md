# bimowl progress report — 2026-12-22 — phase 10 interim

## Summary
A real AutoCAD opened our plans for the first time, after a crash that our own checks had missed;
their labels no longer collide. Agents end their work with one call. The owner asked about buildings
that are no plain prisms: a trial podium and tower worked, except for transfer beams, now added.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-10/00-autocad-opens-dxf | a6d756c | Plot styles, classes and ASCII text; the check reads the raw file. |
| phase-10/00b-plan-labels | f734250 | Every text takes the place where it covers least; a test counts collisions. |
| phase-10/01-one-verdict | e1158fb | `test --final` is check, brief and clash in one call. |
| phase-10/01b-transfer-beams | PENDING101B | Columns and walls on beams: load path, take-down, bending rule, clash. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 179 passed + the script checks | 167 passed | green |
| Text collisions, all plans of three examples | 0 | not measured | 0 |
| office-frame, live runs within 15 calls | 3 of 6 (last two: 12 and 9 calls) | 1 of 4 | – |
| Agent eval: recorded runs passing | 25/28 on 8 tasks | 23/26 on 8 | – |
| Agent prompt | ~2,018 tokens (estimated) | ~2,018 | 2,500 |

## New decisions
- D-077, D-078: what a DXF must hold for AutoCAD; label places by cost.
- D-079: one verdict, warnings named but not failing. D-080: transfer beams.

## Risks and open questions
- All three examples are upright prisms, so mixed buildings were not tested → steps 01c and 01d.
- Not possible yet: ramps, parking bays, rotated or radial grids, inclined columns, sloped or round
  slabs, curved walls → 01c does the first two, 01d estimates the rest for phase 11.
- AutoCAD opened one file (residential-6 L01); the new labels were not looked at there yet.
- One live run per model shows a direction, not a rate.

## Next
- phase-10/01c-parking, 01d-podium-example, then 02-renderer-export.
- Needed from the user: none.
