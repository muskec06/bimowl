# bimowl progress report — 2027-01-01 — phase 39 phase end

## Summary
Phase 39 is done: fewer calls for a model. Recorded runs showed that drafts are not what costs, but asking one report after the other; one call now answers several questions, and the last answer has the numbers.
The same two tasks, run again by two models: **155 calls before, 62 now, all four runs pass; before, two of four did.**
**Tokens hardly changed** (382,000 before, 374,000 now): fewer calls save time and patience, not yet tokens.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 where calls go | HASH124 | `scripts/eval-calls.py` replays recorded runs and counts what each call was for |
| 02 several questions in one call | HASH125 | `--also "areas; heat --rooms; draw --level L00"` of `test`, `check` and `edit --check` |
| 03 the answer has the numbers | HASH126 | `test --final` ends with areas, heat, cooling, light and sound |
| 04 doors told where they are free | HASH127 | W0542 names a hinge, a place or a side that was tried |
| 05 errors that show the line | HASH128 | hints with the line's own numbers; windows on a loop a little beside its axis |
| 06 phase end | HASH129 | the runs below; a room is found by its use, if one alone has it |

## The live tasks (calls, before → now)
| Task | Opus | Sonnet | Allowed |
| --- | --- | --- | --- |
| ratio-new | 27 → 11 | 50 → 17 | 30 |
| office-climate | 55 → 19 | 23 → 15 | 25 |

One run each: a direction, no statistics. Both runs of `office-climate` left the same hole and said so: no report counts the warmth of the air that is brought in, by their guess near 10 kW beside 12 kW for the whole house.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 825 passed | 820 | green |

## Decisions, risks
- D-308: questions of `--also` only read; D-309: walls of a loop found up to 500 beside an axis; D-310: a hint names only what was tried
- The newest runs are two tasks; others may still meet what these did not

## Next
- Phase 40, air that is brought in: its warmth and cooling, a unit that gets heat back, ducts to the rooms, what the fan must press. Chosen by the agent (D-311), because both runs asked for it.
- After it, if the owner agrees: the plot one can drive on.
- Needed from the user: what docs/NEEDED.md lists
