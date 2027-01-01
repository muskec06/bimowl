<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# AGENTS.md — using bimowl as an agent

This file is for agents that *use* bimowl to design buildings. (Agents that develop bimowl
itself follow CLAUDE.md.) The full prompt with the language card is docs/AGENT-PROMPT.md.

## What bimowl is
A building is a short text model (`.bimowl`); the compiler derives IFC4, a GLB/SVG preview,
quantities, a budget and checks from it. The model is the single source of truth.

## Project layout
```
my-building/
  main.bimowl        # entry: building, grid, levels, types, templates, overrides
  floors/*.bimowl    # optional: imported with `import "floors/typical.bimowl"`
  brief.req          # the client's requirements (docs/BRIEF.md)
prices/local.prices  # a price book (docs/PRICEBOOK.md); prices are the user's own
```

## Stages of a new building
| Stage | Write | Check with |
| --- | --- | --- |
| Brief | `brief.req` (docs/BRIEF.md) | — |
| Massing | grid, levels, `massing <use> within … levels …` | `bimowl test .` (areas, height; the rest is `later`), `bimowl qto . --by use` |
| Frame | templates with columns, slabs, cores, stairs | `bimowl clash .` |
| Typical floor | `rooms in …`, walls, doors on one template | `bimowl check .` |
| Detail | the other levels, roof, overrides | `bimowl test . --final` |
`check` prints the stage and the levels still open until every level is laid out.

## The loop
| Step | MCP tool | Command | Clean when |
| --- | --- | --- | --- |
| Model valid | `check` | `bimowl check my-building` | `ok: …` with no errors (fix W05xx too) |
| Brief met | `test` | `bimowl test my-building` | `N passed, 0 failed` |
| Load path, pre-sizing | `structure` | `bimowl structure my-building` | `no warnings` |
| Rooms reach shafts | `services` | `bimowl services my-building` | `no warnings` (write `needs bath water, drain`) |
| No clashes | `clash` | `bimowl clash my-building` | `0 clashes` |
| Budget | `cost` | `bimowl cost my-building --prices p.prices` | total within the brief |
| When | `schedule` (CLI only) | `bimowl schedule my-building --prices p.prices -o plan.svg` | weeks and money (`work` lines in the book) |
| Finished? | `test` (`final`) | `bimowl test my-building --final` | last line `done: …`: check, brief and clash in one call; nothing more to run |
| Look at it | `preview` | `bimowl preview my-building --level L01` | — |
| Plans, sections | `draw` | `bimowl draw my-building --all -o plans` (`--section S1`, `--elevation north`; `--dxf` for CAD) | — |
| Read a foreign IFC4 | — | `bimowl import other.ifc --stats` | what was skipped and why (W06xx); every reading command takes the `.ifc` as its model |
| Deliver | `build` | `bimowl build my-building -o out.ifc --glb out.glb` (`--analytical frame.ifc` for the engineer) | — |
To weigh variants, write `option` blocks and run `compare` instead of editing back and forth.
Also: `qto` (quantities, `by` type/level/element), `stats` (counts, resolve time).

`forms` (`bimowl forms services`, `furniture`, `site`) prints the statement forms the language card leaves out.

Find and change things without reading whole files:
- `show` (`bimowl show my-building 'L05/column/*'`): kind, type, source `file:line:col`, its
  template/override, quantities.
- `where` (`bimowl where my-building main.bimowl:29`): what one line makes, per level.
- `edit` (`bimowl edit main.bimowl --line 29 --old '<line>' --new '<line>' [--line … --old … --new …] --check . --final`):
  replaces lines (by one or several) only if they still read `old`, all places or none, then runs
  check, or with `--final` `test --final`, in one call.
- `also` of `test`, `check` and `edit` (`--also "areas; heat --rooms; draw --level L00"`): these reports of the same
  model under the answer, one call in place of a row of them.
Every tool takes `json: true` where the command has `--json`.

MCP: `bimowl mcp --root <project dir>` (stdio); every path argument is relative to the root.

## Reading output
- `file:line:col severity CODE message` and an optional `hint:` line; `(×N)` = a template line
  failing on N levels. E00xx syntax, E01xx names/placement, W05xx geometry, E03xx/T0001 brief,
  E02xx/W02xx price book, C0001 clash, E09xx edit.
- Element ids: `<level>/<kind>/<name>`, e.g. `L03/wall/core.2`.

## Rules of thumb
- Edit templates, not copies of floors; use `override L05` for one floor.
- No raw coordinates: grid points (`B/2`), ranges (`A..D`), small offsets (`C/3+(400,-400)`).
- Partitions that cross beams need `height` up to the beam's underside; a stair needs a slab
  `void` on the level it climbs to.
- Prices are the user's: never invent a price book, ask for one.
