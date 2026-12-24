# bimowl progress report — 2026-12-24 — phase 12 interim 5

## Summary
Twenty of twenty-three steps of phase 12 are done. bimowl can now be tried without installing anything: an editor, a gallery of
eleven buildings and the documents are on https://muskec06.github.io/bimowl/, published from main when every check is
green. Every model and command in the first tutorial is run by a test. The two new buildings found three faults of our own
(a half ring lost its length on the way back from IFC; courts without ground; panels without weight): repaired.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 03c-playground | fc49bef | write in the browser, see plans, quantities and brief; the model travels in a link |
| 04a-gallery | c242624 | pictures, plan, numbers and text of every building, rendered in CI; agent runs with the failed ones |
| 04b-gallery-examples | 1967483 | a block round a garden and a round tower, both with a brief |
| 05-docs-site | 1a9ac9e | first house in seven steps, the language by topic, all codes; each step opens in the editor |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 306 passed, all script checks ok | 300 | green |
| Buildings with pictures | 11, 24 pictures | 0 | — |
| Codes in the table | 149, equal to the source | — | all |
| Pages of documents | 27 from 11 files | — | nothing written twice |

## New decisions
- D-131: plain text editor, model in the address; D-132: GitHub Pages from CI (owner's choice)
- D-133: gallery pictures rendered in CI, kept by content
- D-134: documents are pages made by our own script, the tutorial is its own test

## Risks and open questions
- That a newcomer needs half an hour is an estimate; nobody has tried
- A change of render.py renders all pictures again (about half an hour of CI)

## Next
- 06-release (prepared, nothing sent), 07-packs, 08-phase-end
- Needed from the user: AutoCAD 2024 and Revit trials of the exported files; the page tried on a phone, when convenient
