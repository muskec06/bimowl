# bimowl progress report — 2027-01-01 — phase 40 phase end

## Summary
Phase 40 is done: air that is brought in. A unit placed in the plant room and a line `demand office air 36 per person` are enough; bimowl finds the ducts there and back, sizes them, draws them and says what the fans press and what the air takes of heating.
In the office of `office-climate` that air took **8.9 kW beside 11.7 kW for the rooms**: a boiler sized without it was too small, and nothing had said so.
Both models that tried it first named the same hole (no way back for the air whose heat is got back). It was filled and both tried again.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 what the air takes | def1572 | W of brought air in `heat --rooms`, `--cool`, `--pipes`, in the boiler and in W0618 |
| 02 a unit that gets heat back | fa40f9f | `shape air-unit … air 1200 recovers 75 percent`, in plan, 3D and IFC; W0624 where it moves too little |
| 03 ways of supply | 8f8785b | ducts from the unit or the roof to each room with a demand |
| 04 sheets, IFC, quantities | a533e87 | layers, riser diagram, `qto`, IfcOpenShell finds no error |
| 05 what the fan must press | 4aebf34 | Pa and W of each fan; one way reckoned by hand |
| 05b the way back | a4ed91e | return from the halls, ducts side by side, `forms air` |
| 06 phase end | 76f269f | the runs below |

## The live task `office-air` (calls, first → second run; 15 allowed)
| Model | Calls | Right |
| --- | --- | --- |
| Opus | 20 → 10 | model right both times; the first was over the limit |
| Sonnet | 13 → 9 | passed both |

One run each: a direction, no statistics.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 831 passed | 825 | green |

## Decisions, risks
- D-312 to D-315; assumed and said: 40 Pa a grille, 20 Pa at the roof, half of a fan's power reaches the air
- Not reckoned: filters and exchanger of the unit, noise, fire dampers, balancing, its intake and outlet, brought air in `heat --year`

## Next
- Phase 41, cars that reach their bays: bays are counted, nothing says whether a car gets there. Chosen by the agent (D-315).
- Needed from the user: what docs/NEEDED.md lists
