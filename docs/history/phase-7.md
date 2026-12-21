# Phase 7 history

### phase-7/01-parameters — done (3316cf4)
- What exists: crates/bimowl-core/src/lang/params.rs (`Params::{read, unused}`), parser.rs
  `parse_with`, `Cursor::{number, expr}`, resolve `load_with(entry, loader, sets)`, CLI `--set`
  (load.rs `read_sets`), MCP `set`; goldens lang/params, lang/err-params, resolve/params.
- Next step will use: parser.rs `Cursor::{anchor, number, expr}`; tower-30 now has `let bay`.
- Run: `cargo run -q -p bimowl-cli -- check examples/tower-30 --set bay=8700`
- Decision: D-052. Evals rerun: 15/15.
- Open: `--set` takes numbers only, not expressions.
