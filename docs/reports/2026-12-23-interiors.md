# Interiors and coloured plans: in this project or a new one (2026-12-23)

The owner asked: architects make interior pictures, furnished layouts and coloured plans of offices, flats
and villas all the time. Is that work for bimowl or for a project of its own? Answered with a trial
outside the repo: a flat of 11.0 x 9.3 m in 46 lines, furnished by a throwaway Blender script.

## Trial
| Picture | Result | Time on 4 CPU cores |
| --- | --- | --- |
| Coloured plan from above, cut at 1.2 m, 1650x1452, 40 samples | convincing; doors, names and areas come from our own plan sheet and fit exactly | 75 s |
| Living room and kitchen, 1600x900, 96 samples (640x400 drafts: 10 s) | convincing light and materials, plain styling | 148 s each |
| The same room as we render it today | an empty shell with wooden ceiling and floor | 20 s |

What the trial did by hand is the real work: every piece was placed by coordinates, which our core
rule forbids. It put a shelf through a wall on the first try and no check said so.

## What is there and what is missing
- There: rooms, doors, windows, finishes, looks with textures, sun, cameras in rooms, Blender, takeoff, IFC.
- Missing: furniture as something the model knows, placement by relation, checks of use, warm light and
  curtains, colour in plans, a catalogue.
- Free models: Poly Haven has 85 marked furniture (CC0), mostly old in style; its beds are old ones and we
  found no kitchen, sanitary or office-chair model. Simple modern pieces built from sizes (sofa, bed,
  wardrobe, kitchen, desk) looked better in the trial than most of what could be fetched.

## Same project or a new one: same project, own crate
- The value is one model: the sofa in the picture stands on the plan, in the budget and in the IFC. In a
  second repo the plan, rooms, looks, cameras and checks would have to be rebuilt or kept in step.
- Image tools by AI are quicker at mood, but each picture invents its room. Ours keeps sizes and stays the
  same from every side and after a change. That is the reason to exist; styling is not where we win.
- Kept apart: a crate `bimowl-interior`; the critical path (IFC, DXF, quantities) must not need it.
- A second repo makes sense for one thing: catalogues of makers and packs of styles, as content with other
  licences. Decide when the first such catalogue exists.

## Sources from outside
- Pinterest: whether its API allows such a tool is not settled by what we found. Not needed: the user gives
  pictures, the agent looks at them and writes `look` lines (colours, wood, metal). No picture is copied.
- Makers' models (BIMobject, 3D Warehouse, maker sites): made for use in projects, passing them on is
  limited or unclear. So the user names a file of their own; bimowl ships none.
- Poly Haven assets are CC0; its API asks for a licence for commercial use. We fetch fixed files by SHA-256
  and do not call the API in the product (the trial did, for lists).

## Proposal: seven steps, about eight to ten sessions
1. Furniture in the language: `sofa S3 in living on lw`, `table T in living before sofa`, `kitchen K in living along 2`;
   sizes in types, symbols on plans, IfcFurniture and IfcSanitaryTerminal, count and price.
2. Checks of use: door swings, passage, room to pull a chair out; numbers with their source or as the
   author's `rule`, never as a promise of comfort or law.
3. Coloured plan as vector drawing (`draw --colour`): fills by use or by finish, shadows, furniture, a title.
4. Coloured plan as a picture (`render --plan L03`), as in the trial, labels clear of furniture.
5. Room sets: `furnish living for 4`, `furnish office desks 12`: a sound first layout which the agent then changes.
6. Interior pictures: ceiling, curtains, lamps, skirting, exposure for rooms; styles as named looks.
7. Own catalogue: a list of GLB files with size, price, maker and licence; an eval task with live runs.
Decided the same day: D-112, steps 12/02c to 02k. The owner asked for modern, impressive pictures, so a second trial:

## Second trial: the same room for a presentation
Slatted wood wall with a light line, corner sofa, stone table, bow lamp, sheer curtains, sea sky at dusk; own pieces
and CC0 textures only. The step from the first trial is large, at the same cost: 800x450 with 16 samples in 15 s. Light,
wall and cloth did it, not more furniture. The day version is still too blue. 1600x900 with 80 samples took 365 s
while the tests ran beside it.

## Third trial: the finished picture through Google Gemini (D-113)
| Sent | Model | Time | List price | Seen by eye, not measured |
| --- | --- | --- | --- | --- |
| Evening living room | gemini-nano-banana-3, 2K | 14 s | $0.05 | best cloth, stone, sheer curtain and sea; but it turned the left curtain into a wooden screen |
| Same | gemini-3-pro-image, 2K | 19 s | $0.13 | nothing seen to move or change; little gain |
| Coloured plan | gemini-nano-banana-3, 2K | 16 s | $0.05 | walls, doors, furniture and all names and areas kept; tiles, bedding, taps added |

So a finish is worth having for presentation, and the guard of 02j is needed: the change of material was not asked for
and is easy to miss. A text model asked for a critique named camera too wide, plain cloth, stiff curtains and too few
used things (blanket, books); we take those into 02g. Its five style ideas are raw material for 02h.

## Limits to say openly
- CPU only: final pictures take minutes, a film of a flat hours. No fabric folds, few decorations.
- It will not equal a good 3D artist; it aims at fast, true pictures for concept, sale and permit talks.
