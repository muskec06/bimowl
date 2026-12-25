# bimowl progress report — 2026-12-25 — phase 15 interim

## Summary
Four of ten steps to show and to sell are done: homes with their areas, furniture and floors drawn as what they are, the sales
plan of one home, and every sheet as PDF. The most important finding: the PDF engine of Chrome has no ğ, ş or İ in the standard
fonts, so a Turkish brochure would have had holes; bimowl puts these letters together itself.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 15/01 | d633d27 | `bimowl homes`: which rooms are one home, net and gross area, sides, mix, equal types that differ |
| 15/02 | 1e44c28 | Coloured plans with drawn furniture, planks, tiles and stone; seven new shapes |
| 15/03 | 1c414a7 | `draw --home`: one home cut out of its floor, rooms numbered from the entrance; `office` with its mark |
| 15/04 | 783b0d7 | `draw … -o x.pdf`: any drawing at true scale, several sheets in one file, read back by pdfium |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 365 passed, all script checks ok | 344 | green |
| tower-30: source lines | 149 | 149 | <150 |
| PDF of 30 coloured floors | 0.7 MB, 32 pages | — | — |

## New decisions
- D-155 to D-157: plan of the phase, how areas are measured, how furniture is drawn
- D-158: what is black and grey on a sales plan is a drawing convention, no statement about structure
- D-159: own PDF writer that reads our own SVG; no font embedded

## Risks and open questions
- The CI job `web` failed on main from 854a8df on, so the site was not published → cause fixed in a6d3a44, result still queued
- Areas follow our own written rules, not a named standard or regulation → the office decides which one its brochure must follow

## Next
- 05 a catalogue in one command, 06 boards, 07 a villa, 08 prices and sun
- Needed from the user: none
