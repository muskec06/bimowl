# Phase 33 / 05 — A lamp from a folder

**Goal:** The program says which of the lamps one has a file for would do.

**To do**
- `bimowl light --choose lamps/ --room office --lux 500 [--even 0.6] [--write]`: each file of a folder in rows as `points` hangs them; the count, watts, lux, evenness; ordered by watts of the room.
- Glare as one number for each lamp in the room (UGR by the public formula of the CIE, seats at two walls looking along and across), told as a comparison, not as a pass.
- `--write` puts the `type lamp … file` line and the `points` line into the model, as `furnish --write` does.
- The curve of a lamp (its light by angle) as a picture: `light --file lamps/spot.ies -o spot.svg` (left over from 04b).

**Done when:** of four files of formulas the one with the least watts that meets lux and evenness comes first, and an agent test on the office does it with one command.

**Out of scope:** Prices of lamps, limits of EN 12464-1 (its text was not read).
