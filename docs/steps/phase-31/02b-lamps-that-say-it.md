# Phase 31 / 02b — Lamps that say what they give

**Goal:** A lamp has a type with its lumens and watts, and a room a rule for how bright it is.

**To do**
- `type lamp SPOT lumens 600 watts 7`, a light of a `points` line with its type (`light over table with PENDANT`), and one for all lights of a use; in the takeoff by type, in IFC and back.
- The strip of a `cove`: lumens for a metre; it lights the ceiling, not the table.
- `rule room light min <lx> for <use>`: a warning (W0604) where it is less, with the lumens that are missing. No number without a source; the text of EN 12464-1 was not read, so a pack has none until it is.

**Done when:** a room with two types of lamps agrees with a count by hand, and comes back from IFC.

**Out of scope:** Lamps in rows (03), shapes and the list of lamps (04).
