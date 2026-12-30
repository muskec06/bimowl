# Phase 32 / 03 — A place for a shaft

**Goal:** Nobody tries 1,900 places by hand (Sonnet did, in 31/05).

**To do**
- `bimowl furnish <room> --pipes` also looks for a shaft: along the walls of the wet room, over a place on the levels below that no window, door or furniture needs, out to the ground and, for air, over the roof.
- Shaft and layout are tried together against what hangs over the rooms below (their `ceiling height min`, their strips); the best few are told with what each costs: drop, size, what it takes from which room.
- `--write` writes the shaft with its casing and the layout.

**Done when:** `house-ceilings` is solved by that command and the ceilings, in under a minute.

**Out of scope:** Moving walls or rooms.
