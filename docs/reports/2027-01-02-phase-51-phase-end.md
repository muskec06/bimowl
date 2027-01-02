# bimowl progress report — 2027-01-02 — phase 51 phase end

## Summary
Phase 51 is done: pictures have an evening and say in words what they show, an office is furnished in lines one would say
aloud. Four live runs, two models, two tasks: all four pass, for the first time in one go. The most important finding: with
boxes out of the way, what costs time is round and leaning: a door in a round wall is not found by the wall's name.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 51/00 to 03 | 4bb72ae, 8233162, 734d887, b1a1733 | see the interim report |
| 51/04 | 8225cbd | the runs below; phase 52 planned |

## The live tasks
| Task (calls allowed) | Model | Calls | Right after | Tokens | Result |
| --- | --- | --- | --- | --- | --- |
| `office-interior` (30) | Opus | 21 (35 before) | 21 | 89,358 | passes |
| `office-interior` (30) | Sonnet | 19 (19 before) | 11 | 90,347 | passes |
| `shapes-new` (35) | Opus | 16 | 10 | 97,832 | passes |
| `shapes-new` (35) | Sonnet | 12 (19 before) | 10 | 105,035 | passes |

One run each: a direction, no statistics. The test of `office-interior` was corrected: it counted three carpets, and with
51/03 a style gives the café and the reception theirs too; it now asks for offices and meeting room by name.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 932 passed / clean | 926 | green |
| Live designs that meet their brief | 4 of 4 | 4 of 4 | all |

## Decisions, risks
- D-356, D-357
- A round room inside a room is not taken out of its area, and the coloured plan leaves the outer room out (found by the runs; 52/02)

## Next
- Phase 52, round rooms, leaning columns, areas that agree. Chosen by the agent; the user may put another first
- Needed from the user: what docs/NEEDED.md lists
