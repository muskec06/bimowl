# Phase 22 / 01a — What the live runs met

**Goal:** The snags of the six runs of 21/06 are gone, so that the next models meet others.

**To do**
- Stairs inside a home: `rules tr` holds them to the limits of shared stairs (width 1200, riser 160), though its own comment says 1000 is enough.
  Read the article, then a rule line of its own for them.
- `test`: a home counted 0 because its rooms lie on two storeys gets the hint `home … joins L00..L01`.
- `door between hall and wc` finds the wall when a room is an outline of corners; `door … between` says from where `at` counts when it does not fit.
- `furnish --as` for each room of the call (`living:living,dining bath`).
- `preview -o x.png` writes a picture, not SVG under that name.
- `level … use a, b`: the error says that a level takes one template and that `override` adds to it.
- A test: every statement of the parser stands in the language card or in FORMS (D-209).

**Done when:** each has a test, and the recorded runs of warm-new and storey-new meet none of them.

**Out of scope:** Live runs (06), areas on plans (01b).
