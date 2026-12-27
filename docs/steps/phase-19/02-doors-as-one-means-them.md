# Phase 19 / 02 — A door where one means it

**Goal:** Say where a door stands and how it turns without counting from the wrong end.

**To do**
- `at` on a wall between two axes counts from the axis named first, also on the north and west side of a `loop`; it has misled our own reference runs twice. Old models keep their meaning: a check that names every door whose place would change, and an own word if the meaning cannot change quietly.
- The side of the hinges can be chosen (`hinge <side of the room>`), in plans, pictures, DXF block and IFC (`IfcDoorType` operation), which follow `into` too.

**Done when:** a door between two axes is where the line says on all four sides of a loop; IFC read back says the same swing as the plan; examples and fixtures unchanged or each difference explained.

**Out of scope:** Fittings and locks.
