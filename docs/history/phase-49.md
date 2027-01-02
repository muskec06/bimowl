# Phase 49

### phase-49/00-what-the-runs-met — done (HASH188)
- What exists: `bimowl_layout::share` (each room takes the uses of `--as` that suit it, one nobody takes is refused), `furnish … --anew --write` in place of what stands there (`take_out`; radiators and meters stay), hints for `type 3+1` and `lounger x2`
- Next step will use: `usable::stands` (`on.built`), `Trial` of bimowl-lint, `Around::windows`
- Run: `cargo run -q -p bimowl-cli -- furnish examples/villa living kitchen --as living,dining,kitchen --anew --write`
- Decision: none
- Open: `--anew` without `--write` is refused, one sees the lines by `furnish` of an empty room only
