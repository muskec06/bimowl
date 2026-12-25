# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-14/03-loads-of-services
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-25-phase-13-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13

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
| 13 | Real buildings (stairs, ways out, angles, half storeys, foundations) | done |
| 14 | Whole buildings, fewer mistakes (round trips, foundations, loads of services, schedule) | in progress |

## Phase 14

| Step | Status | Commit |
| --- | --- | --- |
| [01-fewer-round-trips](steps/phase-14/01-fewer-round-trips.md) | done | c529cc8 |
| [02-foundations-in-the-examples](steps/phase-14/02-foundations-in-the-examples.md) | done | d8d0968 |
| [03-loads-of-services](steps/phase-14/03-loads-of-services.md) | pending | |
| [04-schedule](steps/phase-14/04-schedule.md) | pending | |
| [05-cladding-and-domes](steps/phase-14/05-cladding-and-domes.md) | pending | |
| [06-loose-ends](steps/phase-14/06-loose-ends.md) | pending | |
| [07-phase-end](steps/phase-14/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-14/02-foundations-in-the-examples — done (d8d0968)
- What exists: pads and strips under the beams of their level, none on a raft (`contains`, `wall_ends` in crates/bimowl-core/src/resolve/footings.rs), strips end at rafts; foundations in house, office, residential-6, school, courtyard, podium-tower, round-tower; `soil::bare` also knows the footings of a foreign IFC
- Next step will use: `people` lines, `bimowl_services::rooms`, runs
- Run: `target/debug/bimowl structure examples/round-tower`
- Decision: D-149
- Open: footings beside a cellar at their own depth, stepped slopes, punching (moved to 06)

### phase-14/01-fewer-round-trips — done (c529cc8)
- What exists: `edit` with many places in one call, all or none, lines counted as before the call, a line that moved ≤ 15 lines is found (`swaps`, `place` in crates/bimowl-cli/src/main.rs; `edits` in the MCP tool), `--final` ends it with `test --final`
- docs/AGENT-PROMPT.md: write whole → `test --final` → one `edit` for all it lists; scripts/ifc-validate.py takes three models at a time
- Runs `*-4`: office-frame 4 and 4 calls (19 to 21 before), office-interior 14 and 17 (36 to 90), flat-interior 14 and 21 (31 to 45); all six designs complete, two of Haiku fail by the name of one type
- Next step will use: `footing`, W0550 in crates/bimowl-structure/src/presize.rs, examples/*/main.bimowl
- Run: `python3 scripts/eval.py office-frame`
- Decision: D-148
- Open: a type of one's own that does not keep the word of its shape could be said by `check`

### phase-13/07-phase-end — done (4aaba29)
- What exists: evals/tasks/{core-stair,wing-new} with reference runs and live runs (Sonnet 2 of 2, Haiku 0 of 2: 41 and 31 calls); `bimowl forms wing`; docs/reports/2026-12-25-phase-13-phase-end.md
- scripts/wasm-check.mjs runs its models side by side (6 min → 2 min)
- Live runs need `cargo build --release` first: scripts/eval-live.py takes target/release/bimowl
- Next step will use: evals/runs/*/*.jsonl, scripts/eval-live.py, `check`, `test --final` in crates/bimowl-cli/src/main.rs
- Run: `python3 scripts/eval.py`
- Decision: D-147 (order of phase 14; the owner may change it)
- Open: docs/RELEASE.md (owner); AutoCAD and Revit trials (owner)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
