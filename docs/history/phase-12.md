# Phase 12 history

### phase-12/01-rooms-with-doors — done (be0cae9)
- What exists: crates/bimowl-lint/src/access.rs (`access`, W0539, raster walk per level); doors in residential-6, tower-30, the start of the residential evals, docs/AGENT-PROMPT.md and docs/FORMS.md; 38 of 48 recorded runs pass as before
- Next step will use: bimowl-render render.py and `shot` lines; nothing of this step
- Run: `cargo test -q -p bimowl-lint rooms_can_be_entered`
- Decision: D-114; interiors D-112, D-113 (planned between steps)
- Finding: every finding looked at was real, no false alarm; the prompt card itself had shown rooms without doors
- Open: residential-6 has columns in the middle of its corridor and no landing in its core (now in 02d); fixture guggenheim keeps one shut room; whether a stair core itself can be left is judged only through the rooms

### phase-12/02a-mood-light — done (8d70c8b)
- What exists: `Mood` in core shot.rs, `mood day|dusk|overcast` on a `shot`; assets/skies.txt (2 skies); bimowl-render `lamps::lamps(p, g)`, `light(mood, inside)`; render.py `edge`, `rained`, `hang`, photographed sky; examples podium-tower and house have a shot `evening`
- Next step will use: `lamps::Lamp{at,small,warm}` hangs in every room; job.json `lamps`, `edges`, `skies`; a room is a space up to 60 m2
- Run: `bimowl assets fetch && bimowl render examples/podium-tower --shot evening --draft`
- Decision: D-115 (skies from Poly Haven, lamps only in the picture, no random seed)
- Open: puddles only within 35 m of the camera (farther they look like a sea); all lamps are plain squares or bars until 02f; the ground is empty until 02b

### phase-12/02c-furniture — done (40aa3f6)
- What exists: `furnish <room>: <piece> <place>` and `type piece` (core resolve/furnish.rs, `Piece`, `PiecePlace`, `PIECES`); bimowl-geom furniture.rs; plan layers A-FURN and P-FIXT; IFC furniture and sanitary terminals; count and price; `bimowl forms furniture`; tests/fixtures/flat
- Next step will use: `furniture::frames(p, items)` gives every piece its `Frame{back,front,width,depth}` or the reason it has none; `furniture::clear(items, space)` is the room between its walls
- Run: `bimowl draw tests/fixtures/flat --level L00 -o plan.svg`
- Decision: D-116 (relation in the model, place in geometry, own shapes from sizes)
- Open: pieces may overlap each other, columns or door swings unseen until 02d; IFC import leaves furniture out; the examples have none until 02f

### phase-12/02d-use-checks — done (684b5ea)
- What exists: bimowl-lint/src/usable.rs (`usable`, W0541 to W0544); bimowl-geom doors.rs `leaves(types, door, item)` with `Leaf::sweep`, used by plans too; `rule room passage min`, `rule piece front min`; examples/residential-6 with its corridor beside axis 2 and a landing in the core
- Next step will use: `furniture::frames`, plan layers A-FURN and P-FIXT, spaces and their `finish`; nothing of the checks
- Run: `cargo test -q -p bimowl-lint rooms_can_be_used`
- Decision: D-117 (warnings of `check`, sources of the lengths)
- Finding: 2 findings on 5 examples and 10 fixtures, both real (columns in the corridor of residential-6, a door against a column in savoye); recorded runs 38 of 48 as before, the start of the residential evals says its narrow corridor is meant
- Open: a door over a stair well, and doors that hit each other, are not looked at; few furnished models to measure on until 02f

### phase-12/02ea-coloured-plan-drawing — done (19090f2)
- What exists: draw `colour.rs` (`plan_svg(p, g, level, palette, by)`, `palettes()`, `By`), assets/palettes.txt and rooms.txt; core `Project.language`, `Project.labels` (`language tr`, `label living "Lounge"`)
- Next step will use: `Sheet` (model to paper) and the groups of the SVG (`floor`, `piece`, `wall`, `name`): the picture replaces what lies under `thin` and `name`
- Run: `bimowl draw tests/fixtures/flat --level L00 --colour warm -o plan.svg`
- Decision: D-118; step 02e split into 02ea (drawing) and 02eb (picture)
- Open: SVG only, no DXF or PDF; the MCP tool `draw` does not offer it; text widths are estimated (0.56 of the height per letter)

### phase-12/02eb-coloured-plan-picture — done (59227ba)
- What exists: `render --plan L00 [--by finish|use] [--colour <palette>] [-o x.png|x.svg]`; render `plan.rs` + `plan.py` (runs after render.py), draw `colour::picture` -> `Picture{place, corners, floors, tops, marks}`, `Mark`
- Next step will use: `furnish` of 02c (`PiecePlace`) and the checks of 02d; the coloured plan shows a layout at a glance
- Run: `bimowl render tests/fixtures/flat --plan L00 --draft -o plan.png` (about 15 s; full about 75 s on 4 cores)
- Decision: D-119; `label` also names floor finishes
- Fixed: the hole of a bath ran the wrong way round, so its top was closed in GLB and pictures
- Open: outside of the building is bare paper until 02b; tiles have no joints in the picture (no texture pack for them)

### phase-12/02f-room-sets — done (2c6b514)
- What exists: `bimowl furnish <model> [<room>…] [--for n] [--as living,dining] [--level L01] [--write]` (cli furnish.rs); crate bimowl-layout: `layout`, `holds`, `set_of`, sets.rs (what and where), search.rs (`Room::solve`); lint `Trial` (one room: `put`, `sound`)
- Next step will use: furnished copies made by one command: `cp -r examples/office /tmp/o && bimowl furnish /tmp/o --write`; `Trial::gaps` and `clear` for cameras from a door or a corner
- Run: `cargo test -q -p bimowl-layout` (12 sets in 7 rooms each, no W0541 to W0544)
- Decision: D-120 (a command that writes lines, not a statement laid out at build)
- Open: not an MCP tool yet (02k decides); toilets have no cubicles; furniture of a neighbour beyond an open side is not seen while placing (check does); examples stay bare, so README numbers did not move

### phase-12/02ga-room-things — done (cb37645)
- What exists: shapes `panel`, `curtain`, `floor-lamp`, `pendant`, `plant`, `art`, `round-table`, place `over <piece>`; `PieceType::{flat,lining}`; geom furniture.rs `Rooms`/`Around` (floor, ceiling, windows), `before` (moves pieces off a lining); geom finishes.rs `coats` (floor and walls, for GLB and pictures only); render.py `sheer`, `shining`
- Next step will use: `coats` for skirting; `shining` and `light(frame)` for the light words
- Run: `cargo test -q -p bimowl-geom dressed`
- Decision: D-121; step 02g split into 02ga (things) and 02gb (light, camera, cloth)
- Fixed: pictures showed bare masonry and concrete where `finish` names floor and walls
- Open: `furnish` does not use the new shapes yet (02h); art and pendants are not checked against columns or doors that open; wall coats only on straight room edges with a wall behind

### phase-12/02gb-interior-light — done (8dad489)
- What exists: render `room.py` (`dress`, `soft`, `curtain`, `leaves`, `laid`, `portals`; joined before render.py) and `room.rs` (`room`: pieces as blocks, boards, tiles); render.py `metered`, `spots`; `render --bare`; `finish … skirting <m>` (coat, takeoff in m, `map … on skirting`, IFC SKIRTINGBOARD); `shot … in <room> from <door>`, lens by the depth of the room, eye 1200
- Next step will use: colours of `stuff(…)` in room.py (cushions, throw, books, clay) and the looks of pieces: a style sets both
- Run: `bimowl render examples/house --shot living --draft -o living.png` (drafts of 8 rooms: 18 to 36 s each on 4 cores)
- Decision: D-122 (dressing is only in stills; no new light words)
- Fixed: a wall finish looked stained inside; the exposure of rooms was one fixed number per mood
- Open: films keep the plain blocks; the ceiling edge (cove) is not made; the mirror and screens are not in the model; a camera corner may be full of furniture (W0511 tells); doors and desks are still plain

### phase-12/02h-styles — done (a8f5b2d)
- What exists: `assets/styles.bimowl` (6 styles in the language); core `model/style.rs` (`styles`, `styled`, `Types::wear`, `stuff`, `wear_room`), `style <name>[: <word> <look>, …]` (E0143), `Variant.style` (`--style`); geom `Part.look`, `Item::shown` (every output asks it for the look of a part); layout `dress` (`furnish --dressed`)
- Next step will use: `Types::piece` and `Item::shown`; a piece from a file has its own looks, so the style must leave it alone
- Run: `bimowl render examples/house --shot living --style japandi --draft -o j.png`
- Decision: D-123 (one line, the author wins, its floors and walls are real finishes)
- Open: one style for the whole model, single rooms by `finish`; `--style` and `furnish` are not MCP arguments (02k); IFC shows pieces in the colour of their material; walls in GLB colour only

### phase-12/02i-own-catalogue — done (19e4754)
- What exists: `type piece … model "f.glb" maker code price licence turn scale` (core `Product`, `Types.products`); new crate `bimowl-product` (`extent`, `size`, `warnings`: W0545 size, W0546 not readable); `qto --by product`; cost `with_products`; IFC Pset_ManufacturerTypeInformation; render `products.rs` and `product()` in render.py; core `json` (moved from mcp)
- Next step will use: the finished PNG of `render`; core `json::parse` for the answer of the service; the key goes in the header `x-goog-api-key`
- Run: `bimowl qto tests/fixtures/catalogue --by product`
- Decision: D-124 (a catalogue is an imported file of `type piece` lines; only pictures show the maker's file)
- Open: plans draw the plain symbol, not the outline of the file; a film kept half done does not notice a changed product file; a file cannot be recoloured by a style; tried with four CC0 files of Poly Haven, not with files of makers

### phase-12/02j-ai-finish — done (7bdf54d)
- What exists: `render --shot x --finish fast|fine [--from x.png]` and `render --plan L00 --finish …`; new crate `bimowl-finish` (`finish`, `ready`, `model`, `marked`, `guard::changes`, finish.py: the one call); render `take`, `plan::take`, `plan::again`, `Things` (element and material at every point of a picture, render.py `things`)
- Next step will use: `Things` tells what a picture shows, free of charge; `--finish` and `--style` are no MCP arguments yet
- Run: `GEMINI_API_KEY=… bimowl render examples/house --shot living --finish fast` (costs $0.05; here any value works, the network adds the key)
- Decision: D-125 (off by default, guarded, no call in CI, our picture stays); docs/FINISH.md
- Open: limits of the guard set on ten answers; moves under 2 % of the width and small additions are not seen; no picture from outside was tried

### phase-12/02k-interiors-eval — done (f1dc513)
- What exists: topic `bimowl forms interiors`; MCP tool `furnish`; tasks evals/tasks/flat-interior and office-interior (start, brief, 27 and 25 expects, a reference each), 12 live runs; `furnish --write` says at which lines
- Result: every agent ended clean and complete (one broke the naming rule), but only 3 of 12 within the limit (25, 30 calls); limits set before and not moved. Topic made clearer after two runs each: flat with sonnet 31, 32 → 13 calls; office 77, 29 → 36, no gain shown; haiku 19 to 90
- Found and fixed: W0542 did not see what stands before a door on the side it does not open to; `furnish` with many sets ran for minutes (now at most 150 whole layouts per room), wrote the same name twice for `reception,waiting`, and put sets over the desks of `office`
- Next step will use: `render --shot`, `mood` and looks as they are; the furnished models of the runs are on the list of 04
- Run: `python3 scripts/eval.py flat-interior office-interior`
- Decision: D-126 (a door needs its opening free on both sides)
- Open: calls go to re-reading the file and to names of second groups (E0105); a curtain on a wall without a window is not told; sizes of own types are not scored; `--style` and `--finish` are no MCP arguments

### phase-12/02b-mood-surroundings — done (b2da74f)
- What exists: render `around.rs` (`around`, `Around::json`: where blocks, trees, lamps, roads and lawns stand) and `outside.py` (`town`, `neighbour`, `tree`, `mown`, `posts`, `air`: how they look); job key `around`, `null` with `--bare` or without `site ground`; also seen through windows and in films
- Drafts 640x360 before → after: house garden 19 → 33 s, house evening 20 → 36, residential-6 street 31 → 26, podium-tower evening 31 → 40; at 1920x1080 residential-6 street 205 s, podium-tower evening 455 s
- Gone: assets/models.txt and the downloaded tree; our own trees and grass need no download
- Next step will use: nothing of this; 04-gallery can take outside shots as they are
- Run: `bimowl render examples/residential-6 --shot street --draft`
- Decision: D-127 (surroundings by a fixed rule and our own code, changes D-068)
- Open: `things` for `--finish` takes 70 s outside (40 without surroundings); no cars and no people; the town is no real place; street lamps stand only along a `site street`

### phase-12/03a-wasm — done (7851963)
- What exists: `bimowl.wasm` = the CLI built for `wasm32-wasip1` (`--profile web`: 2.9 MB, 1.1 MB gzipped); `web/bimowl.mjs` (`load(bytes|response)` → `bimowl(args, files)` → `{ code, out, err, files }`); docs/WEB.md; `scripts/wasm-check.mjs` in check.sh (12 models, debug) and CI (all 15, web profile); `bimowl_core::math::Exact`
- Result: 15 commands on 5 examples and 10 fixtures, exit code, output and every file byte-identical; in Chromium tower-30 `check` 0.9 s, `build --glb` 0.3 s
- Found and fixed: sine and arctangent of the system differ in the last digit, so round buildings gave other files in wasm (and would on other systems); own functions now, the others forbidden by clippy
- Next step will use: `bimowl(["build", m, "--glb", "a.glb"], files)` in a worker for the GLB, `["show", m, id, "--json"]` for a picked element
- Run: `node scripts/wasm-check.mjs --time examples/tower-30`
- Decision: D-128 (the CLI as WASI program, no binding), D-129 (same digits on every machine)
- Open: every command parses the model again; macOS and Windows not tried, only their reason removed; products with `model "x.glb"` need the file given as bytes

### phase-12/03b-viewer — done (13fe0ef)
- What exists: `web/index.html` + `page.mjs` + `worker.mjs` (examples, own files or GLB, levels, cut, card of the picked element, address keeps it); `web/viewer.mjs` (`viewer(canvas, {onpick})` → `show(glb, keep)`, `level`, `cut`, `select`, `hit`, `from`, `fit`); `scripts/site.sh` → target/site; GLB levels carry `extras.elevation`
- Tested: `scripts/viewer-check.mjs` clicks a known element of every example, hides, cuts, taps on a narrow screen, opens own files (one example in check.sh, all in the new CI job `web`, artifact `site-<commit>`)
- Measured without a graphics card (SwiftShader, 4 cores, 1280x800): tower-30 133 ms a picture while turning, house 29 ms
- Next step will use: `open(name, files, entry)` in page.mjs, which keeps the last good model when the text is wrong; `view.show(glb, true)` keeps the camera
- Run: `bash scripts/site.sh && node scripts/viewer-check.mjs`
- Decision: D-130 (own WebGL2 code, fallback three.js)
- Open: frame time on a graphics card and a real phone not measured

### phase-12/03c-playground — done (fc49bef)
- What exists: `web/page.mjs` (text → `build --glb` → `check` in the worker, tabs Plan `draw`, Quantities `qto`, Brief `test`, downloads, links), `web/editor.mjs` (`editor(field, back, onchange)` → `set`, `mark`, `go`), `web/pack.mjs` (`zip`, `fold`/`unfold`); a click in 3D leads to the line in the text
- Tested in `scripts/viewer-check.mjs` (`written`): a higher roof gives the wall area of the binary and a missed brief, a wrong door is marked at line 34 while the building stays, the link brings the model back, four downloads; on a narrow screen every tab
- Next step will use: `target/site` as a folder for any static server; `#model=<example>` links from the gallery
- Run: `bash scripts/site.sh && python3 -m http.server -d target/site`
- Decision: D-131 (own editor, model in the link)
- Open: the owner chose GitHub Pages (D-132, CI job `publish`), live at https://muskec06.github.io/bimowl/; no completion of words; only Chromium tried, not Safari or Firefox

### phase-12/04a-gallery-page — done (c242624)
- What exists: `scripts/gallery.py` (`page`, `pictures`, `missing`, `names`), gallery/gallery.json (9 buildings, 18 pictures), gallery/villa and gallery/office (import another model, add looks and cameras), web/gallery.html; the flat and the office floor are the files recorded agent runs left (`replay(…, keep)` in scripts/eval.py); all nine open in the editor
- CI from main: jobs `names`, `pictures` (one for each building, cache by key of the scene), `web`, `publish`; other branches build the page without pictures
- Tested in `scripts/viewer-check.mjs` (`gallery`): no missing picture, not wider than a phone, every link opens its model
- Next step will use: an entry in gallery/gallery.json for a new building
- Run: `python3 scripts/gallery.py pictures house && bash scripts/site.sh`
- Decision: D-133 (pictures only in the Actions cache, keyed)
- Open: `over` of the museum has a hard line of haze at the horizon (left out, 04b); the cache is dropped by GitHub after 7 days without a push, then all is rendered again

### phase-12/04b-gallery-examples — done (1967483)
- What exists: examples/courtyard (block round a garden: shops, offices, flats, galleries) and examples/round-tower (columns in a circle, bronze winding up the glass, two parking levels), both with brief, no warnings, no clashes, in every list of the tests and in the gallery
- Repaired on the way: `site` lays ground into a court (`courts` in crates/bimowl-geom/src/site.rs, body `court.1`); render.py: what ends flush with a floor no longer shows in it, no line between haze and sky from high up (`over` of the museum is in the gallery)
- Next step will use: docs/FORMS.md and docs/LANGUAGE.md
- Run: `bimowl test examples/courtyard && bimowl test examples/round-tower`
- Decision: none
- Also: at 1:250 and up the facade chain keeps clear of the grid bubbles; IFC import knows a half ring (`uneven` in recover.rs); panels named by a look weigh as glass
- Open: 10 of the 14 flats of a floor are areas without rooms; one space cannot have a hole (the ring of the offices is two halves)

### phase-12/05-docs-site — done (1a9ac9e)
- What exists: docs/TUTORIAL.md (a house in seven steps, run by crates/bimowl-cli/tests/docs.rs), docs/CODES.md (149 codes, compared with the source), scripts/docs.py + web/docs.html → target/site/docs (27 pages; each step of the tutorial opens in the editor)
- Tested: every line of code of docs/LANGUAGE.md is read, every `bimowl <command>` in docs exists, every link and width of the pages in viewer-check (`docs`)
- Next step will use: scripts/site.sh, .github/workflows/ci.yml, docs/FORMS.md
- Run: `cargo test -p bimowl-cli --test docs` (`BLESS=1` writes the answers of the tutorial)
- Decision: D-134
- Open: "within half an hour" is not tried by a person; no Turkish pages (ask the owner)

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-rooms-with-doors](../steps/phase-12/01-rooms-with-doors.md) | done | be0cae9 |
| [02a-mood-light](../steps/phase-12/02a-mood-light.md) | done | 8d70c8b |
| [02c-furniture](../steps/phase-12/02c-furniture.md) | done | 40aa3f6 |
| [02d-use-checks](../steps/phase-12/02d-use-checks.md) | done | 684b5ea |
| [02ea-coloured-plan-drawing](../steps/phase-12/02ea-coloured-plan-drawing.md) | done | 19090f2 |
| [02eb-coloured-plan-picture](../steps/phase-12/02eb-coloured-plan-picture.md) | done | 59227ba |
| [02f-room-sets](../steps/phase-12/02f-room-sets.md) | done | 2c6b514 |
| [02ga-room-things](../steps/phase-12/02ga-room-things.md) | done | cb37645 |
| [02gb-interior-light](../steps/phase-12/02gb-interior-light.md) | done | 8dad489 |
| [02h-styles](../steps/phase-12/02h-styles.md) | done | a8f5b2d |
| [02i-own-catalogue](../steps/phase-12/02i-own-catalogue.md) | done | 19e4754 |
| [02j-ai-finish](../steps/phase-12/02j-ai-finish.md) | done | 7bdf54d |
| [02k-interiors-eval](../steps/phase-12/02k-interiors-eval.md) | done | f1dc513 |
| [02b-mood-surroundings](../steps/phase-12/02b-mood-surroundings.md) | done | b2da74f |
| [03a-wasm](../steps/phase-12/03a-wasm.md) | done | 7851963 |
| [03b-viewer](../steps/phase-12/03b-viewer.md) | done | 13fe0ef |
| [03c-playground](../steps/phase-12/03c-playground.md) | done | fc49bef |
| [04a-gallery-page](../steps/phase-12/04a-gallery-page.md) | done | c242624 |
| [04b-gallery-examples](../steps/phase-12/04b-gallery-examples.md) | done | 1967483 |
| [05-docs-site](../steps/phase-12/05-docs-site.md) | done | 1a9ac9e |
| [06-release](../steps/phase-12/06-release.md) | done | 58121d7 |
| [07-packs](../steps/phase-12/07-packs.md) | done | a86ae04 |
| [08-phase-end](../steps/phase-12/08-phase-end.md) | done | 48766ea |

### phase-12/06-release — done (58121d7)
- What exists: scripts/package.sh + .github/workflows/binaries.yml (Linux static, macOS universal, Windows; each tries every example, then the outputs of all three are compared byte by byte), CHANGELOG.md (what 0.1 promises), docs/THIRD-PARTY.md, docs/RELEASE.md (questions to the owner and how to release), README for a newcomer; version 0.1.0
- `bimowl --version` names the commit in a package; the eval table lives in docs/EVALS.md, README has its sums; the picture on top of README is `gallery/readme-podium-tower-evening.webp` of the site
- Next step will use: `rule` lines (docs/LANGUAGE.md, Diagnostics), `import`
- Run: `bash scripts/package.sh`
- Decision: D-135
- Open: every question in docs/RELEASE.md is with the owner; nothing is published

### phase-12/07-packs — done (a86ae04)
- What exists: `rules tr` (assets/rules/tr.bimowl, `Pack` in crates/bimowl-core/src/model/pack.rs, `limits` in crates/bimowl-core/src/resolve/mod.rs), new `rule` lines for rooms, doors, stairs, railings, ramps, bays and `by "…"` on any rule, W0547 (crates/bimowl-lint/src/limits.rs), `bimowl rules tr`
- docs/RULES.md: each limit with article, sentence and date; what is not judged; what the pack says about residential-6 (written by a test)
- Next step will use: docs/PROJECT.md §5 and §7, docs/RELEASE.md (questions), scripts/eval.py
- Run: `cargo test -p bimowl-lint && bimowl rules tr`
- Decision: D-136
- Found: the stairs of all seven examples that have any miss the limits (five far too steep): a stair with a landing cannot be written
- Open: licence of the official price books (owner); no Turkish estimating program has read our CSV or XLSX

### phase-12/08-phase-end — done (48766ea)
- What exists: phase report docs/reports/2026-12-24-phase-12-phase-end.md, steps of phase 13 in docs/steps/phase-13/
- Checked: PROJECT.md §7: four of five hold (21,514 elements to IFC in 0.30 s); the fifth waits for a trial in Revit
- Next step will use: `Stair` in crates/bimowl-core/src/model/element.rs, its solids in crates/bimowl-geom/src/lib.rs
- Run: `python3 scripts/eval.py`
- Decision: D-137 (order of phase 13; the owner may change it)
- Open: docs/RELEASE.md (owner); AutoCAD and Revit trials (owner)
