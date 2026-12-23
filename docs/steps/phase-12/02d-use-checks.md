# Phase 12 / 02d — Interiors: does the room work

**Goal:** A layout that cannot be used is reported, located and with a hint.

**To do**
- Errors: a piece in a wall, column or other piece, outside its room (the trial's shelf in a wall went unnoticed).
- Warnings: door swing blocked, no way from the door to a piece or a window, no room to pull out a chair or open
  a wardrobe. Lengths come from a `rule` of the author or a default whose source is written down; no claim of law.
- Known from 12/01: residential-6 has columns in the middle of its corridor (about 640 mm on each side) and a stair
  core that is one void, so its doors open over no landing. Passage width finds the first; mend both there.
- Measure false alarms on the examples.

**Done when:** each check has a wrong and a right fixture; `check: ok`; push.

**Out of scope:** Comfort scores, accessibility by law.
