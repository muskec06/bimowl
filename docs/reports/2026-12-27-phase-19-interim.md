# bimowl progress report — 2026-12-27 — phase-19 interim

## Summary
Four steps of phase 19 are done: checks for doors and floors one can fall from, doors that stand where the line says, steps and
drives from terraces, and terraces in the price and the IFC. The most important finding: `at` of a door counted from the wrong end
on some walls in our own examples, and nobody had noticed, because no check looked at it.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 a way to every door | c1337eb | Doors over a hole, open edges of floors and a plot with no way to the door are found (W0571 to W0573) |
| 02 doors as one means them | ad7bea2 | `at` counts from the axis named first, `hinge west`, IFC says how each door swings |
| 03a the way down to the garden | afa4c93 | `steps east`, `drive north to street`: risers and slope counted from the ground |
| 03b terraces in price and IFC | with this report | Walls, guards, steps and earth have their own lines in the budget and stand on the plot in the IFC |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 460 passed | 450 | green |
| tower-30: source lines / elements / check | 149 / 6,030 / 0.57 s | the same model | <2 s |
| Agent eval: recorded runs that pass | 61 of 108, 22 tasks | — | — |
| Terraces of `slope`: qto, spreadsheet, IFC read back | 27 parts, all the same | — | equal |
| Volume of their walls by IfcOpenShell | within 0.5 % of the takeoff | — | 0.5 % |

## New decisions
- D-188: falls and ways are checked by geometry, with our own guesses for the limits
- D-189: `at` with `between` counts from the axis named first
- D-190: steps and drives are words on the line of their terrace
- D-191: terraces are quantities of the plot, not of the building

## Risks and open questions
- Terraces in the IFC are not tried in Revit → owner, with tests/fixtures/slope
- Whether a wall that holds earth is strong enough is not said (D-009)
- German words of the sheets not read by a German speaker → owner

## Next
- 04 the walls of a room, 05 works all round, 06 large models on the page, 07 phase end
- Needed from the user: none for these steps; still open are the trials in AutoCAD and Revit and docs/RELEASE.md
