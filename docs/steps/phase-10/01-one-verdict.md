# Phase 10 / 01 — One verdict

**Goal:** An agent learns with one call whether it is done.

**Why first:** In phase 9 the agents repaired the frame but ran check, test, clash and cost again
and again after everything was clean; three of four runs passed the limit of calls that way.

**To do**
- `test --final` also runs `check` and `clash` and says so in one line (`done: …`), or lists what
  is left; exit code 0 only when all are clean. Plain `test` stays as it is. Same over MCP.
- Prompt, AGENTS.md and the eval tool notes name this one call; the prompt must not grow.
- One new live run per model on office-frame, limit unchanged (15), recorded whatever the result.

**Done when:** a model that fails only `check` or only `clash` fails `test --final` in a test;
recorded runs replay with their recorded outcome; live runs are in the README table; push.

**Out of scope:** Raising limits, new eval tasks.
