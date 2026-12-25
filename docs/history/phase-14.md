# Phase 14 history

### phase-14/01-fewer-round-trips — done (c529cc8)
- What exists: `edit` with many places in one call, all or none, lines counted as before the call, a line that moved ≤ 15 lines is found (`swaps`, `place` in crates/bimowl-cli/src/main.rs; `edits` in the MCP tool), `--final` ends it with `test --final`
- docs/AGENT-PROMPT.md: write whole → `test --final` → one `edit` for all it lists; scripts/ifc-validate.py takes three models at a time
- Runs `*-4`: office-frame 4 and 4 calls (19 to 21 before), office-interior 14 and 17 (36 to 90), flat-interior 14 and 21 (31 to 45); all six designs complete, two of Haiku fail by the name of one type
- Next step will use: `footing`, W0550 in crates/bimowl-structure/src/presize.rs, examples/*/main.bimowl
- Run: `python3 scripts/eval.py office-frame`
- Decision: D-148
- Open: a type of one's own that does not keep the word of its shape could be said by `check`
