# bimowl progress report — 2026-12-21 — phase 5 interim

## Summary
Phase 5 has 4 of 6 steps done. Plans are now cut from the model, dimensioned and labelled.
They are written as A3 SVG sheets and as layered R2000 DXF. Every example DXF passes a strict
ezdxf audit in CI. The dimensions come from the geometry: a test checks the house facade
chain against the qto wall length and the grid chain against the axis spacing.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-4/06-phase-5-plan | b67e239 | Phase 5 step files and the phase 4 report. |
| phase-5/01-plan-cut | 3adc0fb | bimowl-draw: plan cut 1.2 m up as typed primitives on 11 layers. |
| phase-5/02-plan-svg | 8fdcaf1 | A3 SVG sheets at the smallest fitting scale; CLI and MCP `draw`. |
| phase-5/03-dimensions | 5a6560f | Facade, grid and overall chains, level mark, room labels, opening tags. |
| phase-5/04-dxf | see STATUS | Own R2000 DXF writer with DIMENSION entities; ezdxf audit in CI. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 85 passed + ifc, xlsx, ids, dxf oracles | 77 passed | green |
| tower-30: lines / elements / IFC time | 113 / 7,760 / 0.17 s | 113 / 7,760 / 0.17 s | <150 / ~20,000 / <2 s |
| tower-30: 32 plans, SVG / DXF | 0.18 s, 4.1 MB / 0.31 s, 14 MB | – | – |
| DXF audit (ezdxf 1.4.2) | 42 files, 0 errors, 0 fixes | – | 0 |
| Agent eval: success | Haiku 5/5, Sonnet 5/5 (phase 4) | – | reported from a script |

## New decisions
- D-040: drawings are typed primitives on fixed layers, shared by every writer.
- D-041: A3 SVG sheets, standard scales, no date in the title block.
- D-042: dimension chains and labels; collision avoidance with fixed shifts.
- D-043: own R2000 DXF writer; ezdxf is the CI oracle.

## Risks and open questions
- The DXF files were never opened in a real CAD program; ezdxf is the only oracle. → An owner
  test in AutoCAD or LibreCAD is welcome; the format choices (R2000, no proxy objects) are safe.
- Small texts (300 mm wall ends) crowd at corners. → Fix this in the drawing polish of phase 10/11.

## Next
- phase-5/05-sections-elevations (`section` statement, cut and view drawings)
- phase-5/06-phase-6-plan (phase-end report)
- Needed from the user: none
