# bimowl progress report — 2027-01-02 — phase 48 phase end

## Summary
Phase 48 is done: a path goes to the door that is named, gates hang on it, trees and beds leave the ways free, halls are
furnished, and one call makes all pictures. Two models wrote the house with a garden a third time and both pass, with
half the calls. The most important finding: `furnish` still writes nonsense without a word when it is asked in a way
its author did not think of, a toilet in a living room, a picture where there is no wall.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 48/00 to 03 | c137756, 4d30521, 3d85d4e, 150fabd | see the interim report |
| 48/04 | 4a11b6d | the runs below |

## The live task `garden-new` (40 calls allowed)
| Model | Calls | Phase 47 | Phase 46 | Tokens | Result |
| --- | --- | --- | --- | --- | --- |
| Opus | 21 | 54 | 43 | 141,216 | passes |
| Sonnet | 27 | 51 | 32 | 114,716 | passes |

One run each: a direction, no statistics. Opus sent some calls together and filtered one file it read, which the task
does not allow; all its calls are counted. The first run of Sonnet, of phase 46, fails since this phase, as `furnish`
now fills rooms that run filled by hand.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 911 passed / clean | 899 | green |
| `garden-new` | 2 of 2 runs | 0 of 2 | both |

## Decisions, risks
- D-347 to D-351 (pictures in one call, paths by doors, rows give way, halls, phase 49)
- Replays depend on what `furnish` writes: a better set can fail an old run, which then says why

## Next
- Phase 49, furniture one can trust. Chosen by the agent; the user may put another first
- Needed from the user: what docs/NEEDED.md lists, above all EN 1995-1-1 and kg of CO2 of materials with their source
