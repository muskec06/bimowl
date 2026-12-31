# bimowl progress report — 2026-12-31 — phase 34 phase end

## Summary
Phase 34 is done: a building can be planned for fire. Types say minutes, rules ask for them by what lies between, compartments and ways out are found, two sheets show both, `rules tr` holds the limits in force, and JuPedSim and FDS get files.
Two agents made a block of flats safe; what they met was mended: walls that end under the slab counted as borders, and a hatch could not hold a fire.
Phase 35 (sound) is planned, with the numbers of the Turkish regulation on noise.

## Completed steps (since the second interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 07b hatches that hold | 2401b3d | a door type with a sill holds minutes and is no way for people; words of the fire sheet keep apart |
| 07c phase end | this push | report, history, phase 35 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again at that size (1.6 s in phase 21); `tower-30` with 6,152 elements takes 0.5 s |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md; `residential-safe`: one of two within 30 calls |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 752 passed | 727 (phase 33) | green |

## New decisions
- D-272 to D-279: see the interim reports; D-280: a hatch is a door type with `sill`

## Risks and open questions
- Not judged: smoke, sprinklers, seals round pipes and ducts, shafts that are no room. No file was run in FDS. No older live task was run again.
- Phase 35: table 3.5 of the regulation on noise (changed in 2018) and EN ISO 12354 have not been read.

## Next
- Phase 35: 01 decibels of a type, 02 from room to room, 03 steps and floors, 04 noisy beside quiet, 05 rules and a list
- Needed from the user: IES or LDT files of lamps; AutoCAD 2024, Revit and phone trials; answers to docs/RELEASE.md; the text of table 3.5 of 2018 or EN ISO 12354-1/-2, if at hand
