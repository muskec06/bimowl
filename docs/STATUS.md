# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-10/01cb-parking-bays
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-10-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9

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
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | in progress |
| 11 | Productization | planned |

## Phase 10

| Step | Status | Commit |
| --- | --- | --- |
| [00-autocad-opens-dxf](steps/phase-10/00-autocad-opens-dxf.md) | done | a6d756c |
| [00b-plan-labels](steps/phase-10/00b-plan-labels.md) | done | f734250 |
| [01-one-verdict](steps/phase-10/01-one-verdict.md) | done | e1158fb |
| [01b-transfer-beams](steps/phase-10/01b-transfer-beams.md) | done | 6c2b614 |
| [01ca-ramp](steps/phase-10/01ca-ramp.md) | done | PENDING01CA |
| [01cb-parking-bays](steps/phase-10/01cb-parking-bays.md) | pending | |
| [01d-podium-example](steps/phase-10/01d-podium-example.md) | pending | |
| [02-renderer-export](steps/phase-10/02-renderer-export.md) | pending | |
| [03-dwg-converter](steps/phase-10/03-dwg-converter.md) | pending | |
| [04-autolisp](steps/phase-10/04-autolisp.md) | pending | |
| [05-revit-bridge](steps/phase-10/05-revit-bridge.md) | pending | |
| [06-phase-11-plan](steps/phase-10/06-phase-11-plan.md) | pending | |

## Handoff notes (last 3)

### phase-10/01ca-ramp — done (PENDING01CA)
- What exists: `Kind::Ramp`, `Ramp` (model/element.rs); crates/bimowl-geom/src/slope.rs (`Slope`, `Item::slope`); `Solid::lean` (bimowl-glb); `headroom`, W0520, W0521 (bimowl-lint); tests/fixtures/ramp in check.sh and CI
- Next step will use: `ElementData::Space` and `region` as models for a row of bays, `Kind::ALL`, bimowl-brief subjects, `annotate` in bimowl-draw
- Run: `cargo run -q -p bimowl-cli -- check tests/fixtures/ramp`
- Decision: D-081; 01c split into 01ca and 01cb
- Open: no "down" mark on the upper plan; walls and columns seen through a ramp in section are not hidden; not opened in Revit or AutoCAD yet

### phase-10/01b-transfer-beams — done (6c2b614)
- What exists: crates/bimowl-structure/src/transfer.rs (`Beams::follow`, `moments`, `OnBeam`), `take_down_on`, `TakeDown::on_beams`; `Rule::measure`, `rule_measures`; clash rule for a column on a beam's line
- Next step will use: `Stair` in crates/bimowl-core/src/model/element.rs, lang/parser.rs and resolve/elements.rs, bimowl-geom, bimowl-draw `ups`, bimowl-ifc stairs, `region`
- Run: `cargo test -q -p bimowl-structure`
- Decision: D-080
- Open: shear and the floor on a transfer beam are not looked at; live agents have not used one yet (01d)

### phase-10/01-one-verdict — done (e1158fb)
- What exists: `Finish::of`, `Finish::verdict`, `clash_lines`, `lints` in crates/bimowl-cli/src/main.rs; `--final` in CLI, MCP and `--json` (`done`, `left`); live runs haiku-3 (12 calls) and sonnet-3 (9 calls), both pass
- Next step will use: crates/bimowl-glb, crates/bimowl-render, docs/PROJECT.md renderer part
- Run: `bimowl test examples/tower-30 --final`; `python3 scripts/eval.py office-frame`
- Decision: D-079; rust-version is now 1.88 (the code already needed it)
- Open: one run per model shows the direction, not a rate; office-frame live runs now pass 3 of 6

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
