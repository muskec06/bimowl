# bimowl progress report — 2027-01-02 — phase 49 interim

## Summary
Four steps of phase 49 are done. Furniture now goes where it suits and keeps the ways free, pictures from indoors show the
garden through the glass, and facades can be drawn with the garden they stand in. The most important finding: a picture
hung `over sofa` hung over the middle of the sofa, in the air, and nobody had told; now it hangs on the wall and W0642
tells what hangs on none.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 49/00 What the runs met again | b6b7962 | `furnish` gives each room the uses that suit it; `--anew --write` in place of what stands there |
| 49/01 Backs against walls | 6aa852c | W0642 for what hangs on no wall, the way through a hall stays free, curtains drawn aside at doors |
| 49/02 Windows one sees through | e16e63d | Glass is clear from indoors, boards show their joints, W0635 for doors and terraces |
| 49/03 Elevations with a garden | 94aca4a | `--garden`: trees, hedges and somebody for the scale; a single tree by a corner |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 918, green | 911 | green |
| Agent eval (recorded runs) | see the README | | |

## New decisions
- D-352: the garden stands beside and behind an elevation, never before it; drawings for a permit stay without.

## Risks and open questions
- New checks make old runs fail (two of Sonnet since phase 48) → recorded with their reason, not hidden.
- Glass seen from outside stays flat in `shots` → renders show it as it is.

## Next
- 49/04: live runs of a garden and of rooms by two models, phase report, the next phase.
- Needed from the user: none now; the list in docs/NEEDED.md stands (EPD values, EN 1995-1-1 among it).
