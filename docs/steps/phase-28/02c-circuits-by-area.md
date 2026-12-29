# Phase 28 / 02c — Circuits by the area of a home

**Goal:** `check` says where a home has fewer circuits than its size asks for; numbers name their source.

**To do**
- The Turkish text is read (docs/RULES.md): at least two circuits of lights in a home (52 d xi), a circuit each for washer, dishwasher and a third machine whose name is garbled in the file (52 c viii), a board inside the home (51 g), two sockets in a kitchen and in a living room over 20 m2, one in other rooms and baths (52 c viii).
- `rule circuit lights min 2 for home`, `rule circuit count min 4 from 50 m2`: found circuits follow the least number; `check` warns (next free W0596) where a home cannot.
- DIN 18015-2 (a table of Hager, the standard itself not read): at least 3 circuits up to 50 m2 of a flat, 4 to 75, 5 to 100, 6 to 125, 7 above; a first `rules de` only with that said.
- A note where the board stands outside the home it serves.
- `furnish` proposes a place for the board near the entrance.

**Done when:** the count is tested on `flats-40`, and each number of a pack has its source beside it.

**Out of scope:** Loads, breakers, cable sizes.
