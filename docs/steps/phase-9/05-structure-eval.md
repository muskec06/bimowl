# Phase 9 / 05 — Structure in the agent's loop

**Goal:** An agent uses load path and pre-sizing without being told how.

**To do**
- Language card and AGENTS.md: the new lines and `structure`, within 100 more tokens.
- One eval task: a building with a missing column line and slabs that are too thin; the brief asks
  for no structure warnings under a cost limit. Reference run and live runs (D-039).
- `bimowl show … | head` panics on the closed pipe: end quietly instead, for every command.
- Fix what the live runs trip over in messages and hints.

**Done when:** reference and live runs are recorded and replay in CI, failures included; push.

**Out of scope:** New structure features.
