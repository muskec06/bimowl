# bimowl progress report — 2027-01-02 — phase 53 phase end

## Summary
Phase 53 is done: stairs come right at the first go or by one command, a model shows itself without a camera, and one edit
goes through several files. All four live runs pass, `core-stair` for the first time. The most important finding: a command
that writes a whole part (stair, hole, guards, doors) saves more rounds than better hints for each.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 53/00 to 03 | HASH209, HASH210, HASH211, HASH212 | see the interim report |
| 53/04 | HASH213 | the runs below; phase 54 planned |

## The live tasks
| Task (calls allowed) | Model | Calls | Right after | Tokens | Result |
| --- | --- | --- | --- | --- | --- |
| `core-mend` (15) | Opus | 6 | 5 | 73,555 | passes |
| `core-mend` (15) | Sonnet | 10 | 8 | 74,717 | passes |
| `core-stair` (25) | Opus | 6 | 6 | 78,827 | passes, after the task's pattern was mended |
| `core-stair` (25) | Sonnet | 5 (17 before) | 5 | 76,844 | passes |

One run each: a direction, no statistics. The pattern of `core-stair` asked for a line `L03: …`; `ways` writes `L01..L03: …` when
storeys are alike. The design of Opus has what was asked; the pattern takes both forms now.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 942 passed / clean | 938 | green |
| Live designs that meet their brief | 4 of 4 | 4 of 4 | all |

## Decisions, risks
- D-363 to D-367
- `--mend` knows cores written as one `loop` of four grid points only

## Next
- Phase 54, a core at once: what the runs met, hints that are applied, stair, lift and lobby by one command. Chosen by the
  agent; the user may put another first
- Needed from the user: what docs/NEEDED.md lists
