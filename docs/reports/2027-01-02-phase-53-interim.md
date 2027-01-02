# bimowl progress report — 2027-01-02 — phase 53 interim

## Summary
Stairs, the part of a building where live runs lost most calls, are put right by one command: eight warnings of the
start model `residential-6` go with two calls. Pictures come without a camera in the model, and one edit goes through
several files. The most important finding: agents do not need more hints for a stair, they need its lines at once.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 53/00 | c632c0e | `railing … round <region>` finds the edges of a hole itself; `forms stairs` |
| 53/01 | 358d184 | a model without `shot` lines shows street, air, garden and rooms; `shots --write` keeps them |
| 53/02 | 52530ce | one `edit` for several files, `--rename` a type everywhere, warnings told apart from older ones |
| 53/03 | HASH212 | `bimowl stairs --mend`: two flights, landing, hole, guards and doors, in the core or in one made longer |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 942 passed / clean | 938 | green |
| Warnings of the core of `residential-6` (start) | 0 after 2 calls | 8 | 0 |
| Live runs of `core-mend` | none yet (53/04) | – | pass |

## Decisions
- D-363 to D-366

## Risks and open questions
- `--mend` knows cores of four walls written as one `loop`; others are told the size they need
- It makes a stair that `check` finds sound; ways out by law are not judged by it

## Next
- 53/04: `core-mend` and one old task by two models, phase end
- Needed from the user: what docs/NEEDED.md lists
