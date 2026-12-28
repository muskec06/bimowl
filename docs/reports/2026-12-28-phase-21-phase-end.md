# bimowl progress report — 2026-12-28 — phase 21 phase end

## Summary
Phase 21 is done: agents need fewer looks, plans read better, `check` holds walls, roofs and floors against the U-values recommended for a
climate zone, and the plot is in the IFC. The live runs found what tests could not: the line for the conductivity of a brick was in no text an
agent reads, and one run spent 30 trials on it. With that mended the same model was right after 15 calls instead of 119.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04b heat limits | d9592a5 | `rule heat …`, `site climate`, the values of TS 825:2024 in `rules tr`, W0578, U-values in IFC and lists |
| 05 ground in the IFC | 87d3943 | ground, streets, paving and pools written and read back; doors carry material and look |
| 06 phase end | HASH2106 | task `warm-new`, six live runs, `forms heat`, walls between upper rooms no longer count as roof |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | holds: flats-40, 20,243 elements, 1.6 s beside other work |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 65/125 runs pass on 25 tasks |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 523 passed | 508 (phase 20) | green |
| storey-new: clean for good after | Opus 16, Sonnet 12 calls, both pass | 27, 15 | fewer |
| warm-new: clean for good after | Opus 28, Sonnet 15 (passes) | 27, 119 before `forms heat` | 25 calls in all |

## New decisions
- D-207 usual conductivities, D-208 what of the plot is in the IFC, D-209 what phase 22 is

## Risks and open questions
- One run for each figure: a direction, no average; Opus still redraws its own plans, which costs calls and not faults
- `rules tr` holds the stair inside a home to the limits of shared stairs → phase-22/01; TS 825:2024 itself was not read → owner

## Next
- Phase 22: 01 what the runs met, 02 looks from an IFC, 03 water off the roof, 04 dormers, 05 heat by room
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 22 if wanted
