# bimowl progress report — 2027-01-02 — phase 51 interim

## Summary
Four steps of phase 51 are done. Pictures have an evening, an agent that cannot open a picture reads what is in it, and an
office is furnished in lines one would say aloud. The most important finding: most of what agents worked out by hand was one
thought that the language had no word for, such as 14 desks in islands.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 51/00 Light in pictures | HASH199 | dark sky, lit windows and warm rooms at dusk; grey light when overcast; lamps shine |
| 51/01 What a picture shows | HASH200 | `shots` says what each picture shows and what is not in it; a shot over a pool has the pool in it |
| 51/02 Offices one works in | HASH201 | `desk x14 spread by 6`, `chair x2 across desk`, each of several; private offices and cafés by `furnish` |
| 51/03 Said in time | HASH202 | the whole size of a stair well in one message, doors into regions, `forms styles`, how far a piece has to move |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 932 passed / clean | 925 | green |
| `office-interior`, reference run: calls | 5 | 7 | fewer |

## New decisions
- D-356: several pieces over a floor are one line, and what goes by several goes by each of them

## Risks and open questions
- Offices of six desks and more that `furnish` lays out anew look different from before; written models stay as they are
- `spread` takes the box around a room: in an L-shaped room some pieces may stand outside, and `check` says so

## Next
- 51/04 phase end with live runs
- Needed from the user: what docs/NEEDED.md lists
