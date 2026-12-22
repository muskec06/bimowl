# Phase 10 / 06 — Phase 11 plan (gate)

**Goal:** Close phase 10 and write the steps of phase 11 (productization).

**To do**
- Check phase 10 against docs/PROJECT.md §5 and §7; rerun the evals.
- Write docs/steps/phase-11/NN-*.md: WASM playground, gallery, docs site, release, regional packs.
- List the owner's decisions first: names and accounts, hosting cost, publishing, price data (§9).
- Update STATUS tables; phase 10 notes to docs/history/phase-10.md; phase-end report.

**What buildings that are no prisms still need** (from 01d; estimates in sessions, by the size of
01b to 01d; the owner picks which come before publishing)

| What | Now | Work | Sessions |
| --- | --- | --- | ---: |
| Rotated grid | walls, beams and slabs at an angle by points only | a second `grid` with origin and angle, axis names of its own, bubbles and dimensions along it | 3 |
| Inclined columns | not possible | `column … to <point>` through a level, leaning body (as `Slope`), section cut, thrust noted but not calculated | 2 |
| Sloped slabs, pitched roofs | ramps only | slab with a height per corner or a fall, walls and columns cut under it, volumes | 3 |
| Round slabs and voids | straight outlines | arcs in `outline`, exact area, IFC curves, DXF bulges | 2 |
| Curved walls and façades | straight walls | wall along an arc, doors and mullions on it, dimensions | 3 |
| Curved ramps | straight ramps | helical body, slope on the centre line, headroom | 2 |
| Split levels | whole storeys | a slab at an offset from its level; what then rests on what | 2 |

**Done when:** phase-11 step files exist, STATUS points at phase-11/01, report pushed.

**Out of scope:** Publishing anything.
