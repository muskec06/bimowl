# bimowl progress report — 2026-12-29 — phase 24 interim

## Summary
The corners under a roof are closed, what cost the live runs their calls is told or works, plans have their names in free places, and water finds its way like the heating.
Four of seven steps are done; waste pipes, the rest of services and the phase end are left.
The most useful finding: outside checks on `examples/villa` found three things in one round that our own tests did not (layers of the DXF, pieces of pipe that stand upright, pipes the GLB does not have).

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 corners under a roof | 226a25f | walls of unequal height meet: the higher one runs through |
| 02a what the runs met | a5f633a | `furnish`, ground line of elevations, the stair of a house, W0590 |
| 02b names on plans | 499470e | names choose a free place, sizes of gables under a roof |
| 03 water pipes | HASH243 | cold from a meter, a written pipe or a shaft, hot from the boiler, to every tap |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 600 passed | 592 (phase 23) | green |
| Agent eval: recorded runs that pass | 66/134 on 26 tasks | the same | |
| Pipes of the villa found by two words | 204 m heating, 84 m water | 204 m heating | |

## New decisions
- D-227: how walls of unequal height meet
- D-228: where water comes from and how its pipes are sized

## Risks and open questions
- The curve of DIN 1988-300 is quoted from handbooks, the standard was not read → sizes are a first guess, no sign-off (D-009)
- `tests/fixtures/flats-40` has 312 homes with water now: its IFC takes longer to write → ways of storeys that are alike are found once
- No live run in this period: whether agents use `meter` is seen at the phase end

## Next
- 04 waste pipes, 05 services to the end, 06 phase end with live runs
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials
