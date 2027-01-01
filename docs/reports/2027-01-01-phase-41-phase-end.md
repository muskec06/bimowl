# bimowl progress report — 2027-01-01 — phase 41 phase end

## Summary
Phase 41 is done: a car is driven from the street over the plot, through gates and down the ramps into every parking bay, with cars in all the others. `check` names the bays it does not get into and what keeps it out; a sheet draws the way into the worst one.
A new rule found a flaw of its own at once: trees counted as wide as the height of their crown, and three recorded eval runs that had passed failed. With the stems they pass again.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 the way of a car | 21352a1 | crate `bimowl-cars`, `bimowl cars`, W0625, `rule parking turn min` |
| 02 slopes for cars | 76b3c01 | `ramp … ease 3000` in plan, 3D, IFC and back; W0626 where a car would touch |
| 03 turning into a bay | 7ea50f0 | the column or wall in the way is found by trying without it; W0627 where no door opens |
| 04 the sheet of cars | 5b063b8 | `draw --level B1 --cars`, in `--all`, DXF and three languages; `bimowl forms cars` |
| 05 phase end | ea097a8 | the runs below and what they met |

## The live task `garage-new` (35 calls allowed)
| Model | Calls | Right after | Result |
| --- | --- | --- | --- |
| Opus | 19 | 18 | passed, 18 of 18 bays |
| Sonnet | 15 | 14 | passed, 18 of 18 bays |

One run each: a direction, no statistics. A first pair is void: the brief asked for a kind that cannot be counted (`shaft`, our mistake); both models were clean but could not end. That pair named a lift door taken for a front door (W0573), missing guards in `forms cars` and a hint without `lift`; all three are mended, so the second pair had it easier.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 842 passed | 831 | green |

## Decisions, risks
- D-316 to D-319. The car (4800 x 1800 mm, turning within 5800), the 120 mm of air under it and the 500 mm for a door are bimowl's own numbers, no regulation's
- Not looked at: the way out, two cars that meet, comfort; ground outside counts as level

## Next
- Phase 42, ways without steps: which rooms one reaches on wheels, from the street and from the bays. Nothing in bimowl says so today. Chosen by the agent (D-319)
- Needed from the user: what docs/NEEDED.md lists, for phase 42 above all the text on access (TS 9111 or what the town asks)
