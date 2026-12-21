# Phase 4 / 04 — Eval harness (offline, deterministic)

**Goal:** A repeatable measure of how hard a design task is for an agent: tool calls,
tokens and pass/fail, computed by a script from recorded sessions.

**To do**
- evals/tasks/<name>/: `task.md` (the brief in words), `brief.req` (the pass condition),
  optional start model; 4–6 tasks from small (house variant) to the tower edit
  ("add two storeys", "switch the typical floor to C70 columns", "meet a cost limit").
- evals/runs/<task>/<run>.jsonl: a recorded session (messages, tool calls, results) in a
  documented format; scripts/eval.py replays the tool calls against the current bimowl,
  checks the final model with `bimowl test`, and reports per task: success, tool calls,
  input/output tokens (from the record when present, else bytes / 4 labelled estimated).
- One hand-written reference run per task, so the harness is tested in CI without any API.
- README numbers for evals come from scripts/eval.py output (honest claims).

**Done when:** CI replays the reference runs and passes; push.

**Out of scope:** Calling a model API (05).
