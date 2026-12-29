# Phase 29 / 04b — Ducts of works, and up through the house

**Goal:** Works tell which ducts stand and which are new, and a diagram shows what goes up in each shaft.

**To do**
- `bimowl_air::parts` with a state before: what stands keeps its size and place, as pipes do (`bimowl_pipes::stood`); `works`, demolition and cost.
- The riser diagram of `draw --risers` with the shafts for air: sizes and m3/h by level.
- IFC: IfcAirTerminal where the air leaves a room; a fan is known only as far as a rule names one, else none.

**Done when:** a refit that adds one bath prices one duct, and the diagram agrees with `bimowl air`.

**Out of scope:** Cooling.

**Not done, and why:** IfcAirTerminal and IfcFan: no line of the model names one, so the file would say more than the author did. New ducts do not look for the ways of old ones as pipes do; where sizes stay the same they are the same anyway.
