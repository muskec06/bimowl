# bimowl progress report — 2026-12-30 — phase 32 interim

## Summary
The places for shafts that one run tried by hand (1,911 of them) are now found by the program in seconds, for drains and for air, and told with what they take of which room.
On the house of the task `house-ceilings` one command and seven lines of ceilings meet all eight requirements of its brief. No model was asked again yet, so whether agents now stay within 25 calls is not known.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 what the runs met | 1998c12 | waste is judged along its way, `check` and `furnish --pipes` speak of the same rooms |
| 02 shafts one boxes in | f9bee6e | `cased IW` puts thin walls round a shaft where none closes it, with a panel if asked |
| 03 a place for a shaft | c03aafa | `furnish <bath> --pipes [--write]` finds a shaft where no layout is enough |
| 03b a place for air | 9f38c1c | `air --shaft [--write]` finds one shaft for all rooms without air |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 700 passed | 697 (phase 31) | green |
| agent eval | 74/172 runs pass on 32 tasks | the same | — |
| shaft for `house-ceilings` | about 5 s | 1,911 places by hand | under a minute |
| `furnish boys --pipes` of the school | 18 s | over 60 s | — |

## New decisions
- D-258 to D-260, D-263, D-264: how waste, casings and shafts are judged; one that stands free in a room comes last
- D-261, D-262: phases 34 to 37 are fire, sound, energy and the sums of heating, water, cooling and air

## Risks and open questions
- Places are found along the walls of the main grid only; turned parts get none, and no test has a beam in the way.
- A shaft is a proposal by geometry: no engineer's sign-off (D-009), nothing is said about fire between storeys before phase 34.

## Next
- 32/04 lamps left over, 32/05 phase end with live runs and the step files of phase 33
- Needed from the user: 3 to 5 IES or LDT files of lamps for phase 33; AutoCAD 2024, Revit and phone trials; answers to docs/RELEASE.md
