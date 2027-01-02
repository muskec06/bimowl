# bimowl progress report — 2027-01-02 — phase 55 interim

## Summary
What cost rounds in the last live designs is now chosen by commands that try layouts and keep what all checks like best: rows
of bays, the ramp to them, and the sizes of slim members. The most important finding: on both live basements the command
lays out as many bays as the models did by hand, or more.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 55/00 | 455ca3f | Pictures of a building without a plot stand on the ground; a stair that comes out on an open roof is told |
| 55/01a | 73e8b4d | `cars --lay`: rows of bays between the columns, each bay driven into |
| 55/01b | 00c2e46 | The same lays a ramp with hole, guard and gate where none is; W0625 names what closes a ramp |
| 55/02 | 8f628ac | `structure --mend`: slabs, beams, columns and walls get their sizes together |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 952 passed / clean | 945 | green |
| Bays in the basement of two live `podium-new` runs, their ramps kept | 30 and 34 | 30 and 33 by hand | as by hand |
| The same without a ramp | 30 and 41 | — | |
| Slim members of a model made thin on purpose, after one call | 0 of 17 warnings | 17 | 0 |
| Time of `core` on a large model | 8 s | 15 s (debug build) | |

The two times of `core` come from different builds, so they say nothing of the gain. The bays were counted once by hand on
models at hand; no script repeats it.

## Decisions, risks
- D-372 to D-375
- Rooms on the ground floor that the new drive runs into are named, not changed
- `structure --mend` takes 4 to 17 s on a large model, `cars --lay` 4 to 18 s

## Next
- 55/03: live runs with these commands, phase report
- Needed from the user: what docs/NEEDED.md lists
