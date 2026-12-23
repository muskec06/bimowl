# bimowl progress report — 2026-12-23 — phase 12 interim 3

## Summary
Twelve of twenty-two steps of phase 12 are done. A room now has the light of a photograph, one line gives it a whole
style, real products stand in it from the user's own files, and a finished picture may go through the user's own image
model. The most important finding: such a model changed a material in two of the ten answers so far, easy to miss, so its
answer must be checked, and the check needs no second model.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 02gb-interior-light | 8dad489 | rooms dressed in Blender: soft upholstery, folds, leaves, boards, measured exposure |
| 02h-styles | a8f5b2d | `style japandi`: six styles for floors, walls and furniture |
| 02i-own-catalogue | 19e4754 | products with maker, code, price and glTF file, checked against their size |
| 02j-ai-finish | 7bdf54d | `render --finish`: Google Gemini with a guard, off by default |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 294 passed, all script checks ok | 280 | green |
| Finished pictures: accepted / refused by the guard, limits as they are now | 5 of 6 accepted, 1 refused, as the eye says | not measured | known, not zero |
| List price of the calls of this step | $0.35 (7 calls) | $0.23 (trials of D-113) | < $1 |
| Full picture of a room, 1600x1000, 4 cores | 295 to 348 s | not measured | — |

## New decisions
- D-122: rooms are dressed in Blender by our script, not in the model
- D-123: a style is one line that gives looks where the model says nothing
- D-124: a catalogue is an imported file of `type piece` lines; only pictures show a maker's file
- D-125: the finish is the user's own paid service, asked for by name, guarded, never in CI

## Risks and open questions
- The limits of the guard rest on few pictures → 02k collects more; small additions are not seen (docs/FINISH.md)
- Whether agents furnish rooms well is not measured → 02k
- Model names and prices of the service change → one table in `bimowl-finish`, dated

## Next
- 02k-interiors-eval, 02b-mood-surroundings, 03a-wasm
- Needed from the user: AutoCAD 2024 and Revit trials of the exported files, when convenient
