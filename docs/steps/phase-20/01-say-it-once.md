# Phase 20 / 01 — Say it once

**Goal:** An agent that writes what a person would say gets through in few rounds. The live runs of 19/07 built good plans and needed 41 and 66 calls for a house of five rooms.

**To do**
- Words one uses for pieces, rooms and materials are known (`washing-machine` for `washer`, `fridge`, `wc` pan, `couch`): one table of synonyms; an unknown word names the nearest known one, not the whole list. Both models wrote `washing-machine`.
- Two doors or windows in one bay with rooms that tell them apart get ids of their own by those rooms, in place of E0105; ids of models that pass today stay as they are.
- A piece in the way: W0541, W0543 and W0544 say the place that would do (`gap 650`, `from west 900`) where there is one. Opus needed five rounds for a table with two chairs.
- W0518 comes with the thickness to write; it comes in the same answer as errors elsewhere where the model resolves far enough.
- `furnish` knows a table for two and a bath with shower and washer.

**Done when:** the recorded calls that failed for these reasons pass or get an answer that names the line to write; tests; AGENT-PROMPT within its limit.

**Out of scope:** New live runs (07).
