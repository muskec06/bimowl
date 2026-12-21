# Phase 7 / 03 — Rooms by relation

**Goal:** A floor layout is written as a list of rooms with sizes, not as walls and points.

**To do**
- `rooms in <region> along x wall W10: bath 2400, hall 1500, office rest` makes the spaces and
  the partitions between them; sizes are clear widths, `rest` may appear once or share evenly.
- Doors between neighbours by name: `door D80 between hall and office`.
- `min`/`max` on a size (`office rest min 2800`): a violation is a located error that names the
  shortfall, so an agent can act on it.
- One example (residential-6) uses it; quantities explained if they change.

**Done when:** a residential-6 flat is laid out without a raw offset and passes its brief; push.

**Out of scope:** Automatic layout search, two-dimensional packing.
