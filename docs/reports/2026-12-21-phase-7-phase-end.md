# bimowl progress report — 2026-12-21 — phase 7 phase end

## Summary
Phase 7 is done. A building is now described by relations (parameters, regions, rooms by width),
can start as massing, and carries its variants as short `option` blocks that `bimowl compare`
puts in one table. On tower-30 the table shows at once that 200 mm lower storeys save 2.4 % of
the cost but push beams into partitions (54 clashes) and miss a facade requirement.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-7/05-options | 4c3cabd | `option` blocks, `--option`, `bimowl compare` (CLI and MCP). |
| phase-7/06-phase-8-plan | 591d80f | Phase 8 in eight steps, facade parts first, Blender from step 05. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 113 passed + readme, evals, roundtrip, ifc, foreign, xlsx, ids, dxf | 110 passed | green |
| tower-30: source lines / elements / resolve time | 136 / 7,760 / 24 ms | 127 / 7,760 / 22 ms | <150 / ~20,000 / <2 s |
| Agent eval: recorded runs passing | 18/18 on 6 tasks | 18/18 | – |
| Agent prompt | ~1,646 tokens (estimated) | ~1,597 | – |

## Phase 7 against PROJECT.md §5 and §7
- §5: constraint placement, progressive design and option comparison exist and are used by examples.
- §7: source under 150 lines holds with three options in the file (+9 lines). tower-30 has
  7,760 elements, not the 20,000 the criterion names. Opening in Revit is still untested.

## New decisions
- D-055 massing and stages (interim report). D-056 options and what `compare` measures.

## Risks and open questions
- No live agent has used `option` or `compare` yet; the evals only show nothing else broke.
- The areas of `compare` were checked by hand on tower-30 (facade) and on two small models.
- DXF files were never opened in a real CAD program, nor a Revit or Archicad IFC read.
- Rendering on 4 CPU cores may be too slow for final stills and video → step 05 measures it.

## Next
- phase-8/01-railings-and-balconies, 02-frames-and-curtain-walls, 03-looks-and-site, 04-shots.
- Needed from the user, not before step 05: a GPU machine or none (cost), and whether AI image
  enhancement is wanted (paid service). Everything until then runs without a decision.
