# bimowl progress report — 2027-01-02 — phase 52 interim

## Summary
Round rooms, leaning columns and rooms in rooms are said in the words of the brief: both models that passed `shapes-new` in
phase 51 can be written without one offset. Reports agree on the area of a room. The most important finding: a hall
with a round room in it was counted whole in quantities and the brief, and left out of the coloured plan.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 52/00 | 74ada9c | a door in a round wall by the side it faces; `forms shapes` |
| 52/01 | c8545e8 | beams to the foot of a leaning column end over its head; they may end on the end of a wall |
| 52/02 | HASH206 | a room that stands in another is a hole in its floor; `areas` says where a part has no name |
| 52/03 | HASH207 | the counter looks at the entrance, `--for` for each room, hints with the millimetres to move |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 938 passed / clean | 932 | green |
| Hall of `shapes-new`, m2: quantities / between walls / coloured plan / `areas` | 361 / 346 / 346 / 369 | 402 / 387 / none / 369 | agree |
| `office-interior`: calls of `furnish` that dress the floor | 1, no warning of use after it | one for each room | 1 |

## Decisions
- D-358 to D-361

## Risks and open questions
- Areas of halls with cores in them are smaller than before (`round-tower`, `podium-tower`): budgets by room area fall with them
- Seats look for the counter's sight, not for the best light → a person may prefer otherwise; the lines are plain and can be changed

## Next
- 52/04: live runs, phase end
- Needed from the user: what docs/NEEDED.md lists
