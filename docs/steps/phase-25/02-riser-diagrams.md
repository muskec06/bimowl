# Phase 25 / 02 — Riser diagrams

**Goal:** The sheet a plumber reads first: every system from its source to its last tap, storey by storey.

**To do**
- `draw … --risers`: floors as lines with their names and heights, the risers between them, what hangs on each floor in the order the pipes meet it: radiators with their watts, taps, drains, sizes at every piece. One diagram for each of heating, water (cold and hot) and waste.
- It is made from the nets `bimowl heat --pipes` finds; nothing new is written in the model.
- On its own numbered sheet of the drawing set, also as DXF and PDF, words in the language of the model.
- Alike storeys of a tower drawn once with `L02..L09`.

**Done when:** villa and `flats-40` have diagrams that were looked at, sums of their labels are those of `heat --pipes`, `dxf-check` and `pdf-check` pass.

**Out of scope:** Pumps, valves and tanks; ducts and trays.
