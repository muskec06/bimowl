# Phase 28 history

### phase-28/01-what-the-runs-met — done (89e9cc5)
- What exists: `waste::{under, loose}` (metres of waste over each room, stubs under 300 mm left out, ceilings lower than need be), `Seen.long`, `Seen.from`; the note of `check` has the drop; `works` says where a door was and sums pipes by what they carry (`gone`, `listed`)
- Next step will use: `bimowl_points::points`, `bimowl_homes::homes`
- Run: `cargo test -p bimowl-cli --test cli waste_in_sight`
- Open: crowded sizes of pipes on plans go to 28/04

### phase-28/02a-circuits — done (89e9cc5)
- What exists: crate `bimowl-power` (`circuits`, `Found`, `Board`, `Circuit`, `LIGHTS`, `SOCKETS`), `bimowl circuits [--json]` in bimowl-cli/src/circuits.rs, shape `fuseboard` (IfcElectricDistributionBoard)
- Next step will use: `fill` and the two numbers; `StmtKind` of `rule … max` in lang/parser.rs near line 1806; assets/rules
- Run: `bimowl circuits examples/villa` (14 circuits), `cargo test -p bimowl-power`
- Decision: D-243
- Open: the villa has the only `fuseboard` of the examples

### phase-28/02b-how-much-a-circuit-takes — done (b3d74ea)
- What exists: `rule circuit lights|sockets max N [for <use>]` (`StmtKind::Circuit`, `Services::{lights, sockets}`), `fill` in bimowl-power takes a limit for each room
- Next step will use: `Board.circuits`, `When` of `rule … from N storeys` as the pattern for `from 50 m2`, assets/rules
- Run: `cargo test -p bimowl-power`
- Decision: article 52 is read now (mevzuat.gov.tr, whole): 9 lights and 7 sockets are its numbers, `rules tr` has them
- Open: it asks for two circuits of lights in a home; we make one where one is enough (02c)

### phase-28/02c-circuits-by-area — done (4cbedc4)
- What exists: `rule circuit lights min 2`, `rule circuit count min 4 [from 50 m2]` (`StmtKind::Circuits`, `Services::circuits`), `divide` and `warnings` (W0596) in bimowl-power, `Board.{home, area, count}`; pack `rules de`; `furnish <hall> --with fuseboard`
- Next step will use: `Found.points`, `Circuit.{rooms, points}` in the order they are walked, `Board.at`; ways as in bimowl-pipes/src/way.rs
- Run: `cargo test -p bimowl-power`, `bimowl circuits tests/fixtures/flats-40`
- Decision: D-244
- Open: DIN 18015-2 known from a table of Hager only; socket counts of EİTY 52(c)viii are not checked where `points` takes one away

### phase-28/03-ways-of-cables — done (be81cd0)
- What exists: `bimowl_pipes::{Cables, Wired}` (the lattice of the pipes for cables), `bimowl_power::ways` (`Way.{length, far, on, lost}`, `On.{level, branches, length}`), `Kind::Cable` in `qto`, `cost` and `changes`, metres in `bimowl circuits`
- Next step will use: `ways(p, g, &found)[board][circuit].on[..].branches`, `Board.name()`, `draw::risers` for a diagram, `Point.at`
- Run: `cargo test -p bimowl-power`, `bimowl circuits examples/villa`
- Decision: D-245
- Open: cables have no body in the GLB; with `works` the takeoff leaves them out till 05; sample.prices has no price for them

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](../steps/phase-28/01-what-the-runs-met.md) | done | 89e9cc5 |
| [02a-circuits](../steps/phase-28/02a-circuits.md) | done | 89e9cc5 |
| [02b-how-much-a-circuit-takes](../steps/phase-28/02b-how-much-a-circuit-takes.md) | done | b3d74ea |
| [02c-circuits-by-area](../steps/phase-28/02c-circuits-by-area.md) | done | 4cbedc4 |
| [03-ways-of-cables](../steps/phase-28/03-ways-of-cables.md) | done | be81cd0 |
| [04-sheets-for-the-electrician](../steps/phase-28/04-sheets-for-the-electrician.md) | done | ed2d194 |
| [05-circuits-in-ifc-and-works](../steps/phase-28/05-circuits-in-ifc-and-works.md) | done | 4ba3434 |
| [06-phase-end](../steps/phase-28/06-phase-end.md) | done | 8bae22c |

### phase-28/04-sheets-for-the-electrician — done (ed2d194)
- What exists: `draw --level L --power` (kind 13, sheets 2xx) and `--boards` (kind 14, 9xx), crates/bimowl-draw/src/power.rs (`levels`, `draw`, `boards`, `told`), `For::{Building, Services, Power}`, layer E-LITE-SWCH, both in `--all` where a board is written
- Next step will use: `ways` and its `Way.on`, bimowl-ifc/src/points.rs, `bimowl_changes::works`
- Run: `cargo test -p bimowl-draw --test power`, `bimowl draw examples/villa --level L00 --power --tell`
- Decision: D-246
- Open: flats-40 takes 13 s for one sheet in a debug build

### phase-28/05-circuits-in-ifc-and-works — done (4ba3434)
- What exists: IfcDistributionSystem for each board and IfcDistributionCircuit for each circuit (crates/bimowl-ifc/src/power.rs), `bimowl_changes::electric::{between, Electric, Fed}`, `works` with a part "for the electrician" and new cable in its takeoff, `Way.drops`
- Seen: villa has 14 circuits in one system; the bath of `refit-pipes` asks for 3 lights, 2 sockets, 2 switches and 21 m of cable once a board is written
- Next step will use: scripts/eval-live.py, tasks `house-power` (new) and `refit-pipes`
- Run: `cargo test -p bimowl-changes --test works electrician`
- Decision: D-247
- Open: cable that comes down is not counted; an import of ours does not read circuits back

### phase-28/06-phase-end — done (8bae22c)
- What exists: task `house-power` with its reference run; runs opus-1, sonnet-1 of it and opus-4, sonnet-4 of `refit-pipes` (clean after 32, 30, 18 and 112 calls); docs/steps/phase-29; docs/reports/2026-12-29-phase-28-phase-end.md
- Next step will use: `bimowl_power::{ways, warnings}`, `not_again` and `waste_seen` in bimowl-cli/src/main.rs
- Run: `python3 scripts/eval.py house-power`
- Decision: D-248
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md
