# bimowl

**A building as a short text.** You, or an AI agent, write what the building is; bimowl makes the 3D model, the plans, the
quantities, the budget and the IFC file from it, and says what does not fit.

[![A tower on a podium at dusk, rendered from a text of less than 200 lines](https://muskec06.github.io/bimowl/gallery/readme-podium-tower-evening.webp)](https://muskec06.github.io/bimowl/gallery.html)

**[Try it in your browser](https://muskec06.github.io/bimowl/)**, nothing to install ·
[Your first house in seven steps](https://muskec06.github.io/bimowl/docs/) ·
[Gallery](https://muskec06.github.io/bimowl/gallery.html)

```bimowl
building "Sample Tower"
grid x A..F every 7500
grid y 1..4 every 6000
level L00 at 0 use typical
levels L01..L09 from 4500 step 3200 use typical

type column C60 section 600x600 material concrete
type column C80 section 850x850 material concrete
type slab S25 thickness 250 material concrete

template typical
  column C60 at */*
  slab S25 within A/1 .. F/4

override L00..L03
  replace column at */* with C80
```

That is ten storeys. Everything stands on a grid and a level, nobody types a coordinate, and one storey is written once.

## Who it is for

- **Agents** that design buildings: small text in, short located messages out, and a brief that is a test
  (`require height <= 100 m`). They drive it through MCP or a shell.
- **People who write** rather than draw: architects who like text, teachers, tool makers.
- Not for finished construction drawings, and not for a building someone must sign for: see [the limits](#limits).

## What comes out

| | |
| --- | --- |
| Model | IFC4, GLB, a 3D view in the browser |
| Drawings | dimensioned plans, sections, elevations: SVG, DXF, AutoLISP; coloured plans; DWG through a converter you install |
| Numbers | quantities, areas by use, facade shares, a budget from your price book (CSV, XLSX) |
| Checks | geometry that does not fit, clashes, the brief, rooms without a door, furniture in the way, load path and rules of thumb |
| Pictures | outside and inside, through Blender if you install it |

## Install

There is no release yet. With [Rust](https://rustup.rs) 1.88 or later:

```bash
cargo install --git https://github.com/muskec06/bimowl bimowl-cli
```

It is one file without dependencies. Then, in a folder of your own:

```bash
bimowl check examples/house
```

```bash
bimowl build examples/house -o house.ifc --glb house.glb
```

(`examples` is in this repository.) An agent takes it as an MCP server:
`{"mcpServers": {"bimowl": {"command": "bimowl", "args": ["mcp", "--root", "."]}}}`; paths stay inside the root. Agents start
from [AGENTS.md](AGENTS.md); a system prompt with a tested language card is in
[docs/AGENT-PROMPT.md](docs/AGENT-PROMPT.md) (~2,442 estimated tokens, `python3 scripts/prompt-size.py`).

## Examples

Written by `scripts/readme-numbers.py` from `bimowl stats` and checked on every build. Each has a brief it meets.

<!-- numbers:start -->
| Example | Levels | Elements | Source lines (files) | Largest kinds |
| --- | ---: | ---: | ---: | --- |
| [house](examples/house) | 3 | 60 | 86 (1) | 17 walls, 11 windows, 9 railings |
| [office](examples/office) | 3 | 156 | 113 (1) | 51 beams, 24 columns, 19 walls |
| [residential-6](examples/residential-6) | 7 | 788 | 200 (4) | 163 walls, 116 beams, 107 doors |
| [courtyard](examples/courtyard) | 6 | 1,780 | 288 (1) | 570 beams, 340 columns, 266 windows |
| [podium-tower](examples/podium-tower) | 16 | 1,566 | 208 (1) | 560 beams, 357 columns, 254 walls |
| [round-tower](examples/round-tower) | 21 | 998 | 135 (1) | 280 columns, 220 walls, 162 doors |
| [school](examples/school) | 4 | 690 | 198 (1) | 174 beams, 118 windows, 105 columns |
| [bend](examples/bend) | 5 | 1,117 | 346 (3) | 361 pieces, 183 walls, 124 spaces |
| [villa](examples/villa) | 3 | 189 | 237 (2) | 87 pieces, 27 walls, 17 spaces |
| [timber-house](examples/timber-house) | 3 | 149 | 156 (1) | 52 pieces, 16 walls, 14 beams |
| [tower-30](examples/tower-30) | 32 | 6,152 | 149 (1) | 2,542 beams, 1,488 columns, 1,073 walls |
<!-- numbers:end -->

The largest model of the tests is [flats-40](tests/fixtures/flats-40): 40 storeys of furnished flats. How long it takes, by
`python3 scripts/readme-numbers.py --times`:

<!-- times:start -->
| Model | Elements | Source lines | `check` | `build` (IFC) | `qto` | `clash` | `draw --all` | Most memory |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| tower-30 | 6,152 | 149 | 0.49 s | 0.19 s | 0.06 s | 0.07 s | 2.16 s | 124 MB |
| flats-40 | 20,243 | 149 | 1.19 s | 1.21 s | 0.41 s | 0.42 s | 7.90 s | 305 MB |

One thread, Intel(R) Xeon(R) Processor @ 2.10GHz, the best of three.
<!-- times:end -->

## How well agents do

14 tasks, from a clash to repair in a house to a mixed building with a tower from its brief alone. A run passes when the model has no errors, meets
the brief, has no clashes and stayed within the calls allowed. Recorded sessions, replayed against the current build
([docs/EVALS.md](docs/EVALS.md) has each task, also the ones that fail):

<!-- evals:start -->
- claude haiku (subagent): 13/40 runs pass, median 15.5 tool calls, median 101,868 tokens per task.
- claude opus (subagent): 24/68 runs pass, median 33.5 tool calls, median 97,254 tokens per task.
- claude sonnet (subagent): 47/106 runs pass, median 21.5 tool calls, median 86,124 tokens per task.
- reference (hand-written): 38/38 runs pass, median 4 tool calls, median 4,368 tokens per task.
<!-- evals:end -->

Small samples, one to three runs of a task: they show where it breaks, not a rate to rely on.

## Limits

- **No engineering.** Structural and service checks are geometry and rules of thumb for early sizes. Nothing here replaces
  an engineer or a building inspection. Light is held against formulas and, in one plain
  room, against Radiance ([docs/LIGHT.md](docs/LIGHT.md)).
- **Not tried:** our IFC in Revit or Archicad (it is checked with IfcOpenShell and against what Revit's importer reads), our DWG in
  AutoCAD, our GLB in Twinmotion, D5 or Lumion, IFC files of commercial programs in our reader. Three DXF plans were
  opened in AutoCAD 2024.
- **Cannot say yet:** free forms, doors and windows in leaning walls, voids in pitched and round roofs.
- Prices in the examples are made up.
- Before 1.0 the language may still change; [CHANGELOG.md](CHANGELOG.md) says what 0.1 promises.

## More of what it does

```
bimowl check examples/tower-30    # diagnostics + one summary line
bimowl stats examples/tower-30    # counts per kind and level, resolve time
bimowl build examples/tower-30 -o tower.ifc --glb tower.glb
bimowl build examples/tower-30 --analytical frame.ifc   # nodes, members, loads for an engineer
bimowl build examples/tower-30 -o tower.ifc     # to link in Revit: docs/REVIT.md
bimowl build examples/tower-30 --glb tower.glb   # for Twinmotion, D5, Lumion, Blender: docs/RENDERERS.md
bimowl preview examples/tower-30 -o tower.svg [--level L05 | --site | --shot plaza] [--services]
bimowl render examples/house --shot garden --draft   # picture by Blender (installed separately)
bimowl render examples/house --shot evening          # `mood dusk` on the shot: evening sky, lamps on, wet ground
bimowl render examples/house --shot living           # a room, dressed for the picture; --bare shows the model only
bimowl render examples/house --path tour --draft --estimate       # how long its film would take
bimowl assets fetch                              # CC0 textures and skies for render, into ~/.cache/bimowl
bimowl draw examples/tower-30 --all -o plans   # dimensioned floor plans as SVG on A3 sheets
bimowl draw examples/villa --site        # the plot: garden, streets, neighbours, distances to its edges
bimowl draw examples/residential-6 --areas   # storeys with their parts numbered, what is built, floor ratio, units
bimowl draw examples/villa --detail EW       # an outer wall from footing to roof at 1:20, with its layers and U-values
bimowl draw examples/villa --detail W18      # sill, head and jamb of a type of window at 1:10
bimowl draw examples/villa --lists       # doors and windows by type, with pictures and numbers, and the rooms; --csv
bimowl draw examples/tower-30 --level B01 --foundations  # pads, strips and rafts with their sizes
bimowl draw examples/office --level L00 --services  # ducts, pipes and trays over the plan in grey
bimowl draw examples/office --level L01 --ceilings  # what one sees looking up: heights, beams, lights
bimowl draw examples/villa --boards      # the circuits of every board as a diagram; --level L00 --power: the plan for the electrician
bimowl draw examples/villa --risers      # heating, water and waste from source to last tap, with sizes and lengths
bimowl furnish examples/house             # a first furniture layout for every room; --write puts it in
bimowl qto tests/fixtures/catalogue --by product  # real products: maker, code, price, your own glTF file
bimowl render examples/house --shot living --style japandi  # six styles for floors, walls and furniture
bimowl draw examples/house --level L00 --colour warm  # coloured plan for a brochure; also fresh, grey
bimowl render examples/house --plan L00 -o plan.png  # the same as a picture, by Blender
bimowl render examples/house --shot living --finish fast     # optional: through your own Google Gemini, paid by you (docs/FINISH.md)
bimowl draw examples/house --all -o house.pdf  # the set as one PDF: cover, list, numbered sheets at true scale
bimowl draw examples/house --level L00 --tell       # the same in words
bimowl draw examples/house --level L00 -o plan.png  # a picture, for an agent to look at
bimowl draw examples/house --level L00 --dxf    # the same plan as layered DXF (R2000)
bimowl draw examples/house --all --dwg          # as DWG, by a converter you have installed: docs/AUTOCAD.md
bimowl draw examples/house --level L00 --lisp   # AutoLISP: draws and updates it in an open drawing
bimowl draw examples/villa --elevation south --garden    # also --section S1 (declared in the model)
bimowl import other.ifc --stats               # what bimowl understands of a foreign IFC4 file
bimowl qto other.ifc                          # check, cost, clash, draw, … take an .ifc too
bimowl test examples/tower-30     # check the model against examples/tower-30/brief.req
bimowl structure examples/tower-30   # what everything rests on, and gaps in the load path
bimowl services examples/residential-6     # which shaft each wet room is on, and rooms that reach none
bimowl draw examples/residential-6 --home L02/flat-1  # the sales plan of one home: rooms numbered, net and gross area
bimowl catalogue examples/bend -o flats.pdf    # cover, a page for each type of home, a table of all homes
bimowl catalogue examples/bend --web -o homes.html   # one page for a phone: 3D, filters, plan, areas and sun of each home
bimowl board examples/bend sales -o sales.pdf # one sheet that shows the project: pictures, plans, views, figures
bimowl homes examples/residential-6        # flats by type: rooms, net and gross area, balconies, sides they look to
bimowl homes examples/bend --sun --prices examples/homes.prices   # hours of sun in each living room, a price list from your own numbers
bimowl people examples/tower-30            # persons by level, lifts on a busy morning, steps of each stair
bimowl ways examples/tower-30              # how far one walks from the farthest room to a stair or outside
bimowl heat examples/villa                 # U-values of walls, roof, floor and windows, and what loses most
bimowl circuits examples/villa             # which lights, sockets and machines hang on which circuit
bimowl structure examples/residential-6 --loads   # rough unfactored load per column, for pre-sizing
bimowl clash examples/tower-30    # solids that overlap beyond joins and bearing
bimowl show examples/tower-30 'L05/column/*'   # where an element comes from, its quantities
bimowl where examples/tower-30 main.bimowl:60   # what one source line makes
bimowl qto examples/tower-30      # quantities per kind and type (--by level|element, --json)
bimowl facade examples/tower-30   # outer walls by side: area, share of glass, cladding
bimowl compare examples/tower-30  # the model and its `option` blocks side by side
bimowl draw examples/house --all --since ../issue-1 -o house.pdf   # the set with clouds round what changed
bimowl changes ../issue-1 examples/house   # two states: what is new, gone, moved or renamed, quantities, cost
bimowl works tests/fixtures/refit --prices tests/fixtures/refit/refit.prices   # work on a standing building: what comes down, what is new, cost of each
bimowl draw tests/fixtures/refit --level L00 --works   # its plan: grey stands, yellow comes down, red is new
bimowl cost examples/tower-30 --prices examples/sample.prices --xlsx budget.xlsx   # sample prices
bimowl schedule examples/tower-30 --prices examples/sample.prices -o plan.svg   # weeks by level, money by month
bimowl preview examples/tower-30 --week 30 --prices examples/sample.prices      # what stands then
```

Guides: [language](docs/LANGUAGE.md) · [all messages](docs/CODES.md) · [briefs](docs/BRIEF.md) ·
[prices](docs/PRICEBOOK.md) · [light](docs/LIGHT.md) · [fire](docs/FIRE.md) · [sound](docs/SOUND.md) · [heat](docs/HEAT.md) · [AutoCAD](docs/AUTOCAD.md) · [Revit](docs/REVIT.md) · [renderers](docs/RENDERERS.md) ·
[the web page](docs/WEB.md)

## Development

```bash
bash scripts/setup.sh
```

```bash
bash scripts/check.sh
```

`scripts/check.sh` is everything CI asks for. `scripts/package.sh` packs the program for the system it runs on. bimowl is written by AI
agents under the rules in [CLAUDE.md](CLAUDE.md); the plan is in [docs/PROJECT.md](docs/PROJECT.md), where it stands in
[docs/STATUS.md](docs/STATUS.md). Issues are welcome, code from outside not yet: [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

AGPL-3.0-or-later, Copyright (C) 2026 Mustafa Keceli. Commercial licensing is available from
the copyright holder; the name "bimowl" is reserved. See [NOTICE.md](NOTICE.md).
