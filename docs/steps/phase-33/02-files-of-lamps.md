# Phase 33 / 02 — Files of lamps

**Goal:** A lamp gives its light the way the file of its maker says.

**To do**
- A crate of its own (`bimowl-photo`) reads IES LM-63 (1995, 2002, 2019) and EULUMDAT into one table: candela by the two angles, lumens, watts, size of what shines. Symmetries unfolded, both kinds of angles (type C first; A and B are named, not read).
- Read the formats up in public descriptions first and write down which; files come from outside: no size, count or number in them is trusted, an error names file and line.
- `type lamp SPOT file "lamps/spot.ies"` takes lumens and watts from it; what the line says itself wins, and `check` tells where both differ much. The path is beside the model, found by the same rules as `import`.
- `bimowl light --file lamps/spot.ies` says in a few lines what a file holds: lumens, watts, lumens for a watt, width of the beam, size.
- The lumens of a file agree with the sum over its candela; more than 5 % off is told.
- Test files are our own, written from formulas (even in all directions, cosine, a narrow beam); no maker’s file enters the repository (D-259).

**Done when:** the three files of formulas give back their lumens within 1 %, and files cut short or with nonsense end in an error, not a crash.

**Out of scope:** Pictures by night with these files, lux (03).
