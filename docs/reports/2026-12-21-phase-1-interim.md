# bimowl progress report — 2026-12-21 — Phase 1 interim

At most 40 lines. Raw data: `python3 scripts/progress.py`.

## Summary
bimowl now writes its own IFC4, a GLB and an isometric SVG preview from the text model,
with no external dependencies. All three examples validate in IfcOpenShell 0.9.0 with 0
issues, and wall/slab volumes match the geometry crate exactly. The tower preview needed
pixel-level culling to stay under the 500 KB agent-readable limit (now 449 KB).

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-1/01-geometry | f4846a0 | Every element becomes vertical prisms with tracked opening voids. |
| phase-1/02-step-writer | 6ab75be | Own STEP writer, IFC4 header, spatial tree and grid, stable GlobalIds. |
| phase-1/03-ifc-elements | 8024d65 | Walls, slabs, columns, beams, stairs, spaces, doors, windows, types, materials. |
| phase-1/04-glb-and-preview | 11f2281 | GLB export (node per element) and isometric SVG preview with golden tests. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 47 passed, CI green | 31 passed | green |
| tower-30: source lines / elements / compile time | 105 / 7,617 / IFC+GLB 1.0 s | 105 / 7,617 / – | <150 / ~20,000 / <2 s |
| tower-30 outputs: IFC / GLB / SVG | 8.0 MB / 10.9 MB / 449 KB | – | SVG < 500 KB |
| Agent eval: tokens per task / success rate (from phase 6) | – | – | |

## New decisions
- D-025: GLB node per element; SVG preview with face culling, CSS fills, `data-id` groups.

## Risks and open questions
- Element count gap (7,617 vs ~20,000): the tower has no partitions or furniture yet; the
  target needs interior walls per unit → reconsider in the phase-2 plan.
- No wall joins: corners overlap, so wall volumes double-count corners → phase 2
  quantities must handle joins before reporting concrete volumes.
- IFC validation runs only in this container so far → phase-1/05 adds it to CI.

## Next
- phase-1/05-ifc-validation (CI job with pinned IfcOpenShell, class counts, volumes)
- phase-1/06-phase-2-plan
- Needed from the user: none
