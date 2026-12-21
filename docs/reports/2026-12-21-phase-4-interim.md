# bimowl progress report — 2026-12-21 — phase 4 interim

At most 40 lines. Raw data: `python3 scripts/progress.py`.

## Summary
Agents can now drive bimowl without a shell: `bimowl mcp` serves every command as an MCP
tool, AGENTS.md and a tested prompt card teach the language in ~1,280 estimated tokens, and
`show`/`where`/`edit` let an agent change one line and see the check in one call. An offline
eval harness replays recorded sessions on five tasks; so far only hand-written reference
runs exist, so the numbers measure the tasks and tools, not an agent.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-4/01-mcp-server | 6cac0a5 | stdio JSON-RPC MCP server with own JSON, paths kept in the root. |
| phase-4/02-agents-md | b54acd2 | AGENTS.md and docs/AGENT-PROMPT.md with a language card tested clean. |
| phase-4/03-agent-edits | dbace3b | `show`, `where`, `edit` commands and MCP tools. |
| phase-4/04-eval-harness | (this push) | evals/ tasks and runs, scripts/eval.py, README table from the script. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 77 passed + ifc, xlsx, ids oracles; eval 5/5 | 67 passed | green |
| tower-30: lines / elements / IFC time | 113 / 7,760 / 0.17 s | 113 / 7,760 / 0.17 s | <150 / ~20,000 / <2 s |
| Prompt size (AGENT-PROMPT.md) | 5,116 bytes, ~1,279 tokens (est.) | – | < 2,500 |
| Agent eval: tokens per task / success | reference runs only: 4–6 calls, ~1,450–1,870 tokens (est.), 5/5 | – | live runs, from a script |

## New decisions
- D-035: MCP server spawns the bimowl binary per tool call; protocol 2025-06-18.
- D-036: AGENTS.md for users of bimowl, prompt card is a tested model, bytes/4 estimate.
- D-037: `edit` replaces a line only if it still reads the given text (E0901–E0903).
- D-038: evals as replayed recordings; README table from scripts/eval.py.

## Risks and open questions
- Tokens are estimates and live evals need a paid external API → owner decides before 4/05.

## Next
- phase-4/05-live-eval: needs the owner's choice of agent/API, budget and key location.
- phase-4/06-phase-5-plan (drawings).
- Needed from the user: the 4/05 decision above.
