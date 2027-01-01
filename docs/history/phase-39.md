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

### phase-39/06-phase-end — done (ce84a28)
- What exists: runs `opus-2`, `sonnet-2` of `ratio-new` and `office-climate`; `Draft::uses` (a room found by its use, in `furnish` and `into`); steps of phase 40
- Next step will use: `demand … air`, `bimowl_services::loads::takes`, `bimowl_heat::rooms`, `bimowl_plant::plants`
- Run: `BIMOWL=target/debug/bimowl python3 scripts/eval.py ratio-new office-climate`
- Decision: D-311 (phase 40 is the air that is brought in)
- Open: a boiler without `watts` is not told that its size is unknown; `heat --pipes` and `check` differ on the screed where pipes cross

### phase-39/05-errors-that-show-the-line — done (3dfa342)
- What exists: `ends_beside` in `resolve/elements.rs`, hints of `rule ratio … max` and `out` with their numbers, `told` in the CLI runs the report of a sheet that has one, more names of topics
- Next step will use: all of the phase, in runs of Opus and Sonnet
- Run: `cargo test -p bimowl-cli --test words`
- Decision: D-309
- Open: an edit script that puts its own answer in again (`toilet on toilet on west`) is told only the sides

### phase-39/04-doors-told-where-they-are-free — done (d34f3d9)
- What exists: `against` (what is wrong with one door), `better` (jamb, up to 800 along the wall, other side) in `usable.rs`
- Next step will use: nothing of it
- Run: `cargo test -p bimowl-lint a_door_is_told`
- Decision: D-310; all 17 warnings of nine recorded runs got a place that was tried
- Open: doors of two leaves get the general hint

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
