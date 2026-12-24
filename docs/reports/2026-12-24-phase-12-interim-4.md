# bimowl progress report — 2026-12-24 — phase 12 interim 4

## Summary
Sixteen of twenty-two steps of phase 12 are done. The whole compiler now runs in a web page, with the same bytes as the
binary, and a page of our own shows a model in 3D: click an element and read its source line, hide levels, cut the
building. Pictures from outside have a town around the site. The most important finding: sine and arctangent of the
operating system differ in the last digit, so round buildings gave other files on another system; that is gone.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 02k-interiors-eval | f1dc513 | 12 live runs furnish a flat and an office: all end complete, 3 of 12 within the call limit |
| 02b-mood-surroundings | b2da74f | blocks, trees, lamps, grass and haze around the site, by our own code |
| 03a-wasm | 7851963 | the command line as a 2.9 MB WebAssembly file, byte-identical |
| 03b-viewer | 13fe0ef | a 3D page without other packages, tested by clicks in a real browser |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 300 passed, all script checks ok | 294 | green |
| Page with compiler and examples | 2.9 MB | — | one static folder |
| tower-30 in the browser: IFC and GLB | 0.3 s | — | < 1 s |
| tower-30 turning, drawn by the processor, no graphics card | 133 ms a picture | — | fluent on a graphics card: not measured |

## New decisions
- D-127: surroundings of a picture by a fixed rule and our own code
- D-128, D-129: the command line itself in the browser; own sine and arctangent
- D-130: own WebGL2 viewer, three.js as fallback

## Risks and open questions
- Frame time on a real graphics card and on a real phone is not measured; only an emulated narrow screen was looked at
- Where the page is published is a question to the owner → 03c

## Next
- 03c-playground, 04-gallery, 05-docs-site
- Needed from the user: AutoCAD 2024 and Revit trials of the exported files; the page tried on a phone, when convenient
