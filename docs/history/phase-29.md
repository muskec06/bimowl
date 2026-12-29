# Phase 29 history

### phase-29/01-what-the-runs-met — done (17a1d05)
- What exists: `rule circuit cable max <mm>` (`Services::cable`, W0597 in `bimowl_power::warnings`), `circuits::told` for `test --final`, `not_again` in bimowl-cli/src/main.rs, hint `socket x2`
- Seen: the washer of a flat is 16.7 m from its board by hand and by W0597; `furnish` near the shaft gained nothing (7.4 m before and after) and was taken out again
- Next step will use: `Services::needs`, `bimowl_core::model::Services`, the air of `bimowl-heat`, windows of bimowl-lint
- Run: `cargo test -p bimowl-power a_board`, `cargo test -p bimowl-cli --test cli a_finished`
- Open: agents still look at `circuits` and every plan after each change
