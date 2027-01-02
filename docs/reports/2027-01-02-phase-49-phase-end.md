# bimowl progress report — 2027-01-02 — phase 49 phase end

## Summary
Phase 49 is done: furniture stands where it suits, what hangs has a wall behind it, one sees the garden through the glass,
and elevations show the garden they stand in. Four live runs, two models, two tasks: all four designs meet their brief; two
count as failed for too many calls. The most important finding: both models looked for the boards of a facade on the
elevation at 1:100 and found none, as the sheet left them out. One spent a dozen calls on it. Mended.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 49/00 to 03 | HASH188, HASH189, HASH190, HASH191 | see the interim report |
| 49/04 | HASH192 | the runs below; boards at 1:100; a door is told to swing into the room before it is told to move |

## The live tasks
| Task (calls allowed) | Model | Calls | Right after | Tokens | Result |
| --- | --- | --- | --- | --- | --- |
| `garden-new` (40) | Opus | 51 | 29 | 151,326 | fails: calls |
| `garden-new` (40) | Sonnet | 26 | 26 | 95,189 | passes |
| `flat-interior` (25) | Opus | 26 | 16 | 87,891 | fails: one call, one warning left |
| `flat-interior` (25) | Sonnet | 12 | 11 | 81,168 | passes |

One run each: a direction, no statistics. Both failures of Opus are looking twice, not designing worse.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 918 passed / clean | 911 | green |
| Live designs that meet their brief | 4 of 4 | 2 of 2 | all |

## Decisions, risks
- D-352, D-353. New checks fail older runs (five since phase 48); each says why in its record

## Next
- Phase 50, pictures one can hand over. Chosen by the agent; the user may put another first
- Needed from the user: what docs/NEEDED.md lists, above all EN 1995-1-1 and kg of CO2 of materials with their source
