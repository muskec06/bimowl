# bimowl

**BIM as code, built for AI agents.** Describe a building in a short text model; bimowl
compiles it into IFC, drawings, quantities and a cost estimate.

> Status: phases 0 to 11 are done, 12 (making it presentable) has begun. From the model come
> IFC4, GLB, dimensioned plans, sections and elevations (SVG, DXF; DWG through a converter you
> have), quantities, a budget, checks against a brief, clashes, a load take-down with rules of
> thumb, main ducts, pipes and trays, and pictures by Blender. Agents drive it through MCP or a shell; how well they do is
> measured [below](#agent-evals).
>
> Not tried yet: our IFC in Revit or Archicad, our DWG in AutoCAD (three DXF plans opened in AutoCAD
> 2024), our GLB in Twinmotion, D5 or Lumion, and IFC files from commercial programs in our reader.
> Prices in the examples are made up. No engineering sign-off. Plan: [docs/STATUS.md](docs/STATUS.md).

## Examples

Numbers below are written by `scripts/readme-numbers.py` from `bimowl stats` and checked on
every build.

<!-- numbers:start -->
| Example | Levels | Elements | Source lines (files) | Largest kinds |
| --- | ---: | ---: | ---: | --- |
| [house](examples/house) | 3 | 45 | 76 (1) | 16 walls, 11 windows, 7 spaces |
| [office](examples/office) | 3 | 135 | 98 (1) | 51 beams, 24 columns, 19 walls |
| [residential-6](examples/residential-6) | 7 | 757 | 171 (4) | 145 walls, 127 beams, 90 columns |
| [courtyard](examples/courtyard) | 6 | 1,684 | 272 (1) | 570 beams, 340 columns, 266 windows |
| [podium-tower](examples/podium-tower) | 16 | 1,254 | 181 (1) | 560 beams, 357 columns, 149 walls |
| [round-tower](examples/round-tower) | 21 | 751 | 118 (1) | 280 columns, 200 walls, 82 doors |
| [tower-30](examples/tower-30) | 32 | 5,020 | 149 (1) | 2,460 beams, 1,488 columns, 518 walls |
<!-- numbers:end -->

## Why

- BIM tools are expensive and built for people clicking in a GUI. Agents need a small, exact
  text interface and fast, located feedback.
- A building is mostly repetition. Thirty storeys should be one typical floor plus the
  exceptions, placed on a grid — not thousands of coordinates.
- Drawings, quantities and cost should come from one model, so they cannot disagree.

## Pipeline

```
brief → .bimowl text model → semantic model → IFC4 / GLB
                                            → plans, sections (SVG, DXF)
                                            → quantities → cost
                                            → checks (brief as tests, clash, lint)
```

A taste of the language ([docs/LANGUAGE.md](docs/LANGUAGE.md)):

```
building "Sample Tower"
grid x A..F every 7500
grid y 1..4 every 6000
level L00 at 0 use typical
levels L01..L28 from 4500 step 3200 use typical

template typical
  column C60 at */*
  slab S25 within A/1 .. F/4
  wall CW along 1, 4
  window F15 on 1 between A and F each bay count 3

override L01..L10
  replace column at */* with C80
```

```
bimowl check examples/tower-30    # diagnostics + one summary line
bimowl stats examples/tower-30    # counts per kind and level, resolve time
bimowl build examples/tower-30 -o tower.ifc --glb tower.glb
bimowl build examples/tower-30 --analytical frame.ifc   # nodes, members, loads for an engineer
bimowl build examples/tower-30 -o tower.ifc     # to link in Revit: docs/REVIT.md
bimowl build examples/tower-30 --glb tower.glb   # for Twinmotion, D5, Lumion, Blender: docs/RENDERERS.md
bimowl preview examples/tower-30 -o tower.svg [--level L05 | --site | --shot plaza]
bimowl render examples/house --shot garden --draft   # picture by Blender (installed separately)
bimowl render examples/house --shot evening          # `mood dusk` on the shot: evening sky, lamps on, wet ground
bimowl render examples/house --shot living           # a room, dressed for the picture; --bare shows the model only
bimowl render examples/house --path tour --draft --estimate       # how long its film would take
bimowl assets fetch                              # CC0 textures and skies for render, into ~/.cache/bimowl
bimowl draw examples/tower-30 --all -o plans   # dimensioned floor plans as SVG on A3 sheets
bimowl draw examples/office --level L00 --services  # ducts, pipes and trays over the plan in grey
bimowl furnish examples/house             # a first furniture layout for every room; --write puts it in
bimowl qto tests/fixtures/catalogue --by product  # real products: maker, code, price, your own glTF file
bimowl render examples/house --shot living --style japandi  # six styles for floors, walls and furniture
bimowl draw examples/house --level L00 --colour warm  # coloured plan for a brochure; also fresh, grey
bimowl render examples/house --plan L00 -o plan.png  # the same as a picture, by Blender
bimowl render examples/house --shot living --finish fast     # optional: through your own Google Gemini, paid by you (docs/FINISH.md)
bimowl draw examples/house --level L00 --dxf    # the same plan as layered DXF (R2000)
bimowl draw examples/house --all --dwg          # as DWG, by a converter you have installed: docs/AUTOCAD.md
bimowl draw examples/house --level L00 --lisp   # AutoLISP: draws and updates it in an open drawing
bimowl draw examples/house --elevation north    # also --section S1 (declared in the model)
bimowl import other.ifc --stats               # what bimowl understands of a foreign IFC4 file
bimowl qto other.ifc                          # check, cost, clash, draw, … take an .ifc too
bimowl test examples/tower-30     # check the model against examples/tower-30/brief.req
bimowl structure examples/tower-30   # what everything rests on, and gaps in the load path
bimowl services examples/residential-6     # which shaft each wet room is on, and rooms that reach none
bimowl structure examples/residential-6 --loads   # rough unfactored load per column, for pre-sizing
bimowl clash examples/tower-30    # solids that overlap beyond joins and bearing
bimowl show examples/tower-30 'L05/column/*'   # where an element comes from, its quantities
bimowl where examples/tower-30 main.bimowl:59   # what one source line makes
bimowl qto examples/tower-30      # quantities per kind and type (--by level|element, --json)
bimowl facade examples/tower-30   # outer walls by side: area, share of glass, cladding
bimowl compare examples/tower-30  # the model and its `option` blocks side by side
bimowl cost examples/tower-30 --prices examples/sample.prices --xlsx budget.xlsx   # sample prices
```

Try it in the browser, nothing to install: <https://muskec06.github.io/bimowl/>. Buildings with pictures, plans and
numbers: <https://muskec06.github.io/bimowl/gallery.html>. A first house step by step, the language and all
messages: <https://muskec06.github.io/bimowl/docs/> ([docs/TUTORIAL.md](docs/TUTORIAL.md)).

The same program runs in a web page, with its files in memory and no server: docs/WEB.md. `bash scripts/site.sh` builds a
page with the text on one side and the building in 3D, its plans, quantities and brief on the other.

Agents can drive the same commands through MCP (stdio): `bimowl mcp --root <project dir>`
serves `check`, `test`, `clash`, `structure`, `services`, `forms`, `furnish`, `qto`, `cost`, `compare`, `stats`, `show`, `where`, `edit`, `draw`, `build`
and `preview` as tools with
the same short output; paths must stay inside the root. Client config:
`{"mcpServers": {"bimowl": {"command": "bimowl", "args": ["mcp", "--root", "."]}}}`.
Agents start from [AGENTS.md](AGENTS.md); the system prompt with a tested language card is
[docs/AGENT-PROMPT.md](docs/AGENT-PROMPT.md) (~2,442 estimated tokens, `python3 scripts/prompt-size.py`).

## Agent evals
Recorded sessions replayed against the current build (docs/EVALS.md): hand-written
reference runs, and live runs of Claude Haiku and Sonnet as Claude Code subagents that may
only call `./bw` (bimowl commands plus read/write). Table written by `python3 scripts/eval.py --readme`.
<!-- evals:start -->
| Task | Agent | Runs | Success | Median tool calls | Median tokens |
| --- | --- | ---: | ---: | ---: | ---: |
| facade-new | claude haiku (subagent) | 1 | 1/1 | 7 | 87,459 |
| facade-new | claude sonnet (subagent) | 1 | 1/1 | 12 | 73,714 |
| facade-new | reference (hand-written) | 1 | 1/1 | 4 | 3,291 (est.) |
| flat-interior | claude haiku (subagent) | 3 | 1/3 | 31 | 133,077 |
| flat-interior | claude sonnet (subagent) | 3 | 1/3 | 31 | 75,865 |
| flat-interior | reference (hand-written) | 1 | 1/1 | 6 | 4,771 (est.) |
| house-clash | claude haiku (subagent) | 1 | 1/1 | 7 | 67,823 |
| house-clash | claude sonnet (subagent) | 1 | 1/1 | 5 | 65,771 |
| house-clash | reference (hand-written) | 1 | 1/1 | 5 | 2,708 (est.) |
| house-new | claude haiku (subagent) | 1 | 1/1 | 5 | 68,084 |
| house-new | claude sonnet (subagent) | 1 | 1/1 | 5 | 64,581 |
| house-new | reference (hand-written) | 1 | 1/1 | 4 | 2,748 (est.) |
| office-frame | claude haiku (subagent) | 3 | 2/3 | 14 | 83,109 |
| office-frame | claude sonnet (subagent) | 3 | 1/3 | 19 | 77,884 |
| office-frame | reference (hand-written) | 1 | 1/1 | 6 | 4,160 (est.) |
| office-interior | claude haiku (subagent) | 3 | 0/3 | 41 | 108,510 |
| office-interior | claude sonnet (subagent) | 3 | 1/3 | 36 | 81,022 |
| office-interior | reference (hand-written) | 1 | 1/1 | 7 | 5,365 (est.) |
| office-new | claude haiku (subagent) | 1 | 1/1 | 22 | 90,113 |
| office-new | claude sonnet (subagent) | 1 | 1/1 | 5 | 67,869 |
| office-new | reference (hand-written) | 1 | 1/1 | 8 | 4,326 (est.) |
| office-services | claude haiku (subagent) | 2 | 2/2 | 19 | 108,299 |
| office-services | claude sonnet (subagent) | 2 | 1/2 | 23.5 | 81,606 |
| office-services | reference (hand-written) | 1 | 1/1 | 7 | 5,657 (est.) |
| podium-new | claude haiku (subagent) | 3 | 0/3 | 48 | 158,526 |
| podium-new | claude sonnet (subagent) | 3 | 2/3 | 21 | 91,502 |
| podium-new | reference (hand-written) | 1 | 1/1 | 4 | 4,346 (est.) |
| residential-budget | claude haiku (subagent) | 1 | 1/1 | 9 | 66,822 |
| residential-budget | claude sonnet (subagent) | 1 | 1/1 | 8 | 65,588 |
| residential-budget | reference (hand-written) | 1 | 1/1 | 6 | 3,136 (est.) |
| residential-sales | claude haiku (subagent) | 1 | 1/1 | 15 | 83,235 |
| residential-sales | claude sonnet (subagent) | 1 | 1/1 | 21 | 74,750 |
| residential-sales | reference (hand-written) | 1 | 1/1 | 7 | 3,884 (est.) |
| shapes-new | claude haiku (subagent) | 2 | 0/2 | 59.5 | 136,640 |
| shapes-new | claude sonnet (subagent) | 2 | 2/2 | 19 | 81,600 |
| shapes-new | reference (hand-written) | 1 | 1/1 | 4 | 3,603 (est.) |
| tower-columns | claude haiku (subagent) | 1 | 1/1 | 6 | 70,566 |
| tower-columns | claude sonnet (subagent) | 1 | 1/1 | 12 | 67,325 |
| tower-columns | reference (hand-written) | 1 | 1/1 | 4 | 2,869 (est.) |
| tower-storeys | claude haiku (subagent) | 1 | 1/1 | 7 | 69,116 |
| tower-storeys | claude sonnet (subagent) | 1 | 1/1 | 10 | 67,543 |
| tower-storeys | reference (hand-written) | 1 | 1/1 | 4 | 2,899 (est.) |

- claude haiku (subagent): 13/24 runs pass, median 20 tool calls, median 96,841 tokens per task.
- claude sonnet (subagent): 16/24 runs pass, median 19 tool calls, median 77,537 tokens per task.
- reference (hand-written): 14/14 runs pass, median 5.5 tool calls, median 3,744 tokens per task.

Tokens marked est. are bytes / 4 of prompt, messages, tool arguments and results. Subagent totals are reported by Claude Code and include the subagent's own system prompt and tool definitions, so most of them is fixed overhead.
<!-- evals:end -->

## Principles

- The text model is the single source of truth; every other file is an output.
- You bring the agent: bimowl is an engine and a tool set, not a hosted AI service.
- Open standards in and out: IFC, DXF, glTF.
- No engineering sign-off: structural analysis and stamped drawings stay with engineers.

## Development

```
bash scripts/setup.sh    # once per session
bash scripts/check.sh    # fmt + clippy + tests
```

Rules for AI-assisted development are in [CLAUDE.md](CLAUDE.md); the plan is in
[docs/PROJECT.md](docs/PROJECT.md).

## Licence

AGPL-3.0-or-later, Copyright (C) 2026 Mustafa Keceli. Commercial licensing is available from
the copyright holder; the name "bimowl" is reserved. See [NOTICE.md](NOTICE.md).
