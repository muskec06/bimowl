<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Phase 39 — Fewer calls for a model

## Phase 39 steps

| Step | File | Status |
| --- | --- | --- |
| 01 Where calls go | 01-where-calls-go.md | done |
| 02 Several questions in one call | 02-several-questions-one-call.md | done |
| 03 The answer has the numbers | 03-the-answer-has-the-numbers.md | done |
| 04 Doors told where they are free | 04-doors-told-where-they-are-free.md | done |
| 05 Errors that show the line | 05-errors-that-show-the-line.md | done |
| 06 Phase end | 06-phase-end.md | done |

### phase-39/03-the-answer-has-the-numbers — done (91cdd38)
- What exists: `numbers.rs` (`met`, `of`): `measured:`, `areas:`, `heat:`, `cooling:`, `light:`, `sound:` before the last line of `test --final`
- Next step will use: the same warnings and their hints
- Run: `bimowl test examples/villa --final`
- Decision: none
- Open: not in `--json`

### phase-39/02-several-questions-one-call — done (d23e712)
- What exists: `also.rs` (`asked`, `question`, `answer`, list `READ`), `run` beside `main`, `load::quiet`; argument `also` of `test`, `check`, `edit` in MCP
- Next step will use: `Finish` and the lines under it in `test --final`
- Run: `bimowl test examples/residential-6 --final --also "areas; show L01/door/*"`
- Decision: D-308 (only what reads can be asked so; the exit code is that of the command)
- Open: what a report refuses goes to stderr, which MCP puts at the end

### phase-39/01-where-calls-go — done (5821ea7)
- What exists: `scripts/eval-calls.py` (`walk`, kinds of calls, messages by answers they stood in), docs/EVALS.md "Where the calls go"
- Next step will use: its counts: look 1011 of 2351 calls, writing 399
- Run: `BIMOWL=target/release/bimowl python3 scripts/eval-calls.py --newest 42`
- Decision: steps on stairs and sizes left out: the newest runs hardly meet those messages
- Open: none
