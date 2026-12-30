# bimowl progress report — 2026-12-30 — phase 33 interim

Raw data: `python3 scripts/progress.py`.

## Summary
Lamps can now come with the file of their maker, and light is told from place to place, no longer only on the
mean: as numbers, as a rule and as curves on a plan. What it says agrees with formulas by hand; it has not yet
been held against another program for light.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 33/01 | 5caf65e | what the runs of phase 32 met: lines of ceilings to copy, shafts that leave furniture alone |
| 33/02 | 47ea433 | `type lamp SPOT file "…"` reads IES LM-63 and EULUMDAT |
| 33/03 | dac5c16 | `light --points`, `rule room light even` |
| 33/04a | b1d1f9a | `draw --level L00 --lux`: curves of equal lux |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 719 passed | 705 | green |
| Lux under one lamp against the formula | equal to 1e-9 | none | 0.1 % |
| Mean in a closed box with even walls against the closed form | within 2 % | none | 2 % |
| `light --points` of the villa, 15 rooms, debug build | 0.3 s | none | < 5 s |

## New decisions
- D-266: files of lamps are read by our own crate; the line wins over the file
- D-267: a room is a closed box in patches that loses no light; the mean method stays for W0604

## Risks and open questions
- Readers were tried on files made from formulas only → files of makers from the owner, or 33/06
- `light` and W0604 count lamps with a file by their lumens alone, so a room of narrow spots is told darker than it is under them → decide in 33/06 which of both counts

## Next
- 33/04b colours in 3D, 33/05 a lamp from a folder, 33/06 tried against others
- Needed from the user: 3 to 5 IES or LDT files of lamps (they stay out of the repository)
