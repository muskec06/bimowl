# bimowl evals

Measures how hard a design task is for an agent: success, tool calls and tokens, from
recorded sessions replayed against the current bimowl (`python3 scripts/eval.py`).

## Tasks: `evals/tasks/<name>/`
- `task.md` — the task in words, as given to the agent (after docs/AGENT-PROMPT.md).
- `brief.req` — the pass condition (docs/BRIEF.md); prices are `sample.prices`.
- `task.json` — `{"start": null | "start" | "examples/<name>", "model": ".", "max_calls": N}`:
  the workspace starts empty, from the task's `start/` folder or from a copy of an example.
The workspace also gets `brief.req` and `examples/sample.prices` (as `sample.prices`). The
start must fail the brief, or the task measures nothing (the script checks this).

## Runs: `evals/runs/<task>/<run>.jsonl`
One JSON object per line:
- `{"type": "meta", "task": "...", "agent": "..."}` — who produced the run.
- `{"type": "message", "role": "assistant", "text": "..."}` — what the agent said.
- `{"type": "call", "tool": "<mcp tool>|write_file", "arguments": {...}}` — a tool call;
  bimowl tools go to `bimowl mcp`, `write_file {path, content}` writes into the workspace
  (the agent's own file tool). A `result` field may be recorded; replay recomputes it.
- `{"type": "usage", "input_tokens": N, "output_tokens": M}` — token counts reported by the
  model API; when a run has none, tokens are estimated as bytes / 4 of the prompt, task,
  messages, arguments and results, and marked "est.".

## Score
A run passes when, after its last call, `check`, `test` (with the task brief) and `clash`
are clean, within `max_calls`. Tool errors on the way (a failing `check` the agent then
fixes) are counted but allowed. `reference.jsonl` runs are hand-written solutions: they
test the harness and the tasks in CI, they are not agent results.

Commands: `python3 scripts/eval.py [task ...]`, `--verbose` prints every tool result,
`--json` for scripts, `--readme` writes the README table.
