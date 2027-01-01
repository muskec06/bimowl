# bimowl progress report — 2027-01-01 — phase 45 interim

## Summary
A house of timber can now be looked at like one of concrete: its walls carry, floors, beams, posts and walls are compared with
rules of thumb that say where they come from, and drawings show the grain. The most important finding: the run that passed
`carbon-less` in phase 44 with timber walls of 40 mm under three floors now gets 9 warnings, and is recorded as failed.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 45/00 | HASH165 | a slab that nothing carries is told (W0634); topics `structure` and `carbon` |
| 45/01 | HASH166 | walls of timber carry, any type with `bears`; the IFC says `LoadBearing` |
| 45/02 | HASH167 | sizes of timber and masonry by rules of thumb (W0518) |
| 45/03a | HASH168 | a grain on plans, sections and details; the live task `timber-new` |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 878 passed / clean | 874 | green |
| `timber-new`, a house of timber from its brief | 1 of 2 runs (26 calls; the other right, but 51 of 40 calls) | new | both |

## New decisions
- D-332: timber carries like masonry, a type says `bears` or `bears no`
- D-333: limits for timber are worked out by bimowl and say how; a rule without types only tightens them

## Risks and open questions
- The limits are our own derivation, not EN 1995; no vibration, no joints, no fire of timber
- Both live runs met false warnings: posts of a terrace stop the walls of timber from carrying (mended in 45/03b)

## Next
- 45/03b what the runs met, 45/03c the house as an example, 45/04 the end of the phase
- Needed from the user: what docs/NEEDED.md lists; the text of EN 1995-1-1 would replace our derivation
