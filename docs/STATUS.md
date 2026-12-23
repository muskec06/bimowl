# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-11/07-phase-12-plan
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-23-phase-11-interim-2.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10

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
| 11 | Building services (room for them, main runs) | in progress |
| 12 | Productization | planned |

## Phase 11

| Step | Status | Commit |
| --- | --- | --- |
| [01-shafts](steps/phase-11/01-shafts.md) | done | c399c32 |
| [02-wet-rooms-and-plant](steps/phase-11/02-wet-rooms-and-plant.md) | done | c4d1c6b |
| [03a-runs](steps/phase-11/03a-runs.md) | done | 7628212 |
| [03b-routes](steps/phase-11/03b-routes.md) | done | dcc4d6f |
| [04a-ceiling-void](steps/phase-11/04a-ceiling-void.md) | done | fb43871 |
| [04b-wall-openings](steps/phase-11/04b-wall-openings.md) | done | d648758 |
| [05a-services-ifc](steps/phase-11/05a-services-ifc.md) | done | 3bc401b |
| [05c-members-that-fit](steps/phase-11/05c-members-that-fit.md) | done | 64b4c49 |
| [05b-services-drawings](steps/phase-11/05b-services-drawings.md) | done | b2d2b1b |
| [06-services-eval](steps/phase-11/06-services-eval.md) | done | 9d56af4 |
| [07-phase-12-plan](steps/phase-11/07-phase-12-plan.md) | pending | |

## Handoff notes (last 3)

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

### phase-11/05c-members-that-fit — done (64b4c49)
- What exists: bimowl-lint `fit` (W0536 to W0538), `Floors::open` in bimowl-geom (sees out past the walls) for the outside of walls over a terrace; savoye fixture on one slab, office outer wall 350 (wool 120) flush with its columns
- Next step will use: nothing new; 05b goes on with `plan()` in bimowl-draw
- Run: `bimowl check tests/fixtures/savoye`
- Decision: D-107 under 50 mm proud is a mistake, more is meant
- Open: cladding cannot pass in front of columns (thermal bridge in office); no rule for slender walls; no foundations; W0538 looks at straight beams and upright columns

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
