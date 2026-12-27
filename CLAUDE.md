# bimowl — Claude Code rules

bimowl is an open, agent-driven BIM pipeline: a building is written as a short text model
(`.bimowl`), and the compiler derives everything else from it — IFC, 3D preview, drawings (DXF),
quantities, cost and checks. Goal: an AI agent can design a real multi-storey building from a
brief with few tokens and verifiable results, at no per-seat cost. Details: docs/PROJECT.md
(never read end to end, see below).

## Core rules
- The text model is the single source of truth (D-002). IFC, DXF, GLB, quantities and reports
  are outputs; nothing is edited in an output and nothing is defined twice.
- `bimowl-core` has zero external dependencies (D-003). Every external tool sits behind its own
  adapter crate. The critical path (model → IFC → DXF → quantities) uses only code we own or can fork.
- Semantic, not geometric: elements are placed by level, grid axis and reference, not by raw
  coordinates. A feature that makes the agent type coordinates is a design smell.
- Output is deterministic: same input → byte-identical output. Element IDs are stable across rebuilds (D-011).
- Every diagnostic is short and located: `file:line:col severity CODE message` plus an optional
  one-line `hint:` (D-006). Everything an agent reads prints a summary by default.
- Lengths are millimetres inside the model (D-005). No engineering sign-off: structural checks
  are geometric sanity and pre-sizing warnings only (D-009).
- Tests run only in this session's container or in GitHub Actions; never design a step that
  needs the user's computer (D-007).
- Honest claims only: README numbers come from a script in this repo.
- No secrets in the repo. No large binaries in git (models, renders: CI artifacts only).

## Tools (D-001)
- Rust stable, edition 2024, cargo workspace: `crates/bimowl-core` (model), `crates/bimowl-cli` (binary `bimowl`).
  New areas get their own crate (`bimowl-ifc`, `bimowl-dxf`, …) as phases add them.
- rustfmt, clippy with `-D warnings`, `cargo test`. Golden tests are plain text files under `tests/golden/`.

## Commands
- `bash scripts/setup.sh` — start of every session (the container is temporary)
- `bash scripts/check.sh` — fmt + clippy + tests + licence headers, summaries only
- `cargo run -q -p bimowl-cli -- --help`
- `python3 scripts/progress.py` — progress summary (raw data for reports)

## Session routine

### Reading order (only these)
1. docs/STATUS.md — next step and the last handoff notes
2. docs/DECISIONS.md — lasting decisions
3. docs/steps/<phase>/<NN>-*.md — the step
4. Files named in the handoff note and the files you will touch
Do not read docs/PROJECT.md end to end; grep the section you need. Do not scan the whole repo.

### One step
- One step per session. Do not touch the step's "Out of scope".
- Too big for one session: split the step file into NNa/NNb, add both to STATUS, do only NNa.
- When unsure, pick the most reasonable option, write it in the handoff note and continue.
  A choice with lasting effect also goes to DECISIONS.md.
- Stop and ask only for product, cost, licence or external-service decisions (accounts, paid
  APIs, publishing to crates.io/npm).

### Token discipline
- Read files in a targeted way (grep, line ranges); do not re-read a file.
- Run commands quietly; write long output to /tmp and read only the last lines or the errors.
- Never read Cargo.lock, LICENSE, target/ or generated IFC/DXF/GLB files; use `bimowl stats`,
  `wc` or `grep -c`.
- Final message to the user: at most 10 lines, Turkish: what was done, test status, commit
  hash, next step. Do not repeat code or file contents.

### main is always green
- Push to main only when `bash scripts/check.sh` is clean. No pull requests.
- Step done: check → commit → `git push origin main` → look at the CI result.

### Unfinished step
Before stopping because the context is nearly full or a problem cannot be solved:
- Green: commit + push main; mark the step "partial" in STATUS.
- Red: commit + push to `wip/<step>`; on main update only STATUS ("partial, code on wip/<step>").
- In both cases write a "Left" list in the handoff note.

### Handoff note (after every step, in STATUS.md, at most 8 lines)
```
### <step> — done|partial (<commit-hash>)
- What exists: <file/module> (<key function/type>), ...
- Next step will use: <interface/signature>
- Run: <one command>
- Decision: <if any; lasting ones also in DECISIONS.md>
- Open: <if any>
- Left: <only for a partial step>
```

### STATUS.md upkeep
- STATUS keeps only the phase table, the current phase's step table, the LAST 3 handoff notes
  and "Tried and rejected" (max 5 lines: what did not work + why).
- Older handoff notes move to docs/history/<phase>.md; a finished phase's step table too.
- The last step of every phase is the "next phase plan": it writes docs/steps/<next-phase>/
  step files from docs/PROJECT.md §5 and sets up the STATUS table.

### DECISIONS.md
- One line each: `D-NNN | date | step | decision | reason`.
- A changed decision is not deleted; "→ changed by D-MMM" is appended.
- Over 60 lines: move changed decisions to docs/history/decisions-archive.md.

### Reports
- At every phase end (required), after every 4 completed steps, or when the user asks for "rapor".
- docs/reports/YYYY-MM-DD-<phase>-<interim|phase-end>.md, at most 40 lines, in the
  docs/reports/TEMPLATE.md format. The report is part of the step that triggers it, same push.

### External tools (D-003, D-010)
- Before adding a dependency: licence must be MIT/BSD/Apache-2.0/ISC/MPL-2.0/LGPL (no GPL or
  AGPL-incompatible code in-process), it must work offline, and it needs a DECISIONS.md line
  that names the fallback if it breaks.
- Versions are pinned (Cargo.lock is committed). Upgrades are their own step and must keep the
  golden outputs identical or explain every difference.

### Language
- Everything in the repo is English: code, comments, commits, docs, STATUS, handoff notes,
  decisions, step files and reports (D-008). Chat with the user is Turkish.

### Licence header
- Every source file starts with `// SPDX-License-Identifier: AGPL-3.0-or-later` and
  `// Copyright (C) 2026 Mustafa Keceli` (`#` comments in scripts). See NOTICE.md (D-004).

## Current phase
Phase 19 — Rooms, doors and gardens one can use (a way to every door, doors where one means them, steps of terraces, the walls of a room as sheets, works all round, large models on the page; D-187).
