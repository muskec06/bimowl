# bimowl in a web page

The whole command line runs in a browser or in node, with its files in memory. No server, nothing
is sent anywhere. It is the same program built for WebAssembly (`wasm32-wasip1`), so every command,
message and file is the one of the binary; `scripts/wasm-check.mjs` compares them byte for byte.

```bash
rustup target add wasm32-wasip1
```

```bash
cargo build --profile web --target wasm32-wasip1 -p bimowl-cli
```

That gives `target/wasm32-wasip1/web/bimowl.wasm`. `web/bimowl.mjs` runs it, without other packages:

```js
import { load } from "./bimowl.mjs";
const bimowl = await load(fetch("bimowl.wasm"));
const files = { "main.bimowl": text };                       // path → text or bytes
const check = bimowl(["check", "main.bimowl"], files);       // { code, out, err, files }
const built = bimowl(["build", "main.bimowl", "--glb", "a.glb"], files);
built.files["a.glb"];                                        // Uint8Array; also "main.ifc"
```

- A run blocks until it is done: call it from a worker. Every run starts afresh; your `files` are never changed.
- Code 134 means that the program broke off; `err` says why.
- Give every file the model reads (`use`, `brief.req`, price books) with its path from one folder.
- What needs another program or the network says so and ends: `render`, `draw --dwg`, `assets fetch`, `mcp`.

Measured in this repo's cloud container (4 cores, 2026-12-24) in headless Chromium: 2.9 MB, 1.1 MB
gzipped; loading 26 ms from this machine; tower-30 (5,020 elements): `check` 0.9 s, IFC and GLB 0.3 s.
The binary takes 0.5 s and 0.2 s.

## The page

`web/index.html` has the text of a model on one side and what follows from it on the other; it compiles 0.3 s
after the last key, in a worker.

- **Text:** line numbers, warnings and errors at their lines and in a list, every file of the model and its brief.
  While the text is wrong the last version that compiled stays on the screen.
- **3D:** turn, move, come nearer (mouse or fingers); click an element for its type, quantities and its line in the
  text; hide levels, cut the building 1.2 m above one, look from a side.
- **Plan, Quantities, Brief:** what `draw --level` (also coloured), `qto --by` and `test` say.
- **Pipes:** the building faint, and in it the pipes for heating, water and waste that bimowl found, with a line of their own in the list
  of levels (`#model=villa&pipes=1`). Off at first.
- **Before, Works, After:** for a model with a `works` line, in every tab; with the works what stands is grey, what comes
  down yellow, what is new red, each to be hidden (`#model=refit&state=works`).
- **Download:** IFC, GLB, DXF (all drawings in a ZIP), the text. **Open:** your `.bimowl` files, or a GLB to look at.
- **Copy link:** an example is named (`#model=tower-30&cut=L05&pick=L05/column/A-3`); a changed model is packed whole
  into the part after `#`, which a browser does not send to the server. Whoever has the link has the model.

While a large model (over 300,000 triangles) moves, the page leaves out what hardly shows: what is outside the picture, thinner than a third
of a point, or behind the outer walls and small. At rest everything is there, and a click finds everything. `#model=flats-40` is the largest here.

`node scripts/page-times.mjs` measures it with flats-40 (20,081 elements); in this repo's cloud container (4 cores, no graphics card,
2026-12-27) and, before it, the page as it was before that step (one run):

| | Now | Before |
| --- | ---: | ---: |
| First picture | 2.7 to 3.3 s | 6.1 s |
| The building after an edit | 0.8 to 1.4 s | 3.5 s |
| Its warnings after an edit | 1.6 to 2.2 s | 8.4 s |
| One picture while turning | 24 to 38 ms | 202 ms |
| The same, cut open at a storey | 19 to 31 ms | 236 ms |

A Content-Security-Policy keeps the page from asking any other server. The footer links to the commit it was built from.

```bash
bash scripts/site.sh
```

```bash
python3 -m http.server -d target/site
```

`target/site` is a plain folder (2.9 MB) for any static server; CI keeps it as the artifact `site-<commit>`. The CI job `publish` puts it on
GitHub Pages from main, once Pages is switched on for the repository with "GitHub Actions" as its source.
`web/viewer.mjs` is the 3D part alone, without other packages: `viewer(canvas, { onpick })` gives `show(glb)`,
`level(name, on)`, `only(id => …)`, `cut(name)`, `select(id)`, `from(side)`, `fit()`. `show(glb, true)` keeps camera, cut and choice.

`scripts/viewer-check.mjs` clicks, taps, cuts, hides and writes in a real browser. There is no graphics card in our
container: drawn by the processor (SwiftShader, 4 cores at 2.1 GHz, 1280x800) a picture takes 133 ms while tower-30
turns, and 29 ms for the house. A slow machine gets half the resolution while it moves. On a graphics card it is not measured.

## The gallery

`gallery.html`: every model of `gallery/gallery.json` with pictures, a coloured plan, numbers, its whole text and a link
into the editor; below it the agent runs of docs/EVALS.md, those that failed too. `scripts/site.sh` makes it, with the
pictures that are in `target/pictures`:

```bash
python3 scripts/gallery.py pictures house
```

renders the missing ones (Blender, some minutes each; without a name: of all buildings). A new building is an entry with `name`,
`title`, `about`, `shots`, the level of `plan` and either `model` (a folder) or `run` (a recorded agent run).

## A page to choose a home on

```bash
bimowl catalogue examples/bend --web -o homes.html
```

One HTML file to send or to put on any site: the building in 3D, a list with filters for rooms, storey and gross area, and for each
home its plan, areas, sides and hours of sun. A finger on the building opens the home behind it; a storey cuts the building there; a
finger on a plan brings it nearer. `#L02/flat-4` after the address opens that home. The words are those of the `language` of the model.

- It needs no server and asks none for anything (its Content-Security-Policy forbids it): no accounts, no forms, nobody is counted.
- Prices are in it only with `--prices <book>`; then everybody who has the file has them. Free, held and sold come from `homes.state`
  beside the model (docs/LANGUAGE.md, Homes). The file does not change by itself: make it again when something is sold.
- `homes.state`:

```text
as of 2026-12-25
L01/flat-1 sold
L02/*      held        # free, held or sold
```

- Without WebGL2 the list and the plans still work. It needs a browser from 2023 on (`DecompressionStream`).
- The page is yours to publish as you like: NOTICE.md gives a permission for the parts of bimowl in it, which are otherwise under the AGPL.
- examples/bend, 20 furnished homes: 1.2 MB.

`scripts/viewer-check.mjs` opens the page of the gallery at the size of a phone, taps a home, and tries every filter.

## The documents

`docs/` on the site: docs/*.md as pages, by `scripts/docs.py` (part of `scripts/site.sh`), nothing written twice.
docs/LANGUAGE.md becomes a page for each `##`. A new document is a line in `PAGES` there. A test
(`cargo test -p bimowl-cli --test docs`) runs the first tutorial and compares its answers (`BLESS=1` writes them), reads
every line of code of the language reference, looks up every command, and compares docs/CODES.md with the source.
In docs/TUTORIAL.md a block "bimowl" is a whole model; with `add` it goes to the end, with `add="template x"`
to the end of that block, with `replace="…"` in place of that line.
