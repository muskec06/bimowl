# Phase 10 / 05c — Live runs on the new shapes and the hard tasks

**Goal:** Know whether agents can use what phase 10 added, and make the hard tasks less hard by
better prompt and messages, not by easier tasks.

**To do**
- A task whose brief needs a round or curved wall, leaning columns, a pitched roof and a curved ramp;
  reference run by hand; limit set before the first live run (docs/EVALS.md).
- Haiku and Sonnet as in-session agents, two runs each, on it and on podium-new.
- Read the failures; fix what the prompt or a message can fix; run again; keep every record.

**Done when:** README table is current with failures in it; what still fails is named; push.

**Out of scope:** Paid API runs; changing limits after a live run.

**What came out**
- shapes-new: sonnet 2 of 2 (19 calls each), haiku 0 of 2 (model right, 37 and 82 calls of 35).
  podium-new round 3: sonnet pass (29 calls), haiku fail. Haiku gets there by trying, not by reading:
  hard tasks go to Sonnet or above from here on (owner's word), and the limits stay.
- The curved ramp is not in the task: a visitor centre has no car park, and podium-new asks for one.
- Three famous buildings, asked for by the owner: docs/reports/2026-12-22-famous-buildings.md.
