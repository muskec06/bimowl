# bimowl progress report — 2027-01-02 — phase 50 phase end

## Summary
Phase 50 is done: pictures of `shots` have white ceilings, round trees, whole walls and cameras that stand well. Four live
runs, two models, two tasks: all four designs meet their brief, three within the calls allowed. The most important finding:
the pictures are good enough now that what is missing shows: dusk looks like day, lamps are brown, and a model that may not
open a picture cannot know what is in it.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 50/00 to 03 | 7158682, d2f8c34, d6fbea8, d4ed1bb | see the interim report |
| 50/04 | 346b77d | no lines where pieces of one wall lie in one plane |
| 50/05 | da2e3a7 | the runs below; phase 51 planned |

## The live tasks
| Task (calls allowed) | Model | Calls | Right after | Tokens | Result |
| --- | --- | --- | --- | --- | --- |
| `villa-new` (30) | Opus | 16 | 9 | 94,594 | passes |
| `villa-new` (30) | Sonnet | 21 | 9 | 107,885 | passes |
| `office-interior` (30) | Opus | 35 | 29 | 91,976 | fails: calls |
| `office-interior` (30) | Sonnet | 19 | 17 | 92,032 | passes |

One run each: a direction, no statistics.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 926 passed / clean | 918 | green |
| Live designs that meet their brief | 4 of 4 | 4 of 4 | all |

## Decisions, risks
- D-354, D-355
- Shots of older models change a little: the eye of a camera in a room may step beside a wardrobe

## Next
- Phase 51, light in pictures and words for what is in them. Chosen by the agent; the user may put another first
- Needed from the user: what docs/NEEDED.md lists
