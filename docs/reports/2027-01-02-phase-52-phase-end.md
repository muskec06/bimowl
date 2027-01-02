# bimowl progress report — 2027-01-02 — phase 52 phase end

## Summary
Phase 52 is done: round rooms, leaning columns and rooms in rooms are written in the words of the brief, and the reports
agree on their areas. All four live runs pass, two models and two tasks. The most important finding: what is left to guess
in a new building is the stair, its size for an unusual storey and the edge that lacks a guard.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 52/00 to 03 | 74ada9c, c8545e8, f428715, 53753c7 | see the interim report |
| 52/04 | 0cd449b | the runs below; several `--for` corrected after a look at the plan; phase 53 planned |

## The live tasks
| Task (calls allowed) | Model | Calls | Right after | Tokens | Result |
| --- | --- | --- | --- | --- | --- |
| `shapes-new` (35) | Opus | 10 (16 before) | 9 | 92,525 | passes |
| `shapes-new` (35) | Sonnet | 11 (12 before) | 9 | 85,744 | passes |
| `residential-budget` (15) | Opus | 11 | 11 | 75,760 | passes |
| `residential-budget` (15) | Sonnet | 10 (8 in phase 4) | 10 | 78,802 | passes |

One run each: a direction, no statistics. The change of a budget takes two calls more than in phase 4: `edit` takes one
file a call, and both models renamed the type in three files.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 938 passed / clean | 932 | green |
| Live designs that meet their brief | 4 of 4 | 4 of 4 | all |

## Decisions, risks
- D-358 to D-362
- The start model of `residential-budget` has eight warnings about its stair, falls among them; both models left them and said so

## Next
- Phase 53, stairs at the first go, pictures without a camera, changes across files. Chosen by the agent; the user may put another first
- Needed from the user: what docs/NEEDED.md lists
