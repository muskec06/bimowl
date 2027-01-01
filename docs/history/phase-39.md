<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Phase 39 — Fewer calls for a model

### phase-39/02-several-questions-one-call — done (HASH125)
- What exists: `also.rs` (`asked`, `question`, `answer`, list `READ`), `run` beside `main`, `load::quiet`; argument `also` of `test`, `check`, `edit` in MCP
- Next step will use: `Finish` and the lines under it in `test --final`
- Run: `bimowl test examples/residential-6 --final --also "areas; show L01/door/*"`
- Decision: D-308 (only what reads can be asked so; the exit code is that of the command)
- Open: what a report refuses goes to stderr, which MCP puts at the end

### phase-39/01-where-calls-go — done (HASH124)
- What exists: `scripts/eval-calls.py` (`walk`, kinds of calls, messages by answers they stood in), docs/EVALS.md "Where the calls go"
- Next step will use: its counts: look 1011 of 2351 calls, writing 399
- Run: `BIMOWL=target/release/bimowl python3 scripts/eval-calls.py --newest 42`
- Decision: steps on stairs and sizes left out: the newest runs hardly meet those messages
- Open: none
