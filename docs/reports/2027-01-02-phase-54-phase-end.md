# bimowl progress report — 2027-01-02 — phase 54 phase end

## Summary
Phase 54 is done: an empty core gets its stair, lift and lobby from one command, and hints that are an exact change are put
in by `check --mend`. All four live runs pass; `podium-new`, a podium with a tower over a car park, for the first time. The
most important finding: what the checks know can choose a layout, not only judge one.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 54/00 | 0f7bbfe | `remove railing guard*`; an example lift that keeps `rules tr`; walls of a `loop` by side |
| 54/01 | f1a8abe | `check --mend`: exact hints, each tried in memory and kept only if warnings go |
| 54/02 | e2c6357 | `bimowl core`: 16 ways to lay out a core, judged by all checks |
| 54/03 | 1216e9e | the runs below; phase 55 planned |

## The live tasks
| Task (calls allowed) | Model | Calls | Right after | Tokens | Result |
| --- | --- | --- | --- | --- | --- |
| `core-stair` (25) | Opus | 6 (6 before) | 5 | 74,266 | passes |
| `core-stair` (25) | Sonnet | 6 (5 before) | 5 | 73,116 | passes |
| `podium-new` (35) | Opus | 6 (never run) | 6 | 95,956 | passes |
| `podium-new` (35) | Sonnet | 23 (29 before, failed) | 22 | 107,872 | passes |

One run each: a direction, no statistics. In `core-stair` the calls did not fall, the rounds that failed did (from one to none).

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 945 passed / clean | 942 | green |
| Live designs that meet their brief | 4 of 4 | 4 of 4 | all |
| Warnings of the core of `residential-6` (start) | 0 after 1 call | 0 after 2 | 0 |

## Decisions, risks
- D-368 to D-371
- `core` refused walls written in several templates until Sonnet met it; mended after the runs, so no live run has used it so
- `core` takes some seconds on a large model; one stair and one lift only

## Next
- Phase 55, a car park at once: ground and roof in pictures, bays and ramp, sizes together. Chosen by the agent; the user may
  put another first
- Needed from the user: what docs/NEEDED.md lists
