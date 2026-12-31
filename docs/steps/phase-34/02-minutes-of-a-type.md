# Phase 34 / 02 — Minutes of a type

**Goal:** A type says how long it holds, and everything downstream knows.

**To do**
- `type wall … fire REI 90`, `EI 60`, doors `EI 30`, slabs, columns `R 90`; only typed in, from a test of its maker, never worked out from layers (D-261). A word where it is from: `fire EI 60 by "report 123"`.
- IFC: `FireRating` in Pset_WallCommon and its kin, read back too; schedule of doors and walls; `qto`; a colour plan and 3D by minutes as with light.
- `rule wall fire min REI 60 for bearing`, `between home and home`, `between home and stair`, `rule door fire min EI 30 between …`: a new code where a wall between two such rooms says less, or nothing.

**Done when:** a building of flats whose walls say too little is told once for each kind of wall, with the line to write, and IfcOpenShell reads the ratings.

**Out of scope:** What a regulation asks for (04).
