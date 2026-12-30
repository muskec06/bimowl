# Phase 30 / 02 — What hangs over a room

**Goal:** One answer says what lies between the ceiling of a room and the slab over it, and how far the ceiling has to come down.

**To do**
- For each room: waste pipes, ducts found, ducts and trays written, beams; the lowest edge of each and where they cross one another.
- Waste and extract that want the same height at one place: which goes under which (a waste pipe falls and cannot move, a duct can), a warning where both do not fit over the ceiling that is written.
- `check` and `heat --pipes` say one `drop` that hides all of it, instead of one for waste and one for ducts; `finish <room> … ceiling` as a hint.
- Clear height left, against `rule room height`.

**Done when:** a room with a beam, a waste pipe and a duct agrees with a count by hand.

**Not done, and why:** ducts are not drawn lower in 3D and IFC where they go under something: a dip in a duct needs its own bends, and a fitter leads it lower all the way; the `drop` counts it.

**Out of scope:** Moving pipes or ducts by hand, sprinklers.
