# bimowl progress report — 2026-12-21 — Phase 4 phase end

At most 40 lines. Raw data: `python3 scripts/progress.py`.

## Summary
Phase 4 (agent tooling) is done. Agents drive bimowl through MCP or a shell, learn it from
AGENTS.md and a ~1,280-token prompt card, and edit one line at a time with `show`/`where`/
`edit`. First live evals: Claude Haiku and Sonnet (Claude Code subagents, no paid API) solved
all five tasks, 10/10 runs, in a median of 7–8 bimowl calls.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-4/05-live-eval | 0e716eb | eval-live.py `./bw` shim records live runs; Haiku and Sonnet 5/5 each. |
| phase-4/06-phase-5-plan | (this push) | Phase 5 step files: plan cut, SVG, dimensions, DXF, sections. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 77 passed + ifc, xlsx, ids oracles; eval 15/15 | 77 passed; eval 5/5 | green |
| tower-30: lines / elements / IFC time | 113 / 7,760 / 0.17 s | 113 / 7,760 / 0.17 s | <150 / ~20,000 / <2 s |
| Agent eval: success | Haiku 5/5, Sonnet 5/5 (1 run each) | reference only | reported from a script |
| Agent eval: calls / tokens per task | median 7 / 68,084 (Haiku), 8 / 65,771 (Sonnet) | – | bounded (max 15 calls) |

## Phase 4 against PROJECT.md §5 and §7
- §5 phase 4 (MCP server, AGENTS.md, system prompt, evals with tokens and success): done.
- §7 agent eval: a reference brief reaches passing checks in a bounded number of tool calls
  (≤ 12 in every live run), tokens per task in README from scripts/eval.py: met.
- Token totals are the subagent totals reported by Claude Code; ~64k of each is the
  subagent's own fixed overhead, so they overstate what the bimowl prompt costs.

## New decisions
- D-039: live evals as Claude Code subagents through the recorded `./bw` shim; no paid API.

## Risks and open questions
- One small run per task/agent; paid-API runs (exact tokens) wait for the owner → later.

## Next
- phase-5/01-plan-cut, 02-plan-svg, 03-dimensions, 04-dxf (ezdxf as CI oracle).
- Needed from the user: none.
