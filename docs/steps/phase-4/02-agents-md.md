# Phase 4 / 02 — AGENTS.md and system prompt

**Goal:** An agent that has never seen bimowl writes a correct model from a brief after
reading one short file.

**To do**
- AGENTS.md at the repo root (tool-neutral): what bimowl is, the loop brief → model →
  `check` → `test` → `clash` → `cost`, file layout of a project, how to read diagnostics.
- docs/AGENT-PROMPT.md: system prompt plus a compact language card (every statement once,
  one line each, with the house example); its size in bytes and estimated tokens
  (bytes / 4, labelled as an estimate) printed by a script and kept under 2,500 tokens.
- A test that every statement form in the language card parses (copy the card's code
  lines into a model and run the resolver), so the card cannot go stale.

**Done when:** card test green; size script output in the handoff note; push.

**Out of scope:** Running a real agent (05); tool-specific config files.
