# bimowl progress report — 2026-12-22 — phase 8 phase end

## Summary
Phase 8 is done. A model now carries facade parts, looks, a plot and camera shots, and becomes
photorealistic stills and an MP4 walkthrough without a paid service. Two live agents (Haiku,
Sonnet) gave a plain block balconies, looks, a site and two shots, each in one recorded run.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-8/07-walkthrough-video | 1934434 | `render --path`: glides where the way is free, cuts at walls, resumes, estimates its time. |
| phase-8/08-phase-9-plan | PENDING08 | Eval task residential-sales with live runs; phase 9 in six steps. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 147 passed + readme, evals, roundtrip, ifc, foreign, xlsx, ids, dxf, glb | 144 passed | green |
| tower-30: source lines / elements / resolve time | 148 / 5,016 / 11 ms | 148 / 5,016 / – | <150 / ~20,000 / <2 s |
| Draft film of the house (12 s, 480x270, 144 pictures) | 17 min 47 s on 4 CPU cores | – | – |
| residential-sales, live | Haiku 15 calls, 83,235 tokens; Sonnet 21 calls, 74,750 tokens | – | 25 calls |
| Agent eval: recorded runs passing | 21/21 on 7 tasks | 18/18 on 6 | – |
| Agent prompt | ~1,898 tokens (estimated) | ~1,646 (phase 7) | 2,500 |

## Phase 8 against PROJECT.md §5 and §7
- §5: shots in the model, facade detail, material library, Blender bridge, stills and video exist.
- "For marketing" holds for outside pictures; rooms are bare shells and there are no people.
- §7: tower-30 stays under 150 lines but has 5,016 elements, not 20,000. Revit is still untested.

## New decisions
- D-069 films glide or cut; pictures are files that a later run reuses.
## Risks and open questions
- One live run per model says little about the success rate. Haiku left the roof parapets grey
  and said so; the task does not test it.
- A final film is 25 pictures a second at 2.5 to 9 minutes each on 4 cores: about an hour or more
  per second of film. Blender is not in push CI; the manual `render` workflow has not run a film.
- DXF never opened in a real CAD program, no Revit or Archicad IFC read.

## Next
- phase-9/01-load-path, 02-tributary-areas, 03-pre-sizing.
- Needed from the user: a GPU machine or none (cost), and paid AI image enhancement or none.
