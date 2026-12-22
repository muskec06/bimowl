# bimowl evals

Measures how hard a design task is for an agent: success, tool calls and tokens, from
recorded sessions replayed against the current bimowl (`python3 scripts/eval.py`).

## Tasks: `evals/tasks/<name>/`
- `task.md` — the task in words, as given to the agent (after docs/AGENT-PROMPT.md).
- `brief.req` — the pass condition (docs/BRIEF.md); prices are `sample.prices`.
- `task.json` — `{"start": null | "start" | "<path from the repo root>", "model": ".", "max_calls": N}`:
  the workspace starts empty, from the task's `start/` folder or from a copy of the path
  given. An optional `"expect": [["shots", "<regex>"], …]` asks for what a brief cannot see: the
  output of `bimowl shots <model>` after the last call must match (`"structure --loads"` runs
  `bimowl structure <model> --loads`). `evals/start/` holds examples as they were when the runs were recorded; the examples
  have moved on (regions, rooms), and recorded line edits would no longer fit them.
The workspace also gets `brief.req` and `examples/sample.prices` (as `sample.prices`). The
start must fail the brief, or the task measures nothing (the script checks this).

## Runs: `evals/runs/<task>/<run>.jsonl`
One JSON object per line:
- `{"type": "meta", "task": "...", "agent": "..."}` — who produced the run.
- `{"type": "message", "role": "assistant", "text": "..."}` — what the agent said.
- `{"type": "call", "tool": "<mcp tool>|write_file", "arguments": {...}}` — a tool call;
  bimowl tools go to `bimowl mcp`, `write_file {path, content}` writes into the workspace
  (the agent's own file tool), `read_file {path}` reads one. A call may instead carry
  `"argv": [...]`, a bimowl command line run in the workspace (live runs record this).
  A `result` field may be recorded; replay recomputes it.
- `{"type": "usage", "input_tokens": N, "output_tokens": M}` or `{"type": "usage",
  "total_tokens": N}` — token counts reported by the model API or agent runner; when a run has none, tokens are estimated as bytes / 4 of the prompt, task,
  messages, arguments and results, and marked "est.".

- `{"type": "outcome", "success": false, "why": "..."}` — the run failed when it was recorded.
  It stays, counts as a failure in every table, and the script fails if its replay now passes.

## Score
Limits are set before the first live run and are not moved afterwards. A run passes when, after its last call, `check`, `test` (with the task brief) and `clash`
are clean, within `max_calls`. Tool errors on the way (a failing `check` the agent then
fixes) are counted but allowed. `reference.jsonl` runs are hand-written solutions: they
test the harness and the tasks in CI, they are not agent results.

Commands: `python3 scripts/eval.py [task ...]`, `--verbose` prints every tool result,
`--json` for scripts, `--readme` writes the README table.

## Live runs (D-039)
`python3 scripts/eval-live.py prepare <task> <run> <agent> <dir>` builds a workspace with a
`./bw` command and prints the agent's prompt (docs/AGENT-PROMPT.md prompt + tool notes +
task). The agent may only call `./bw read|write|<bimowl command>`; every call is recorded in
evals/runs/<task>/<run>.jsonl. A model edited by other means (`sed`) is recorded as a write marked
`outside` at the next `./bw` call and counts as a call. `eval-live.py finish <task> <run> <total_tokens>` adds the
token total the runner reported. Current live runs use Claude Code subagents (Haiku,
Sonnet) on the owner's plan, not a paid API; their token totals include the subagent's own
system prompt and tool overhead, so they are higher than the prompt alone.
