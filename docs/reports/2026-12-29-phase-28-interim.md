# bimowl progress report — 2026-12-29 — phase 28 interim

## Summary
`bimowl circuits` finds which lights, sockets and machines of a home hang on which circuit of its board, without a line for each; rules say how many hang on one and how many a home has at least.
Four of eight steps are done; ways of cables, sheets, IFC and works are left.
The most useful finding: article 52 of the Turkish rules for electricity could be read whole after all, and it asks for two circuits of lights in a home where we made one.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 what the runs met | 89e9cc5 | `check` says how far a ceiling must hang to hide waste, `works` where a door was |
| 02a circuits from a board | 89e9cc5 | a crate of its own, a piece `fuseboard`, equal homes told once |
| 02b how much a circuit takes | b3d74ea | `rule circuit lights or sockets max`, by the use of a room if one likes |
| 02c circuits by area | 4cbedc4 | `rule circuit lights or count min`, W0596, `rules de`, a place for the board from `furnish` |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 649 passed | 644 | green |
| Agent eval: recorded runs that pass | 70/152 on 28 tasks | 69/148 | |
| Circuits of `flats-40` (312 homes) | 1953, with `rules tr` 2265 | none | |

## New decisions
- D-243: circuits are found, never written, and keep to one level
- D-244: the fullest circuit is divided until a home has as many as a rule asks; a pack may hold numbers of second hand if each line says so

## Risks and open questions
- DIN 18015-2 is known from a table of a maker only → whoever has the standard should compare
- No loads, breakers or cable sizes: an electrician's (D-009)

## Next
- 03 ways of cables, 04 sheets for the electrician, 05 IFC and works, 06 phase end
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials
