# bimowl progress report — 2026-12-21 — Phase 2 phase end

At most 40 lines. Raw data: `python3 scripts/progress.py`.

## Summary
Phase 2 (quantities and cost) is done. The model gives joined wall geometry, a takeoff
(`bimowl qto`), a budget from a user-owned price book (`bimowl cost`, CSV/XLSX), and IFC
base quantities. Two independent readers agree with us in CI: IfcOpenShell (every stored
quantity, kernel volumes and slab areas within 0.5 %) and openpyxl (budget totals).

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-2/05-ifc-quantities | b2aa03a | Qto_*BaseQuantities in IFC, checked against qto and the kernel. |
| phase-2/06-phase-3-plan | 19e0757 | Phase 3 step files (brief, test, lint, clash, IDS, plan). |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 59 passed + ifc + xlsx oracles, CI green | 59 passed | green |
| tower-30: lines / elements / IFC time | 105 / 7,617 / 0.30 s (10.2 MB with quantities) | 105 / 7,617 / 0.25 s | <150 / ~20,000 / <2 s |
| Quantities IFC vs model (house, residential) | 1,195 values equal; kernel volumes 0.000 % | volumes only | < 0.5 % |

## Phase 2 against PROJECT.md §5 and §7
- Takeoff, cost from a user price book, CSV/XLSX budget: done (plus wall joins, IFC Qto).
- §7 "quantities from our model and from the re-imported IFC agree within 0.5 %": met for
  wall, slab, column, beam and space volumes and slab areas on the small examples; the
  tower is checked for stored quantities only (kernel time).

## New decisions
- D-030: IFC base quantities from bimowl-qto; spaces as gross quantities.

## Risks and open questions
- Space areas are gross (grid lines); net room areas need wall faces → a finishes step later.
- IDS oracle (IfcTester, LGPL, out of process) to be confirmed in phase-3/05.
- Element count gap to §7 (7,617 vs ~20,000) unchanged.

## Next
- phase-3/01-brief-format, 02-brief-checks, 03-geometric-lint, 04-clash.
- Needed from the user: none.
