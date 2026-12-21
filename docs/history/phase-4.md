# Phase 4 — history

Older handoff notes of phase 4, moved here from docs/STATUS.md.

### phase-4/01-mcp-server — done (6cac0a5)
- What exists: crate `bimowl-mcp` (`handle(line, &Runner) -> Option<String>`, `serve`,
  `json::{Json, parse}`, `TOOLS` table → CLI args, root check `inside_root`); `bimowl mcp
  [--root dir]` runs itself as a child per call; CLI `write_out` now creates parent dirs.
- Next step will use: tool names/args in `TOOLS` (lib.rs) for AGENTS.md; add tools by adding
  a `Tool` entry (03: show/where/edit).
- Run: `cargo test -q -p bimowl-cli --test mcp` (golden tests/golden/mcp/session.{in,out})
- Decision: D-035. Open: symlinks inside the root are followed (not checked).

### phase-4/02-agents-md — done (b54acd2)
- What exists: AGENTS.md (layout, loop table tool↔command, output codes, rules of thumb);
  docs/AGENT-PROMPT.md (prompt + language card = one model + brief/price-book lines);
  scripts/prompt-size.py; crates/bimowl-cli/tests/agent_card.rs (card check/clash clean, budget).
- Sizes: AGENT-PROMPT.md 4,949 bytes ~1,237 tokens; AGENTS.md 2,365 bytes ~591 (bytes/4 est.).
- Next step will use: add `show`/`where`/`edit` to the AGENTS.md loop table and the prompt.
- Run: `python3 scripts/prompt-size.py` · Decision: D-036.

### phase-4/03-agent-edits — done (dbace3b)
- What exists: CLI `show`, `where`, `edit` (main.rs: `show`, `where_line`, `edit`, `block_of`);
  MCP tools show/where/edit (string args accept integers); goldens tests/golden/lookup/
  tower.out, MCP session ids 16–18; cli.rs edit test on a temp copy.
- Next step will use: MCP tool names/args for recorded runs; `bimowl test` exit code as the
  pass condition; `edit` as the main write tool in reference runs.
- Run: `cargo run -q -p bimowl-cli -- where examples/tower-30 main.bimowl:29`
- Decision: D-037. Open: `show` names the template line even when an override replaced the type.

### phase-4/04-eval-harness — done (b15495e)
- What exists: evals/tasks/{house-new,house-clash,tower-storeys,tower-columns,
  residential-budget} (task.md, brief.req, task.json), evals/runs/*/reference.jsonl,
  scripts/eval.py (`replay`, `Mcp`, `write_file`, `table`), docs/EVALS.md, README eval table.
- Next step will use: run format in docs/EVALS.md (add `usage` records), `eval.py` scoring.
- Run: `python3 scripts/eval.py --verbose tower-columns` (needs a release build)
- Decision: D-038. Interim report written. Open: 4/05 needs the owner's API/budget decision.

### phase-4/05-live-eval — done (0e716eb)
- What exists: scripts/eval-live.py (`prepare`, `shim` = `./bw`, `finish`); eval.py replays
  `argv` calls and `read_file`, sums `total_tokens`; evals/runs/*/{haiku-1,sonnet-1}.jsonl;
  README table per task and agent. Haiku 5/5, Sonnet 5/5, median 7–8 `./bw` calls.
- Next step will use: README eval numbers and D-039 for the phase-4 report.
- Run: `python3 scripts/eval.py --readme-check`
- Decision: D-039 (owner: subagents, no paid API now; API later if needed). max_calls 15.
- Open: one run per task/agent; subagent token totals are mostly fixed overhead (~64k).

## Phase 4 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-mcp-server](steps/phase-4/01-mcp-server.md) | done | 6cac0a5 |
| [02-agents-md](steps/phase-4/02-agents-md.md) | done | b54acd2 |
| [03-agent-edits](steps/phase-4/03-agent-edits.md) | done | dbace3b |
| [04-eval-harness](steps/phase-4/04-eval-harness.md) | done | b15495e |
| [05-live-eval](steps/phase-4/05-live-eval.md) | done | 0e716eb |
| [06-phase-5-plan](steps/phase-4/06-phase-5-plan.md) | done | b67e239 |

### phase-4/06-phase-5-plan — done (b67e239)
- What exists: docs/steps/phase-5/01–06 (plan cut, plan SVG, dimensions, DXF with ezdxf
  oracle, sections/elevations with a `section` statement, phase-6 plan); phase-4 report.
- Next step will use: `bimowl_geom::Geometry` prisms and `joins::spans`, qto rows for labels,
  the SVG style of bimowl-glb/src/svg.rs.
- Run: `cat docs/steps/phase-5/01-plan-cut.md`
