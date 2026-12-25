# bimowl progress report — 2026-12-25 — phase 15 interim 2

## Summary
Eight of ten steps to show and to sell are done. Since the last report: a catalogue, boards, a villa with its garden, hours of
sun and a price list. The most important finding: 1.2 m up at the inner face of a wall 400 mm thick, a south window has nine hours
of sun in December and none in June, because the lintel stops the high sun. The output says where it measures, so that nobody
reads the zero as a dark room.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 15/05 | 66d893b | `bimowl catalogue`: cover, a page for each type of home, a table of all homes, one PDF |
| 15/06 | 2787b87 | `board` and `bimowl board`: one sheet with pictures, plans, views and figures, placed by the program |
| 15/07 | 574894a | A furnished villa from a brief, with pool, paving and garden, in the gallery |
| 15/08 | 22f6904 | `homes --sun` and `price home`: hours of sun, a price for each home, the sum beside cost, schedule and variants |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 375 passed, all script checks ok | 365 | green |
| tower-30: source lines | 149 | 149 | <150 |
| Hours of sun against a hand calculation | within 0.17 h on 3 dates, 3 cases | — | — |

## New decisions
- D-160: a catalogue page for each type, not for each home
- D-161: a board says what stands on it, never where
- D-162: sun by geometry at a point for each metre of glass; prices only from the owner's book, per cents add up

## Risks and open questions
- CI waits long for a runner, so the site may lag behind main → looked at with every step
- Hours of sun are no proof for an authority, and a price is no valuation → said in the output and the docs
- Sun leaves out trees and rising ground → later, if somebody needs it

## Next
- 09 a page to choose a home on, 10 phase end with the plan of phase 16
- Needed from the user: none
