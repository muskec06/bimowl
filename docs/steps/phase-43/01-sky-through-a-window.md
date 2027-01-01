# Phase 43 / 01 — Daylight, one

**Goal:** A room's daylight factor is told: what part of the light outside comes to the height of a table.

**To do**
- New crate `bimowl-day`: the sky of an overcast day (CIE formula, no data needed), rays from points of a room through
  its windows, curtain walls and skylights; the glass takes its share; neighbours, balconies and wings of the building stand in the way.
- `bimowl light --day`: least, median and share of the room over 2 %, by room; `--json`.

**Done when:** A room with one window agrees with the sum worked by hand of the sky seen through it; the same model gives the same bytes.

**Out of scope:** Light thrown back by surfaces (02); sun (03).
