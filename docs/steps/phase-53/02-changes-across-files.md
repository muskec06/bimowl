# Phase 53 / 02 — Changes across files

**Goal:** A change of a standing model takes one call, and says what it did not touch.

**To do**
- `edit` takes lines of several files in one call, all or none.
- A type gets a new name everywhere at once (`edit <dir> --rename S22 S20`), in every file of the model.
- `read` of the live tool and `where` give line numbers, so that no line is guessed.
- `test --final` keeps warnings that were there before (`--since <git revision or copy>`) apart from new ones.

**Done when:** `residential-budget` needs one `edit`.

**Out of scope:** Renaming elements that other files of the user name.
