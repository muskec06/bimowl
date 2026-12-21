# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-4/02-agents-md
**Report counter:** 1 completed step (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-3-phase-end.md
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
| [02-agents-md](steps/phase-4/02-agents-md.md) | pending | |
| [03-agent-edits](steps/phase-4/03-agent-edits.md) | pending | |
| [04-eval-harness](steps/phase-4/04-eval-harness.md) | pending | |
| [05-live-eval](steps/phase-4/05-live-eval.md) | pending (asks the user first) | |
| [06-phase-5-plan](steps/phase-4/06-phase-5-plan.md) | pending | |

## Handoff notes (last 3)

### phase-4/01-mcp-server — done (6cac0a5)
- What exists: crate `bimowl-mcp` (`handle(line, &Runner) -> Option<String>`, `serve`,
  `json::{Json, parse}`, `TOOLS` table → CLI args, root check `inside_root`); `bimowl mcp
  [--root dir]` runs itself as a child per call; CLI `write_out` now creates parent dirs.
- Next step will use: tool names/args in `TOOLS` (lib.rs) for AGENTS.md; add tools by adding
  a `Tool` entry (03: show/where/edit).
- Run: `cargo test -q -p bimowl-cli --test mcp` (golden tests/golden/mcp/session.{in,out})
- Decision: D-035. Open: symlinks inside the root are followed (not checked).

### phase-3/06-phase-4-plan — done (ca15280)
- What exists: docs/steps/phase-4/01–06 (MCP server, AGENTS.md + prompt card, show/where/
  edit tools, offline eval harness, live eval, phase-5 plan); phase-3 phase-end report.
- Next step will use: CLI command functions in bimowl-cli (move shared code to a lib if the
  MCP crate needs it), `Loaded.origins`, golden-test style of tests/golden/.
- Run: `cat docs/steps/phase-4/01-mcp-server.md`
- Open: phase-4/05 needs the user's API/budget decision before it starts.

### phase-3/05-ids — done (2d26c8c)
- What exists: scripts/ids-check.py (builds each example, IfcTester validates, one line per
  spec; `--expect-fail`); tests/fixtures/ids/meets.ids (storeys named, walls typed via
  IfcWallType STANDARD, Qto Length/NetVolume, slab NetArea) and fails.ids (FireRating, names);
  CI job ifc-validate and check.sh run both.
- Native `bimowl ids` would need: own XML tokenizer (no deps), facets entity/attribute/
  property(+Qto)/classification with simpleValue and xs:pattern, type inheritance of
  PredefinedType, the same applicability/requirement result per spec.
- Run: `python3 scripts/ids-check.py tests/fixtures/ids/meets.ids examples/*/` · Decision: D-034.

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
