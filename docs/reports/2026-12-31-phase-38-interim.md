# bimowl progress report — 2026-12-31 — phase 38 interim

## Summary
Phase 38 is about what a permit asks of drawings, by the Turkish rules for planned areas (PAİY). Half of it is done: areas.
A model now says what is built, what of it counts for the floor ratio and by which article, and what each home or shop owns, on the terminal, as CSV and on a sheet.
Numbers of small houses were met by hand; **no office has yet held a real permit next to it.**

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 what is built | 49095b2 | `areas`: every level by use, parts that add up to the level |
| 02 what counts | 6c7cc10 | `rule ratio not …`: what the ratio leaves out, with article and limit; `rules tr` has them |
| 03 shares of homes | HASH118 | `areas --units`: net, gross, stores, part of the common, share of the land |
| 04 the sheet of areas | HASH119 | `draw --areas`: storeys with numbered parts and four tables |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 810 passed | 803 | green |
| residential-6: floor ratio | 2.23 | 2.34 (all floors) | explained line by line |

## New decisions
- D-302: `areas` says what is built, apart from what counts; its parts add up to the level
- D-303: what the ratio leaves out is said by lines of a model or a rule pack, and every command takes that number
- D-304: common area by gross with balconies and stores; shares of the land are a proposal

## Risks and open questions
- Exceptions of the text that a model cannot see (shelters, twice the parking asked) → listed in docs/RULES.md
- The land goes by worth, by a law that was not read → the sheet calls it a proposal
- Galleries of three examples and a strip of residential-6 have no name and count as `no name`

## Next
- 05 walls and roofs at 1:20, 06 where parts meet, 07 earth, cars and trees, 08 phase end
- Needed from the user: a permit's table of areas to hold beside ours, if one may be shown (docs/NEEDED.md)
