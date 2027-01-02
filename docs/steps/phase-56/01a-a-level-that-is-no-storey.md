# Phase 56 / 01a — A level that is no storey

**Goal:** The roof of a stair house is a level in the model and no level of the building.

**To do**
- `level HT at 12700 stairhead`: the last level only; `brief` and `stats` leave it out of levels, height, floor areas.
- `check` refuses a second one, or one that is not on top; a room on it is no stairhead any more.
- `forms stairs` and the note on an open hole use it; drawings and IFC as any level.

**Done when:** a brief with `levels = 10` and a height to the roof is met by a model with a house over its stair

**Out of scope:** Commands that write the house (01b)
