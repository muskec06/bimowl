# Phase 4 / 03 — Element lookup and targeted edits

**Goal:** An agent finds where an element comes from and changes it in one small edit,
instead of reading whole files.

**To do**
- `bimowl show <model> <id|glob>`: element id, kind, type, level, source `file:line:col`
  (resolver origins), its template/override, and its takeoff row; at most 20 matches plus
  a count. Same as an MCP tool.
- `bimowl where <model> <file:line>`: which elements a source line makes (count per level
  and the first ids), so an agent sees the effect of editing a template line.
- MCP tools `show` and `where`; optional `edit` tool that replaces one exact line in a model
  file inside the root and returns `check` output in the same call (one round trip).
- Golden tests on the tower: a typical-floor line makes 29 × N elements; `show` of a tower
  column names its template line.

**Done when:** goldens pass, tools listed in AGENTS.md; push.

**Out of scope:** Formatting/rewriting whole files, refactoring commands.
