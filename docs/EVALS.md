# bimowl evals

Measures how hard a design task is for an agent: success, tool calls and tokens, from
recorded sessions replayed against the current bimowl (`python3 scripts/eval.py`).

## Results

Hand-written reference runs, and live runs of Claude Haiku and Sonnet as Claude Code subagents that may only call
`./bw` (bimowl commands plus read/write).

<!-- evals:start -->
| Task | Agent | Runs | Success | Median tool calls | Median tokens |
| --- | --- | ---: | ---: | ---: | ---: |
| core-stair | claude haiku (subagent) | 1 | 0/1 | 41 | 105,425 |
| core-stair | claude sonnet (subagent) | 1 | 1/1 | 17 | 73,787 |
| core-stair | reference (hand-written) | 1 | 1/1 | 5 | 3,628 (est.) |
| facade-new | claude haiku (subagent) | 1 | 1/1 | 7 | 87,459 |
| facade-new | claude sonnet (subagent) | 1 | 1/1 | 12 | 73,714 |
| facade-new | reference (hand-written) | 1 | 1/1 | 4 | 3,453 (est.) |
| flat-interior | claude haiku (subagent) | 4 | 1/4 | 25 | 125,268 |
| flat-interior | claude sonnet (subagent) | 4 | 2/4 | 26 | 75,852 |
| flat-interior | reference (hand-written) | 1 | 1/1 | 6 | 4,818 (est.) |
| hall-new | claude haiku (subagent) | 1 | 1/1 | 7 | 84,808 |
| hall-new | claude sonnet (subagent) | 1 | 1/1 | 19 | 75,721 |
| hall-new | reference (hand-written) | 1 | 1/1 | 2 | 3,284 (est.) |
| homes-new | claude haiku (subagent) | 3 | 0/3 | 18 | 128,940 |
| homes-new | claude sonnet (subagent) | 3 | 0/3 | 33 | 82,867 |
| homes-new | reference (hand-written) | 1 | 1/1 | 4 | 3,993 (est.) |
| house-clash | claude haiku (subagent) | 1 | 1/1 | 7 | 67,823 |
| house-clash | claude sonnet (subagent) | 1 | 1/1 | 5 | 65,771 |
| house-clash | reference (hand-written) | 1 | 1/1 | 5 | 2,802 (est.) |
| house-new | claude haiku (subagent) | 1 | 1/1 | 5 | 68,084 |
| house-new | claude sonnet (subagent) | 1 | 1/1 | 5 | 64,581 |
| house-new | reference (hand-written) | 1 | 1/1 | 4 | 2,794 (est.) |
| office-frame | claude haiku (subagent) | 4 | 3/4 | 13 | 81,102 |
| office-frame | claude sonnet (subagent) | 4 | 2/4 | 14 | 76,423 |
| office-frame | reference (hand-written) | 1 | 1/1 | 6 | 4,207 (est.) |
| office-interior | claude haiku (subagent) | 4 | 0/4 | 38.5 | 105,232 |
| office-interior | claude sonnet (subagent) | 4 | 2/4 | 32.5 | 79,705 |
| office-interior | reference (hand-written) | 1 | 1/1 | 7 | 5,623 (est.) |
| office-new | claude haiku (subagent) | 1 | 1/1 | 22 | 90,113 |
| office-new | claude sonnet (subagent) | 1 | 1/1 | 5 | 67,869 |
| office-new | reference (hand-written) | 1 | 1/1 | 8 | 4,407 (est.) |
| office-services | claude haiku (subagent) | 2 | 2/2 | 19 | 108,299 |
| office-services | claude sonnet (subagent) | 2 | 1/2 | 23.5 | 81,606 |
| office-services | reference (hand-written) | 1 | 1/1 | 7 | 5,770 (est.) |
| podium-new | claude haiku (subagent) | 3 | 0/3 | 48 | 158,526 |
| podium-new | claude sonnet (subagent) | 3 | 2/3 | 21 | 91,502 |
| podium-new | reference (hand-written) | 1 | 1/1 | 4 | 4,388 (est.) |
| residential-budget | claude haiku (subagent) | 1 | 1/1 | 9 | 66,822 |
| residential-budget | claude sonnet (subagent) | 1 | 1/1 | 8 | 65,588 |
| residential-budget | reference (hand-written) | 1 | 1/1 | 6 | 3,218 (est.) |
| residential-sales | claude haiku (subagent) | 2 | 1/2 | 13 | 80,253 |
| residential-sales | claude sonnet (subagent) | 2 | 2/2 | 19.5 | 75,722 |
| residential-sales | reference (hand-written) | 1 | 1/1 | 7 | 3,939 (est.) |
| shapes-new | claude haiku (subagent) | 2 | 0/2 | 59.5 | 136,640 |
| shapes-new | claude sonnet (subagent) | 2 | 2/2 | 19 | 81,600 |
| shapes-new | reference (hand-written) | 1 | 1/1 | 4 | 3,649 (est.) |
| tower-columns | claude haiku (subagent) | 1 | 1/1 | 6 | 70,566 |
| tower-columns | claude sonnet (subagent) | 1 | 1/1 | 12 | 67,325 |
| tower-columns | reference (hand-written) | 1 | 1/1 | 4 | 3,319 (est.) |
| tower-storeys | claude haiku (subagent) | 1 | 1/1 | 7 | 69,116 |
| tower-storeys | claude sonnet (subagent) | 1 | 1/1 | 10 | 67,543 |
| tower-storeys | reference (hand-written) | 1 | 1/1 | 4 | 3,349 (est.) |
| villa-new | claude haiku (subagent) | 1 | 0/1 | 10 | 90,127 |
| villa-new | claude sonnet (subagent) | 1 | 1/1 | 18 | 82,897 |
| villa-new | reference (hand-written) | 1 | 1/1 | 4 | 4,046 (est.) |
| wing-new | claude haiku (subagent) | 4 | 1/4 | 14 | 102,864 |
| wing-new | claude sonnet (subagent) | 4 | 4/4 | 9 | 72,317 |
| wing-new | reference (hand-written) | 1 | 1/1 | 4 | 3,394 (est.) |

- claude haiku (subagent): 16/38 runs pass, median 15.5 tool calls, median 101,354 tokens per task.
- claude sonnet (subagent): 27/38 runs pass, median 18 tool calls, median 76,280 tokens per task.
- reference (hand-written): 19/19 runs pass, median 4 tool calls, median 3,649 tokens per task.

Tokens marked est. are bytes / 4 of prompt, messages, tool arguments and results. Subagent totals are reported by Claude Code and include the subagent's own system prompt and tool definitions, so most of them is fixed overhead.
<!-- evals:end -->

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

In `office-interior` the start itself has columns on the roof (W0560, made later): that warning does not count there.

## Runs: `evals/runs/<task>/<run>.jsonl`
One JSON object per line:
- `{"type": "meta", "task": "...", "agent": "..."}` — who produced the run. `"moved": true`: `edit` already found
  lines that had moved when it was recorded; without it the refusals of then are replayed as refusals.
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
`--json` for scripts, `--readme` writes the results below and their sums in README.md.

## Live runs (D-039)
`python3 scripts/eval-live.py prepare <task> <run> <agent> <dir>` builds a workspace with a
`./bw` command and prints the agent's prompt (docs/AGENT-PROMPT.md prompt + tool notes +
task). The agent may only call `./bw read|write|<bimowl command>`; every call is recorded in
evals/runs/<task>/<run>.jsonl. A model edited by other means (`sed`) is recorded as a write marked
`outside` at the next `./bw` call and counts as a call. `eval-live.py finish <task> <run> <total_tokens>` adds the
token total the runner reported. Current live runs use Claude Code subagents (Haiku,
Sonnet) on the owner's plan, not a paid API; their token totals include the subagent's own
system prompt and tool overhead, so they are higher than the prompt alone.
