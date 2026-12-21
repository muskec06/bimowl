# bimowl progress report — 2026-12-21 — Phase 1 phase end

At most 40 lines. Raw data: `python3 scripts/progress.py`.

## Summary
Phase 1 (IFC and 3D) is done: the text model compiles to IFC4 with our own writer, to GLB
and to an isometric SVG preview, all dependency-free. A new CI job validates every example
with a pinned IfcOpenShell (schema, EXPRESS rules, class counts, wall/slab volumes within
0.5 %) and proves a broken IFC is rejected. Phase 2 (quantities and cost) is planned.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-1/05-ifc-validation | d976ac6 | IfcOpenShell oracle in CI and check.sh; `stats --json` gives volumes. |
| phase-1/06-phase-2-plan | a1b6f03 | Phase 2 step files 01–06; STATUS and history updated. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 47 passed + ifc-validate, CI green | 47 passed | green |
| tower-30: source lines / elements / IFC time | 105 / 7,617 / 0.25 s release | 105 / 7,617 / IFC+GLB 1.0 s | <150 / ~20,000 / <2 s |
| IfcOpenShell issues on the three examples | 0 | 0 (container only) | 0 in CI |
| Wall/slab volume, IFC kernel vs model (house, residential) | 0.000 % | – | < 0.5 % |

## Phase 1 against PROJECT.md §5 and §7
- Own IFC4 writer, GLB with per-type materials, agent-readable SVG preview, CI validation: done.
- §7: tower IFC well under 2 s; storeys and classes verified by count in CI. The Revit open
  test is manual (phase 10); the open-viewer test is covered by IfcOpenShell.

## New decisions
- D-026: IfcOpenShell 0.9.0.post1 + pytest pinned, out of process, CI oracle.

## Risks and open questions
- Element count gap (7,617 vs ~20,000) → partitions per apartment and facade elements in
  later phases; the IFC time budget leaves room (0.25 s now).
- Corner overlaps double-count wall volume → phase-2/01 wall joins, before any takeoff.
- Price data: phase 2 uses only a user-supplied price book with sample numbers; official
  regional packs stay an owner decision for phase 11 (D-015).

## Next
- phase-2/01-wall-joins, 02-takeoff, 03-price-book-and-cost, 04-budget-export.
- Needed from the user: none.
