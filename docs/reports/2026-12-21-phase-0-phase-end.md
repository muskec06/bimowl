# bimowl progress report — 2026-12-21 — Phase 0 phase end

At most 40 lines. Raw data: `python3 scripts/progress.py`.

## Summary
Phase 0 (foundation) is done: an agent can write a multi-storey building in a short text
file, `bimowl check` resolves it with located diagnostics, and `bimowl stats` measures it.
Phase 1 (IFC and 3D) is planned in six steps; no external dependency is needed until CI.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 05-phase-1-plan | see STATUS | Phase 1 steps 01–06, number-format and crate decisions. |
(01–04: see docs/reports/2026-12-21-phase-0-interim.md.)

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 31 passed, check and CI green | 31 | green |
| tower-30: source lines / elements / resolve time | 105 / 7,617 / ~21 ms release | same | <150 / ~20,000 / <2 s |
| Fresh-agent test: check runs to clean | 4 | 4 | few |

## Phase 0 against PROJECT.md §5
- Model core, language v0, resolver, `bimowl check`, three example buildings: done.
- Extra: `bimowl stats`, README numbers from a script, first fresh-agent test.

## New decisions
- D-023: output number format for byte-identical files. D-024: phase 1 crates.

## Risks and open questions
- Element count gap to §7 (7,617 vs ~20,000) → facade elements in phases 7/8.
- One template per level makes floor variants verbose → reconsider in phase 4 (agent evals).
- No wall joins or overlap checks yet → geometry note in phase-1/01, lint in phase 3.

## Next
- phase-1/01-geometry, 02-step-writer, 03-ifc-elements, 04-glb-and-preview.
- Needed from the user: none.
