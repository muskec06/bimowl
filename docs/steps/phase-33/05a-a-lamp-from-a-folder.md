# Phase 33 / 05a — A lamp from a folder

**Goal:** The program says which of the lamps one has a file for would do.

**To do**
- `bimowl light <model> --choose lamps/ --room office --lux 500 [--even 0.6] [--write]`: each file of a folder in rows as `points` hangs them; the count, watts, lux, evenness; ordered by watts of the room.
- `--write` puts the `type lamp … file` line and the `points` line into the model, as `furnish --write` does.

**Done when:** of files of formulas the one with the least watts that meets lux and evenness comes first.

**Out of scope:** Prices of lamps, limits of EN 12464-1 (its text was not read), glare (05b).
