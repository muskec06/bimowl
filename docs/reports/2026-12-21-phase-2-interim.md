# bimowl progress report — 2026-12-21 — Phase 2 interim

At most 40 lines. Raw data: `python3 scripts/progress.py`.

## Summary
The model now yields quantities and a budget: walls are joined at corners, tees and
crossings, `bimowl qto` gives net lengths, areas and volumes, and `bimowl cost` prices them
with a user-owned price book and exports CSV and XLSX. All of it is dependency-free; CI
reads the XLSX back with openpyxl and still validates the IFC with IfcOpenShell.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-2/01-wall-joins | b8b6648 | L/T/X joins by model order; no corner counted twice (house walls −0.8 %). |
| phase-2/02-takeoff | 2b244f3 | `bimowl-qto` and `bimowl qto`: per element, per type, per level, JSON. |
| phase-2/03-price-book-and-cost | 534e792 | Price book format, integer money, located diagnostics, sample book. |
| phase-2/04-budget-export | 30493e2 | Own CSV and XLSX writers; openpyxl totals match in CI. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 59 passed + ifc + xlsx oracles, CI green | 47 passed | green |
| tower-30: lines / elements / IFC time / qto time | 105 / 7,617 / 0.25 s / 0.12 s | 105 / 7,617 / 0.25 s / – | <150 / ~20,000 / <2 s |
| Wall/slab volume, IFC kernel vs model | 0.000 % | 0.000 % | < 0.5 % |
| tower-30 budget (sample prices) | TRY 307,417,653.20, 10 items | – | reproducible |

## New decisions
- D-027 wall joins; D-028 price book and integer money; D-029 own XLSX writer, openpyxl in CI.

## Risks and open questions
- Space areas are measured on grid lines (gross), not net of walls → decide in 05 or a
  later finishes step; floor-finish budgets read high until then.
- Real price data is the user's; official regional packs stay an owner decision (D-015).
- Element count gap (7,617 vs ~20,000) unchanged.

## Next
- phase-2/05-ifc-quantities (base quantities in IFC, 0.5 % check on all measures)
- phase-2/06-phase-3-plan
- Needed from the user: none
