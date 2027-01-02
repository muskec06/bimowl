# Phase 51 / 01 — What a picture shows

**Goal:** An agent that cannot look at a picture knows what is in it, and a shot over a pool shows the pool.

**To do**
- `shots --tell`: for each shot what is in the picture and how much of it each takes: building, pool, terrace, trees, and by name the pieces of a room.
- `shot x from s` with a terrace or a pool on that side stands beyond it and has it in the picture, unless `distance` is given.
- `stats` counts a path as a path and not as terraces, and names skylights; `draw --site --tell` says the side of trees.

**Done when:** `villa-new` gets a pool in its first shot without numbers; `--tell` is in the manual, the help and MCP.

**Out of scope:** Judging whether a picture is beautiful.
