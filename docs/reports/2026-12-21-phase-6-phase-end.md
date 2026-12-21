# bimowl progress report — 2026-12-21 — phase 6 phase end

## Summary
Phase 6 (IFC in) is done, with our own reader and no new dependency. Every reading command takes
an IFC4 file in place of a model. A test building written by IfcOpenShell is read without skipped
geometry, and each compared volume is within 0.5 % of IfcOpenShell's kernel. Files exported by
Revit, Archicad or other commercial tools have not been tried.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-6/05a-foreign-fixtures | fd66f05 | Test building by IfcOpenShell; mapped items, clipping, steel profiles. |
| phase-6/05b-faceted-solids | 4ec56da | Breps, tessellations and leaning extrusions through a closed mesh. |
| phase-6/06-phase-7-plan | 80b7275 | Phase 7 steps: parameters, regions, rooms, massing, options. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 106 passed + readme, roundtrip, ifc, foreign, xlsx, ids, dxf | 103 passed | green |
| Our quantities vs re-imported IFC | 0.000 %, 3 examples | 0.000 % | ≤ 0.5 % |
| Foreign building vs IfcOpenShell kernel | worst 0.43 % (round and rounded profiles) | – | ≤ 0.5 % |
| tower-30: lines / raw offsets | 116 / 60 | 116 / 60 | <150 / ≤ 10 (phase 7) |

## Phase 6 against PROJECT.md §5 and §7
- §5: takeoff and checks work on files we did not write; the reader is ours, not IFClite (D-047).
- §7: quantities from the re-imported IFC agree within 0.5 %. Opening in Revit is still untested.

## New decisions
- D-050: clipped solids become stacks of voids; doors and windows take their opening's shape.
- D-051: faceted solids are cut into prisms; meshes that do not close are refused.

## Risks and open questions
- main was red for two pushes: CI had a newer clippy than the session. → setup.sh now updates Rust.
- Advanced breps, revolved and swept-disk solids are skipped, with a count (W0601).
- The evals were not rerun in phase 6 (the language did not change).

## Next
- phase-7/01-parameters, 02-regions, 03-rooms-by-relation, 04-progressive-design.
- Needed from the user: a real IFC4 export (Revit or Archicad), if one can be shared.
