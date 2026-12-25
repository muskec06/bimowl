# Phase 14 history

### phase-14/01-fewer-round-trips — done (c529cc8)
- What exists: `edit` with many places in one call, all or none, lines counted as before the call, a line that moved ≤ 15 lines is found (`swaps`, `place` in crates/bimowl-cli/src/main.rs; `edits` in the MCP tool), `--final` ends it with `test --final`
- docs/AGENT-PROMPT.md: write whole → `test --final` → one `edit` for all it lists; scripts/ifc-validate.py takes three models at a time
- Runs `*-4`: office-frame 4 and 4 calls (19 to 21 before), office-interior 14 and 17 (36 to 90), flat-interior 14 and 21 (31 to 45); all six designs complete, two of Haiku fail by the name of one type
- Next step will use: `footing`, W0550 in crates/bimowl-structure/src/presize.rs, examples/*/main.bimowl
- Run: `python3 scripts/eval.py office-frame`
- Decision: D-148
- Open: a type of one's own that does not keep the word of its shape could be said by `check`

### phase-14/02-foundations-in-the-examples — done (d8d0968)
- What exists: pads and strips under the beams of their level, none on a raft (`contains`, `wall_ends` in crates/bimowl-core/src/resolve/footings.rs), strips end at rafts; foundations in house, office, residential-6, school, courtyard, podium-tower, round-tower; `soil::bare` also knows the footings of a foreign IFC
- Next step will use: `people` lines, `bimowl_services::rooms`, runs
- Run: `target/debug/bimowl structure examples/round-tower`
- Decision: D-149
- Open: footings beside a cellar at their own depth, stepped slopes, punching (moved to 06)

### phase-14/03-loads-of-services — done (e3e3dbb)
- What exists: `demand <use> air|water|drain|power N per person|m2|room|<furniture>` (model `Demand`, `Project::persons`), `rule duct|pipe speed max N [for T]`, crates/bimowl-services/src/loads.rs (`takes`, `carried`, `flows`, W0552)
- Next step will use: price book lines and `qto` rows per level (bimowl-cost `amount`)
- Run: `cargo run -q -p bimowl-cli -- services examples/office`
- Decision: D-150 (loads add up by the room a run serves and the shaft that feeds it; no default values)
- Open: pressure loss, circuits and heating load stay out; devices are counted by `per room`, not placed

### phase-14/04-schedule — done (8ba5599)
- What exists: crates/bimowl-schedule (`schedule`, `Schedule { works, tasks, week, left, stands }`, `money`, `stands`, svg.rs), bimowl-cost `Share`/`shares`, price book `work` lines and `week`, `preview --week N`
- Next step will use: `Pitched` of bimowl-geom (roof.rs) for round roofs, `Curtain` for screens
- Run: `cargo run -q -p bimowl-cli -- schedule examples/tower-30 --prices examples/sample.prices`
- Decision: D-151 (the order of works is in the price book; line of balance, one crew per work)
- Open: no tool of `mcp` for it yet; no holidays, no levelling of crews; the sums equal those of `cost`

### phase-14/05-cladding-and-domes — done (fd93fc5)
- What exists: `Pitch.curve` (`Curve::Vault|Dome`) as strips of planes in bimowl-geom roof.rs, `Clause::Out`, `loop A/1 .. D/3 out 600`, `Curtain.blades` (`fins`, `louvres`), `frames::screen`, `Types::screen`; tests/fixtures/hall in all script checks
- Next step will use: `Climb`, `access::Raster`, `people::Traffic`
- Run: `cargo run -q -p bimowl-cli -- preview tests/fixtures/hall -o /tmp/hall.svg`
- Decision: D-152 (flat faces of 10 degrees, upright thickness; a screen is its blades)
- Open: no voids in round roofs; brackets of a facade are not modelled; faces of a dome are not read back from IFC

### phase-14/06-loose-ends — done (70649b7)
- What exists: W0553 (`access::through`), W0554 (`over_steps`, `rule stair headroom min`), `people::Press` (persons a metre of stair), every open line of phase 13 answered in docs/history/phase-13.md
- Next step will use: scripts/eval-live.py, docs/reports/TEMPLATE.md
- Run: `cargo run -q -p bimowl-cli -- people examples/tower-30`
- Decision: D-153
- Open: footings at two depths, punching, the floor on a raft (phase-16/02)

### phase-14/07-phase-end — done (2f197a7)
- What exists: agent task hall-new with a reference and two live runs, second runs of wing-new, report, docs/steps/phase-15/
- Next step will use: `Home`-like grouping by the dot in bimowl-lint limits.rs, `qto --by use`
- Run: `python3 scripts/eval.py hall-new`
- Decision: D-154, D-155 (order of phases 15 and 16)
- Open: docs/RELEASE.md (owner); AutoCAD and Revit trials (owner)

## Phase 14 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-fewer-round-trips](../steps/phase-14/01-fewer-round-trips.md) | done | c529cc8 |
| [02-foundations-in-the-examples](../steps/phase-14/02-foundations-in-the-examples.md) | done | d8d0968 |
| [03-loads-of-services](../steps/phase-14/03-loads-of-services.md) | done | e3e3dbb |
| [04-schedule](../steps/phase-14/04-schedule.md) | done | 8ba5599 |
| [05-cladding-and-domes](../steps/phase-14/05-cladding-and-domes.md) | done | fd93fc5 |
| [06-loose-ends](../steps/phase-14/06-loose-ends.md) | done | 70649b7 |
| [07-phase-end](../steps/phase-14/07-phase-end.md) | done | 2f197a7 |
