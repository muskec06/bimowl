# bimowl progress report — 2026-12-21 — Phase 5 phase end

## Summary
Phase 5 (drawings) is done. From the model, bimowl draws dimensioned floor plans, declared
sections and the four elevations. Each comes as an A3 SVG sheet and as a layered R2000 DXF
with real DIMENSION entities. All 44 example DXF files pass a strict ezdxf audit in CI.
Sections are a new, semantic statement: `section S1 along B offset 600 from 1 to 6`.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-5/05a-sections | 0615716 | `section` statement (E0117–E0120) and cut/projection section drawings. |
| phase-5/05b-elevations | 5dd5594 | Four elevations with a nearer-cover visibility rule. |
| phase-5/06-phase-6-plan | see STATUS | Phase 6 steps: own STEP reader, IFClite decision, import. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 89 passed + ifc, xlsx, ids, dxf oracles; eval 15/15 | 85 passed | green |
| tower-30: lines / elements / IFC time | 116 / 7,760 / 0.17 s | 113 / 7,760 / 0.17 s | <150 / ~20,000 / <2 s |
| tower-30 drawings (`draw --all`) | 37 sheets: 32 plans, 1 section, 4 elevations | 32 plans | – |
| DXF audit (ezdxf 1.4.2) | 44 files, 0 errors, 0 fixes | 42 files | 0 |

## Phase 5 against PROJECT.md §5 and §7
- §5 phase 5 is met: plan, section and elevation drawings, as SVG and as layered,
  dimensioned DXF.
- §7 is unchanged: the tower compiles in 0.17 s and its source has 116 lines. The +3 lines
  are the section declaration.

## New decisions
- D-044: the `section` statement; section cut and projection behind the plane up to the next axis.
- D-045: elevations: extent rectangles, hidden only when a nearer wall, column or slab covers them fully.

## Risks and open questions
- No CAD program has opened the DXF files (ezdxf is the only oracle) → owner test welcome.
- Phase 6 may adopt IFClite. If its licence is not on the allowed list, the step stops and asks the owner.

## Next
- phase-6/01-step-reader, 02-ifclite-adapter, 03-ifc-to-model, 04-foreign-takeoff-checks.
- Needed from the user: none now (phase-6/02 may ask for a licence decision).
