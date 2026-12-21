# bimowl progress report — 2026-12-21 — Phase 3 phase end

At most 40 lines. Raw data: `python3 scripts/progress.py`.

## Summary
Phase 3 (checks) is done. A model is now checked four ways: against the client brief
(`bimowl test`), by geometric lint inside `bimowl check`, for clashes (`bimowl clash`), and
its IFC against buildingSMART IDS files with IfcTester in CI. The checks found and fixed
real mistakes in our own examples; all three examples pass every check.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-3/05-ids | 2d26c8c | IfcTester (LGPL, out of process) checks example IFCs against two IDS fixtures. |
| phase-3/06-phase-4-plan | (this push) | Phase 4 step files: MCP, AGENTS.md, lookups/edits, eval harness, live eval. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 67 passed + ifc, xlsx, ids oracles | 67 passed + ifc, xlsx | green |
| tower-30: lines / elements / IFC time | 113 / 7,760 / 0.17 s (10.4 MB) | 105 / 7,617 / 0.30 s | <150 / ~20,000 / <2 s |
| tower-30 clash run (release, incl. load) | ~0.5 s, 0 clashes | ~0.5 s | <1 s |
| Agent eval: tokens per task / success rate | – (phase 4/04–05) | – | reported from a script |

## Phase 3 against PROJECT.md §5 and §7
- §5 phase 3 (brief-as-tests, lint, clash, IDS): all four delivered.
- §7: IFC time and source size met; element count 7,760 is below the "about 20,000" figure
  (a model-detail matter, unchanged since phase 0); quantities vs re-read IFC within 0.5 %
  checked in CI; opening in Revit is not testable here (D-007); agent eval is phase 4.

## New decisions
- D-034: IDS through IfcTester 0.9.0 in CI; fallback 0.8.5 or a native subset reader.

## Risks and open questions
- Live agent evals need a model API (cost/external service) → owner decides before phase-4/05.
- IfcTester pulls Flask/odfpy/bcf-client (CI only, out of process) → pinned; job is skippable.

## Next
- phase-4/01-mcp-server, 02-agents-md, 03-agent-edits, 04-eval-harness.
- Needed from the user: before phase-4/05, which agent/API and budget for live evals.
