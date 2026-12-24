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

`web/index.html` shows a model in 3D: turn, move, come nearer (mouse or fingers), click an element for its id,
type, source line and quantities, hide levels, cut the building 1.2 m above one, look from a side. It opens
the examples, your own `.bimowl` files or any GLB that `bimowl build --glb` made. The address keeps what is
looked at: `#model=tower-30&cut=L05&pick=L05/column/A-3`.

```bash
bash scripts/site.sh
```

```bash
python3 -m http.server -d target/site
```

`target/site` is a plain folder (2.9 MB) for any static server; CI keeps it as the artifact `site-<commit>`.
`web/viewer.mjs` is the 3D part alone, without other packages: `viewer(canvas, { onpick })` gives `show(glb)`,
`level(name, on)`, `cut(name)`, `select(id)`, `from(side)`, `fit()`. `show(glb, true)` keeps camera, cut and choice.

`scripts/viewer-check.mjs` clicks, taps, cuts and hides in a real browser. There is no graphics card in our
container: drawn by the processor (SwiftShader, 4 cores at 2.1 GHz, 1280x800) a picture takes 133 ms while tower-30
turns, and 29 ms for the house. A slow machine gets half the resolution while it moves. On a graphics card it is not measured.
