# Phase 12 / 03a — bimowl in the browser: the compiler

**Goal:** A web page can call the compiler; nothing is sent to a server.

**Known:** core, ifc, glb, qto, cost, brief, lint, structure, services, draw and dxf compile for
`wasm32-unknown-unknown` unchanged (tried 2026-12-23).

**To do**
- Crate `bimowl-wasm`: text files in, out come diagnostics, GLB, plan SVG, quantities, brief result, IFC and
  DXF as bytes. Same functions as the CLI, not a second copy: move what the CLI alone knows (order
  of checks, `clash_warnings`, `Finish`) into a library first.
- Binding: `wasm-bindgen` (MIT/Apache-2.0) or a few exported functions by hand. `unsafe_code` is forbidden in
  the workspace, so by hand needs an exception: weigh both, write a decision with the fallback.
- A node script in check.sh and CI runs every example through it and compares with the CLI's bytes.

**Done when:** GLB, IFC and check output of all examples are byte-identical to the CLI's (times aside);
size of the .wasm file and time for tower-30 measured; push.

**Out of scope:** Any page.

**Done differently (D-128):** no crate of its own and no binding; the command line itself is built for
`wasm32-wasip1` and `web/bimowl.mjs` gives it files in memory (docs/WEB.md).
