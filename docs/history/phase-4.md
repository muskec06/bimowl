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
