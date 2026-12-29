# bimowl progress report — 2026-12-29 — phase 25 phase end

## Summary
Phase 25 is done but for pipes in renders, which need Blender (now 26/04): pipes have riser diagrams, stacks with vents, a 3D view, and a plan of the works.
The live runs did not get shorter. `house-pipes` took longer than a phase ago (Opus 34 calls until clean, 28 before; Sonnet 48, 17 before): the hints ask for ceilings the clear height does not allow.
The worst finding is a wrong price: works that give a room a ceiling also charge the screed of its floor, which stands.

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04a pipes in pictures | 6c3c0fb | `--services` for preview and GLB, `Pipes` on the page and in the gallery |
| 05a finishes from an IFC | 6c3c0fb | floors, walls, ceilings and skirtings of rooms come back |
| 05b pipes of works | 6c3c0fb | what stands grey, what goes dashed, what is new red |
| 06 phase end | 2720d20 | four live runs, plan of phase 26 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 69/144 runs pass on 28 tasks; none of four of this phase stays within 25 calls |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 623 passed | 608 (phase 24) | green |
| house-pipes: clean after | Opus 34, Sonnet 48 calls | 28, 17 | 25 calls in all |
| refit-pipes: clean after | Opus 33, Sonnet 48 calls | new | 25 calls in all |

## New decisions
- D-232 how stacks are sized and where they go; D-233 what phase 26 is

## Risks and open questions
- One run for each figure: a direction, no average. Prices of works with new finishes are too high until 26/01b.

## Next
- Phase 26: 01a to 01c what the runs met, 02 pipes of works in 3D, 03 beams, 04 renders, 05 rooms under a roof
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 26 if wanted
