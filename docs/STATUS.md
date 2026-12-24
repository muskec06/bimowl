# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-13/01-stairs-with-landings
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-24-phase-12-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | done |
| 5 | Drawings (SVG, DXF) | done |
| 6 | IFC in (own reader) | done |
| 7 | Constraints and options | done |
| 8 | Visualization (photoreal stills and video) | done |
| 9 | Structure | done |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | done |
| 11 | Building services (room for them, main runs) | done |
| 12 | Productization | done |
| 13 | Real buildings (stairs, ways out, angles, half storeys, foundations) | in progress |

## Phase 13

| Step | Status | Commit |
| --- | --- | --- |
| [01-stairs-with-landings](steps/phase-13/01-stairs-with-landings.md) | pending | |
| [02-examples-by-the-rules](steps/phase-13/02-examples-by-the-rules.md) | pending | |
| [03-ways-out](steps/phase-13/03-ways-out.md) | pending | |
| [04-turned-grid](steps/phase-13/04-turned-grid.md) | pending | |
| [05-split-levels](steps/phase-13/05-split-levels.md) | pending | |
| [06-foundations](steps/phase-13/06-foundations.md) | pending | |
| [07-phase-end](steps/phase-13/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-12/08-phase-end — done (48766ea)
- What exists: phase report docs/reports/2026-12-24-phase-12-phase-end.md, steps of phase 13 in docs/steps/phase-13/
- Checked: PROJECT.md §7: four of five hold (21,514 elements to IFC in 0.30 s); the fifth waits for a trial in Revit
- Next step will use: `Stair` in crates/bimowl-core/src/model/element.rs, its solids in crates/bimowl-geom/src/lib.rs
- Run: `python3 scripts/eval.py`
- Decision: D-137 (order of phase 13; the owner may change it)
- Open: docs/RELEASE.md (owner); AutoCAD and Revit trials (owner)

### phase-12/07-packs — done (a86ae04)
- What exists: `rules tr` (assets/rules/tr.bimowl, `Pack` in crates/bimowl-core/src/model/pack.rs, `limits` in crates/bimowl-core/src/resolve/mod.rs), new `rule` lines for rooms, doors, stairs, railings, ramps, bays and `by "…"` on any rule, W0547 (crates/bimowl-lint/src/limits.rs), `bimowl rules tr`
- docs/RULES.md: each limit with article, sentence and date; what is not judged; what the pack says about residential-6 (written by a test)
- Next step will use: docs/PROJECT.md §5 and §7, docs/RELEASE.md (questions), scripts/eval.py
- Run: `cargo test -p bimowl-lint && bimowl rules tr`
- Decision: D-136
- Found: the stairs of all seven examples that have any miss the limits (five far too steep): a stair with a landing cannot be written
- Open: licence of the official price books (owner); no Turkish estimating program has read our CSV or XLSX

### phase-12/06-release — done (58121d7)
- What exists: scripts/package.sh + .github/workflows/binaries.yml (Linux static, macOS universal, Windows; each tries every example, then the outputs of all three are compared byte by byte), CHANGELOG.md (what 0.1 promises), docs/THIRD-PARTY.md, docs/RELEASE.md (questions to the owner and how to release), README for a newcomer; version 0.1.0
- `bimowl --version` names the commit in a package; the eval table lives in docs/EVALS.md, README has its sums; the picture on top of README is `gallery/readme-podium-tower-evening.webp` of the site
- Next step will use: `rule` lines (docs/LANGUAGE.md, Diagnostics), `import`
- Run: `bash scripts/package.sh`
- Decision: D-135
- Open: every question in docs/RELEASE.md is with the owner; nothing is published

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
