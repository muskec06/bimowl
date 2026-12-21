# Phase 4 / 01 — MCP server

**Goal:** An agent drives bimowl through the Model Context Protocol (stdio) with the same
short, located output the CLI prints, without a shell.

**To do**
- New crate `bimowl-mcp` (binary entry `bimowl mcp`): JSON-RPC 2.0 over stdio, MCP
  `initialize`, `tools/list`, `tools/call`; own minimal JSON reader/writer (no dependency,
  D-003); protocol version pinned and written in DECISIONS.
- Tools (one per command, summaries by default, `json` flag where the CLI has `--json`):
  `check`, `test`, `clash`, `qto`, `cost`, `stats`, `build` (writes files, returns paths and
  counts), `preview` (writes SVG, returns path and size; an image content item when small).
- Paths are relative to a project root given at start (`bimowl mcp --root <dir>`); paths
  outside it are refused with a located error.
- Tests: scripted stdio session (initialize → list → call each tool on examples/house) as a
  golden transcript under tests/golden/mcp/; malformed JSON and unknown tool give JSON-RPC
  errors, never a panic.

**Done when:** golden session passes; `bimowl mcp` documented in README; push.

**Out of scope:** Editing tools (03), HTTP/SSE transport, authentication.
