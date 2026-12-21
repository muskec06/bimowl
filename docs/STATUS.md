# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-4/06-phase-5-plan
**Report counter:** 1 completed step (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-4-interim.md
**Completed phases:** 0, 1, 2, 3

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | in progress |
| 5 | Drawings (SVG, DXF) | planned |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 4

| Step | Status | Commit |
| --- | --- | --- |
| [01-mcp-server](steps/phase-4/01-mcp-server.md) | done | 6cac0a5 |
| [02-agents-md](steps/phase-4/02-agents-md.md) | done | b54acd2 |
| [03-agent-edits](steps/phase-4/03-agent-edits.md) | done | dbace3b |
| [04-eval-harness](steps/phase-4/04-eval-harness.md) | done | b15495e |
| [05-live-eval](steps/phase-4/05-live-eval.md) | done | 0e716eb |
| [06-phase-5-plan](steps/phase-4/06-phase-5-plan.md) | pending | |

## Handoff notes (last 3)

### phase-4/05-live-eval — done (0e716eb)
- What exists: scripts/eval-live.py (`prepare`, `shim` = `./bw`, `finish`); eval.py replays
  `argv` calls and `read_file`, sums `total_tokens`; evals/runs/*/{haiku-1,sonnet-1}.jsonl;
  README table per task and agent. Haiku 5/5, Sonnet 5/5, median 7–8 `./bw` calls.
- Next step will use: README eval numbers and D-039 for the phase-4 report.
- Run: `python3 scripts/eval.py --readme-check`
- Decision: D-039 (owner: subagents, no paid API now; API later if needed). max_calls 15.
- Open: one run per task/agent; subagent token totals are mostly fixed overhead (~64k).

### phase-4/04-eval-harness — done (b15495e)
- What exists: evals/tasks/{house-new,house-clash,tower-storeys,tower-columns,
  residential-budget} (task.md, brief.req, task.json), evals/runs/*/reference.jsonl,
  scripts/eval.py (`replay`, `Mcp`, `write_file`, `table`), docs/EVALS.md, README eval table.
- Next step will use: run format in docs/EVALS.md (add `usage` records), `eval.py` scoring.
- Run: `python3 scripts/eval.py --verbose tower-columns` (needs a release build)
- Decision: D-038. Interim report written. Open: 4/05 needs the owner's API/budget decision.

### phase-4/03-agent-edits — done (dbace3b)
- What exists: CLI `show`, `where`, `edit` (main.rs: `show`, `where_line`, `edit`, `block_of`);
  MCP tools show/where/edit (string args accept integers); goldens tests/golden/lookup/
  tower.out, MCP session ids 16–18; cli.rs edit test on a temp copy.
- Next step will use: MCP tool names/args for recorded runs; `bimowl test` exit code as the
  pass condition; `edit` as the main write tool in reference runs.
- Run: `cargo run -q -p bimowl-cli -- where examples/tower-30 main.bimowl:29`
- Decision: D-037. Open: `show` names the template line even when an override replaced the type.

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
