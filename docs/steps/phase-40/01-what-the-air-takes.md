# Phase 40 / 01 — What the air takes

**Goal:** `bimowl heat` counts the warmth and the cooling of the air that is brought in.

**To do**
- Rooms with a `demand <use> air …` whose air comes by a duct (or that no window airs): m3/h × 0.34 W/m3K × degrees between outside and room, on the day of `site cold` and of `site hot`.
- The sum beside that of the rooms, apart from it: it is the unit that warms it, not the radiator. Nothing is counted twice with `rule room air`.
- The boiler of `heat --pipes` and W0618 know it; `test --final` says it in its line `heat:`.

**Done when:** office-climate (1,136 m3/h brought, 100 out) agrees with a count by hand; a model without such a demand says what it said.

**Out of scope:** The unit itself (02), moisture, ducts (03).
