# bimowl progress report — 2027-01-02 — phase 56 interim

## Summary
Live runs of phase 55 showed what was missing: a roof one reaches through an open hole, plots and floors that hang in the air unnoticed,
and commands that nobody found. All three are mended. An empty frame of six levels becomes a building with core, ramp, bays, sizes and
a house on the roof by three commands, and `check` names each of them.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 56/00 | 151b0de | A lowest floor that hangs over the plot is told, slabs count idle partitions once, `core` brings its walls |
| 56/01a | 78418e1 | `level … stairhead`: the roof of a house over the stair, no storey for briefs, heights and areas |
| 56/01b | 306703f | `stairs --mend` and `core` put that house over a stair that comes out on a flat roof |
| 56/02 | 1110ee3 | `check` and `test --final` end with the command that does the work that is left |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 957, green | 952, green | green |
| tower-30: source lines / elements / compile time | see README (from scripts/readme.py) | same | <150 / ~20,000 / <2 s |
| Agent eval: recorded runs that pass | 122 of 252 on 46 tasks (not run anew in this period) | 122 of 252 | — |

## New decisions
- D-377: what the live runs met is told by `check`, each once
- D-378: a house over the stair has a level with the word `stairhead`, and no brief counts it
- D-379: `core` brings the stair up to a flat roof by itself, the lift stops a storey lower
- D-380: `try:` lines for a whole piece of work, not one under each warning

## Risks and open questions
- Whether models follow the `try:` lines is not measured yet → live runs in 56/03
- `stairhead` is kept in IFC as the description of the storey; other programs see one storey more → said in LANGUAGE.md
- A core without walls below the roof, or a stair in a round wall, gets no house → told, by hand

## Next
- 56/03: live runs of `podium-new` with the new commands, phase report, plan of phase 57
- Needed from the user: nothing new; docs/NEEDED.md stands
