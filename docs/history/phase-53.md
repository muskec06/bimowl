# Phase 53

### phase-53/04-phase-end — done (HASH213)
- What exists: four passing runs (evals/runs/core-mend, core-stair), docs/reports/2027-01-02-phase-53-phase-end.md, docs/steps/phase-54
- Next step will use: docs/FORMS.md (`lifts`, `stairs`), crates/bimowl-core/src/lang/parser.rs (E0012, patterns of `remove`), crates/bimowl-cli/src/also.rs
- Run: `python3 scripts/eval.py core-stair`
- Decision: D-367; the pattern of `core-stair` takes `L01..L03:` as well, since storeys that are alike share a line
- Open: none of the runs says more than a direction

### phase-53/03-a-core-that-is-safe — done (HASH212)
- What exists: crates/bimowl-cli/src/mend.rs (`well`, `free`, `planned`, `written`), `edit::replace_all`, MCP tool `stairs`, task `core-mend` with a reference run; hints of W0566 and W0568 name the command
- Next step will use: `BIMOWL=<frozen> python3 scripts/eval-live.py prepare core-mend opus-1 …`; 53/04 = phase end with report (counter 0)
- Run: `bimowl stairs evals/start/residential-6 --mend`, `cargo test -p bimowl-cli --test snags a_bad_stair`
- Decision: D-366; W0542 already names side and hinge (`into …`), left as it is
- Open: cores not written as one `loop` of four grid points get the size only; a lift is not placed

### phase-53/02-changes-across-files — done (52530ce)
- What exists: crates/bimowl-cli/src/edit.rs (`asked`, `replaced`, `rename`, `told_apart`); `resolve::swap_words`; MCP `edit` with "file" in `edits`; `bw read` numbers lines
- Next step will use: stairs' checks in crates/bimowl-lint (W0566, W0571, falls.rs), `steps` in resolve/rails.rs, examples/residential-6
- Run: `bimowl edit . --rename S22 S20`, `cargo test -p bimowl-cli --test snags one_edit`
- Decision: D-365
- Open: a brief or a price book that names the type is not changed

### phase-53/01-pictures-without-a-camera — done (358d184)
- What exists: `bimowl_geom::own::own` (cameras of a model without a `shot` line), `Display for Shot`, `shots --write`, `--also "shots … -o dir"`; a desk over 1000 is a closed counter (geom/furniture.rs, room.py)
- Next step will use: `edit` in crates/bimowl-cli/src/edit*.rs, `test --final`
- Run: `bimowl shots examples/x -o pics`, `cargo test -p bimowl-cli --test snags a_model_without`
- Decision: D-364
- Open: `board` still asks for a `shot` line; the plan symbol of a counter is that of a desk

### phase-53/00-stairs-at-the-first-go — done (c632c0e)
- What exists: `railing R11 round <region> as guard` (`Clause::Around`, `Draft::round`, resolve/rails.rs `trim`); `forms stairs`; `across` in clash.rs for round walls
- Next step will use: `shots` in crates/bimowl-cli, `frame`/`shot` lines of the model
- Run: `bimowl forms stairs`, `cargo test -p bimowl-cli --test snags a_guard`
- Decision: D-363
- Open: an edge that is an arc is kept whole; the hole has to be a region or `A/1 .. B/2`; winders stay out


## Phase 53 steps

| Step | File | Status |
| --- | --- | --- |
| 00 Stairs at the first go | 00-stairs-at-the-first-go.md | done |
| 01 Pictures without a camera | 01-pictures-without-a-camera.md | done |
| 02 Changes across files | 02-changes-across-files.md | done |
| 03 A core that is safe | 03-a-core-that-is-safe.md | done |
| 04 Phase end | 04-phase-end.md | done |
