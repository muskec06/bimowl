# bimowl progress report — 2027-01-02 — phase 57 interim

## Summary
The first draft was drawn without knowing what the rules ask, and was mended for many calls. Now the limits of a rule set stand on the
pages read before drawing, a grid that parks is told before there is a model, each stair to a roof gets its house and a home is
furnished for those who live in it.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 57/00 | HASH228 | `forms stairs|homes|cars|…` say what `rules tr` asks; `core --no-roof`; floor under low eaves counts |
| 57/01 | HASH229 | `cars --grid 28` tells the grids that hold 28 bays with ramp and core |
| 57/02 | HASH230 | `stairs --mend` puts a house over every stair; podium-tower, residential-6 and round-tower have theirs |
| 57/03 | HASH231 | `furnish --for 3` furnishes a household: one toilet, one table, a double bed in the largest bedroom |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 962, green | 957, green | green |
| tower-30: source lines / elements / compile time | see README (from scripts/readme.py) | same | <150 / ~20,000 / <2 s |
| Agent eval: recorded runs that pass | 125 of 256 on 46 tasks (not run anew in this period) | 125 of 256 | — |

## New decisions
- D-382, D-383: limits come from the packs; the grids searched are square and hold three cars between columns
- D-384: tower-30 keeps its open roof holes, it is the measure for a tower in under 150 lines
- D-385: a house whose rooms have no dots in their names is one home

## Risks and open questions
- Whether first drafts hold better is not measured yet → live runs in 57/04
- residential-6 costs 67,000 more with its house on the roof; its brief asks for at most 10,200,000 now
- Limits a model writes itself (`rule` lines) are not told before drawing

## Next
- 57/04: live runs of `podium-new` and `homes-new`, phase report, next phase
- Needed from the user: nothing new; docs/NEEDED.md stands
