# bimowl progress report — 2027-01-01 — phase 47 interim

## Summary
Four steps of phase 47 are done: the house the models were asked for now holds on a second look. Walls over open rooms
are told, wide glass slides on tracks, a fence has a gate with leaves, the garden has lamps and a planting plan. The
most important finding came from the IFC schema check: parts without a quantity wrote an empty set, which is not valid.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 47/00 What a second look finds | HASH178 | W0637 tells a wall that stands on a slab alone over an open room |
| 47/01 Sliding doors and gates | HASH179 | Sashes on two tracks, arrows, the passage that really opens; gates have leaves |
| 47/02 The garden by night | HASH180 | Lamps by what they light, in pictures, plans, cost and IFC; W0638 a dark way in |
| 47/03 A planting plan | HASH181 | `draw --planting`: marks, a list of plants with numbers, what covers the plot |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 899, green | 890 | green |
| Agent eval (recorded runs) | see the README | 99 of 217 | |

## New decisions
- D-342: limits of a wall over an open room. D-343: what opens of sliding glass is its passage.
- D-344: lamps of the garden are named by what they light. D-345: plants and their number are the author's.

## Risks and open questions
- No lamp of the garden is on a circuit yet → open in the handoff note of 47/02.
- A tree on a path is not told → seen in a preview only; a candidate for the next phase.

## Next
- 47/04: `garden-new` again by two models, phase report, the next phase.
- Needed from the user: none now; the list in docs/NEEDED.md stands (EPD values, EN 1995-1-1 among it).
