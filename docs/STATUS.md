# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-12/02d-use-checks
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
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
| [01-rooms-with-doors](steps/phase-12/01-rooms-with-doors.md) | done | be0cae9 |
| [02a-mood-light](steps/phase-12/02a-mood-light.md) | done | 8d70c8b |
| [02c-furniture](steps/phase-12/02c-furniture.md) | done | HASHPENDING |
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

### phase-12/02c-furniture — done (HASHPENDING)
- What exists: `furnish <room>: <piece> <place>` and `type piece` (core resolve/furnish.rs, `Piece`, `PiecePlace`, `PIECES`); bimowl-geom furniture.rs; plan layers A-FURN and P-FIXT; IFC furniture and sanitary terminals; count and price; `bimowl forms furniture`; tests/fixtures/flat
- Next step will use: `furniture::frames(p, items)` gives every piece its `Frame{back,front,width,depth}` or the reason it has none; `furniture::clear(items, space)` is the room between its walls
- Run: `bimowl draw tests/fixtures/flat --level L00 -o plan.svg`
- Decision: D-116 (relation in the model, place in geometry, own shapes from sizes)
- Open: pieces may overlap each other, columns or door swings unseen until 02d; IFC import leaves furniture out; the examples have none until 02f

### phase-12/02a-mood-light — done (8d70c8b)
- What exists: `Mood` in core shot.rs, `mood day|dusk|overcast` on a `shot`; assets/skies.txt (2 skies); bimowl-render `lamps::lamps(p, g)`, `light(mood, inside)`; render.py `edge`, `rained`, `hang`, photographed sky; examples podium-tower and house have a shot `evening`
- Next step will use: `lamps::Lamp{at,small,warm}` hangs in every room; job.json `lamps`, `edges`, `skies`; a room is a space up to 60 m2
- Run: `bimowl assets fetch && bimowl render examples/podium-tower --shot evening --draft`
- Decision: D-115 (skies from Poly Haven, lamps only in the picture, no random seed)
- Open: puddles only within 35 m of the camera (farther they look like a sea); all lamps are plain squares or bars until 02f; the ground is empty until 02b

### phase-12/01-rooms-with-doors — done (be0cae9)
- What exists: crates/bimowl-lint/src/access.rs (`access`, W0539, raster walk per level); doors in residential-6, tower-30, the start of the residential evals, docs/AGENT-PROMPT.md and docs/FORMS.md; 38 of 48 recorded runs pass as before
- Next step will use: bimowl-render render.py and `shot` lines; nothing of this step
- Run: `cargo test -q -p bimowl-lint rooms_can_be_entered`
- Decision: D-114; interiors D-112, D-113 (planned between steps)
- Finding: every finding looked at was real, no false alarm; the prompt card itself had shown rooms without doors
- Open: residential-6 has columns in the middle of its corridor and no landing in its core (now in 02d); fixture guggenheim keeps one shut room; whether a stair core itself can be left is judged only through the rooms

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
