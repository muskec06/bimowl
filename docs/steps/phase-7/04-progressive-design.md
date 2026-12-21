# Phase 7 / 04 — Progressive design

**Goal:** An agent can stop and check at massing, before it draws a single wall.

**To do**
- `massing <use> within … levels L00..L05`: gross areas per level and use, a preview, and a brief
  check, without walls or slabs.
- `bimowl check` and `test` say which stage a model is in (massing, grid, typical floor, detail)
  and which requirements cannot be judged yet, instead of failing them.
- AGENTS.md: the loop brief → massing → cores and grid → typical floor → detail, one command each.
- An eval that starts from a brief with an empty model.

**Done when:** the eval passes with in-session models and its token count is in README from the
script; push.

**Out of scope:** Generating a design without an agent.
