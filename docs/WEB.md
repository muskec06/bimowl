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
