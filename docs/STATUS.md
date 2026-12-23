# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-12/01-rooms-with-doors
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-23-phase-11-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11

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
| 12 | Productization | in progress |

## Phase 12

| Step | Status | Commit |
| --- | --- | --- |
| [01-rooms-with-doors](steps/phase-12/01-rooms-with-doors.md) | pending | |
| [02a-mood-light](steps/phase-12/02a-mood-light.md) | pending | |
| [02c-furniture](steps/phase-12/02c-furniture.md) | pending | |
| [02d-use-checks](steps/phase-12/02d-use-checks.md) | pending | |
| [02e-coloured-plans](steps/phase-12/02e-coloured-plans.md) | pending | |
| [02f-room-sets](steps/phase-12/02f-room-sets.md) | pending | |
| [02g-interior-pictures](steps/phase-12/02g-interior-pictures.md) | pending | |
| [02h-styles](steps/phase-12/02h-styles.md) | pending | |
| [02i-own-catalogue](steps/phase-12/02i-own-catalogue.md) | pending | |
| [02j-ai-finish](steps/phase-12/02j-ai-finish.md) | pending | |
| [02k-interiors-eval](steps/phase-12/02k-interiors-eval.md) | pending | |
| [02b-mood-surroundings](steps/phase-12/02b-mood-surroundings.md) | pending | |
| [03a-wasm](steps/phase-12/03a-wasm.md) | pending | |
| [03b-viewer](steps/phase-12/03b-viewer.md) | pending | |
| [03c-playground](steps/phase-12/03c-playground.md) | pending | |
| [04-gallery](steps/phase-12/04-gallery.md) | pending | |
| [05-docs-site](steps/phase-12/05-docs-site.md) | pending | |
| [06-release](steps/phase-12/06-release.md) | pending | |
| [07-packs](steps/phase-12/07-packs.md) | pending | |
| [08-phase-end](steps/phase-12/08-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-11/07-phase-12-plan — done (fe6af2d)
- What exists: docs/steps/phase-12/01 to 08 (twelve steps), docs/reports/2026-12-23-phase-11-phase-end.md, README status up to date and office in its table
- Next step will use: `lints` in the CLI, bimowl-lint, `bimowl_core` rooms and doors; recorded runs in evals/runs to measure false alarms
- Run: `python3 scripts/progress.py`
- Decision: D-111 order of phase 12
- Open: ten library crates compile for wasm32-unknown-unknown unchanged (tried, not in CI)

### phase-11/06-services-eval — done (9d56af4)
- What exists: docs/FORMS.md and `bimowl forms <topic>` (services, site; also MCP); eval task office-services with a reference and 4 live runs; routes: a branch beside a column, shaft lanes per side (`leaves`, `Place::sides`); `check`/`clash` print a clash of a template once `(×N)` and name the `gap` that clears two runs; office with a plant room and runs on L01
- Next step will use: findings below; `python3 scripts/eval.py office-services --verbose`
- Run: `bimowl forms services`
- Decision: D-109 topics outside the card, D-110 branches beside columns
- Finding: agents can plan services: Haiku 2 of 2, Sonnet 1 of 2 (the other needed 28 calls, 25 allowed; its model is sound). Most calls went on runs that cross; the `gap` hint came after these runs and is not measured yet. No case for more depth (sizing, devices) so far
- Open: a room without a door is not reported (one passing run shut its plant room and stores); a `through` room that holds the shaft can lead a run along the shaft wall

### phase-11/05b-services-drawings — done (b2d2b1b)
- What exists: bimowl-draw `services(p, g, level)` and `has_runs`, layer A-BGND, `draw --level L --services` (also in `--all` and the MCP tool); bimowl-geom `Item.tubes` (`Tube` with a mitre), bimowl-glb `Solid.laid` (a prism on its side); medium words are built-in looks
- Next step will use: `services` command, `draw --services`, evals/tasks format, docs/AGENT-PROMPT.md (full: trim first)
- Run: `bimowl draw examples/office --level L00 --services`
- Decision: D-108 services on a sheet of their own, colour by medium
- Open: holes in walls are not marked on the sheet; round runs of an imported IFC show as boxes; bends of rectangular ducts are square corners; tees of round ducts are not cut to each other

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
