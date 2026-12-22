# Phase 11 / 01 — Shafts

**Goal:** One line puts a shaft through all its storeys, and `check` says where it is blocked.

**To do**
- First: `check` on 19,866 elements went from 2.6 s (05b) to 3.4 s; find out why, and repair it.
- Statement at the top level: `shaft <name> within <region> levels B1..RF for air, water, power`
  (media are free words; these three, `drain`, `gas` and `fire` are known). It opens every slab it
  passes, the walls around it stay the model's. A `void` drawn by hand stays valid.
- `Project.shafts` in bimowl-core; slab holes in bimowl-geom come from it, so takeoff, plans, IFC
  openings and load path see them without code of their own.
- Warnings: a beam, column, wall or stair inside the shaft; a storey between its ends without the
  slab being open; no door or access panel into it on a storey. One finding per cause.
- Plans show the shaft with its cross and name; `stats` counts shafts.
- Move the core shafts of tower-30 and residential-6 to the new line where it makes them shorter.

**Done when:** a blocked shaft in the tests gives exactly its warning; quantities of the examples
stay the same or the difference is explained; push.

**Out of scope:** Sizes by load or air volume, fire dampers, pipes in the shaft.
