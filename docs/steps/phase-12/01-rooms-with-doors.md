# Phase 12 / 01 — Rooms one can enter

**Goal:** `check` says when a room cannot be entered.

**Why first:** One recorded office-services run passed with a plant
room and stores that have no door. The gap is in every model an agent writes, so close it before showing.

**To do**
- A warning (next free W05xx) for a space that no door, opening, ramp, stair or open side joins to a way out.
  Spaces with no wall between them are one room (open plans, halls, lofts). Shafts and voids do not count.
- Measure first: all examples, fixtures and recorded runs; list what it finds, fix what is a real fault.
  If more than a few findings are false, leave the rule out and write why in "Tried and rejected".
- A room of a level still in massing, or without any walls yet, is not judged.

**Done when:** a room with and one without a door are told apart in a test, an open plan is quiet;
recorded runs keep their outcome; push.

**Out of scope:** Escape routes, door widths, wheelchair access (they need rules by country).
