# bimowl progress report — 2026-12-27 — phase-18 interim

## Summary
Doors and stairs of a model can now be used and not only counted, a set of drawings speaks the language of its model, and two issues
of a building can be told apart: in words and quantities with `changes`, on the sheets as clouds with `draw --since`. The most
important finding: clouds had to come from the drawings, not from the changed elements, for a sheet may hide one or show it otherwise.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 doors that open | 8ea1721 | Doors blocked by walls and stairs without room before them are warnings; a door says into which room it opens |
| 02 sheets in Turkish | 99c6e99 | All words of the sheets from one table in English, Turkish and German; DXF and DWG got title block and cover |
| 03a what changed | d120311 | `changes`: levels, axes, types, elements, quantities and cost between two states |
| 03b clouds | with this report | `draw --since`: clouds, the issue in the title block, a cover that names the sheets without a change |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 437 passed, all script checks ok | 421 (phase 17) | green |
| A model against itself, `--since` | no cloud on any sheet of 10 examples and 7 fixtures | — | none |
| The same set without `--since` | 291 files byte for byte as before | — | same |
| tower-30, 41 sheets against an older state | 11 s in a debug build | — | — |

## New decisions
- D-179, D-180: how doors are judged; live runs use the strongest model at hand
- D-181: words of sheets from one table, English is the key
- D-182: elements pair by id, then by place; geometry is compared, not text
- D-183: clouds from the lines of two drawings, not from elements

## Risks and open questions
- A change that no sheet shows has no cloud → said in docs/LANGUAGE.md; `changes` tells it
- The German words of the sheets were not read by a German speaker → owner
- The macOS job of `binaries` found no machine at GitHub twice → looked at after each push

## Next
- 04 standing and new, 05 twenty thousand elements, 06 walls that hold earth, 07 phase end
- Needed from the user: none for these steps; still open are the trials in AutoCAD and Revit and docs/RELEASE.md
