# bimowl progress report — 2026-12-22 — phase 10 interim 2

## Summary
Mixed buildings are now possible: car ramps, parking rows that count themselves, a podium with a
set-back tower as fourth example. The owner asked for other geometry; round floors are the first
part, curved walls follow before the renderer export.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-10/01ca-ramp | ac47fff | A leaning ramp with slope and headroom checks. |
| phase-10/01cb-parking-bays | b62c688 | One line per row; bays that fit between the columns are counted. |
| phase-10/01d-podium-example | 9bc5df4 | Podium and tower as example, eval task podium-new. |
| phase-10/01e-round-outlines | PENDING01E | Arched edges and circles with exact areas; true arcs in IFC and DXF. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 194 passed + the script checks | 179 passed | green |
| Examples | 4 (one no prism) | 3 | – |
| podium-new, live runs passing | 1 of 4 (one failure is a lost record) | – | – |
| Agent eval: recorded runs passing | 27/33 on 9 tasks | 25/28 on 8 | – |
| Agent prompt | ~2,171 tokens (estimated) | ~2,018 | 2,500 |

## New decisions
- D-081, D-082: ramp as one leaning body; a parking row is one element, its bays are geometry.
- D-083: edits outside the eval tool are recorded. D-084: arcs as chords with the true area.

## Risks and open questions
- Haiku did not reach the parking count in two runs: parking layout is hard for a small model.
- No IFC of ours was opened in Revit or Archicad yet, neither ramps nor round slabs.
- `check` does not see whether a car can turn into a ramp.

## Next
- phase-10/01f-curved-walls, then 02-renderer-export.
- Needed from the user: none.
