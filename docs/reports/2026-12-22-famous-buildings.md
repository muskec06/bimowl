# Famous buildings: what the language can and cannot say (2026-12-22)

Three known buildings, each written by one agent that had only docs/LANGUAGE.md and the program.
Dimensions are from memory and rounded: this tests the language, it does not document the buildings.
Two are kept in tests/fixtures (`savoye`, `guggenheim`). The third is 4,500 lines from a script
and is not kept, which is a result in itself.

| | Villa Savoye | 30 St Mary Axe | Guggenheim New York |
|---|---|---|---|
| Written by | claude sonnet (subagent) | claude sonnet (subagent) | claude opus (subagent) |
| `check` | 8 warnings | 42 warnings | 44 warnings |
| `clash`, not repaired | 0 | 526 | 151 |
| Said as it is | columns, overhang, curved glass, terrace | round floors, leaning columns, core | ramps round the void, tower, wing |
| With a trick | ribbon windows, ramp with a landing | two tints of glass, taper in steps | rings that widen, band of wall over glass |
| Not at all | sloping railing, spiral stair | curved skin, dome, double skin | leaning wall, wall along a ramp, dome |

## Facade and finishes: the same gap three times
- A wall has one material. Render, insulation, plaster, boards on studs and stone in front of a wall
  are only a colour: no quantity, cost or weight. The museum's thin stone comes out as solid stone.
- No ceilings, screeds or floor finishes, so no plaster, paint, board or tile areas.
- A curtain wall has one glass. Dark panes had to be 40 mm glass walls: 8,181 of 17,082 m2 of glass
  went missing from `glass_area`.
- What works: bars, spandrels, doors in glass, curved glass, looks inside and outside.

## Bugs found and fixed in 05c
- Windows in a curved wall did not show in GLB and preview (takeoff and IFC had them).
- A wall to a terrace, or with no floor on either side, did not show its `outside` look.
- The hint for a wrong `lean` was about something else; the card promised columns that follow a lean.

## Open, small
- (Done in 05eb, all three.) Columns beside a partial basement count as standing on nothing (W0504, W0518).
- `site ground` is cut out as one rectangle also under an L-shaped or round plan.
- A railing wall over an empty level counts as floating; a skylight in a void as unsupported (W0516).

## Next
1. 05d: walls and slabs of layers, room finishes and ceilings.
2. 05e: several kinds of glass and panel, ribbon windows, facade figures.
3. For the owner to choose in 06: points by angle, a radius per level, leaning walls, walls and
   railings along a ramp, domes. They matter for towers and museums, not for ordinary housing.
