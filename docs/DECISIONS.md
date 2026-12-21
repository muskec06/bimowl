# Lasting decisions

Every session reads this. One line each: `D-NNN | date | step | decision | reason`.
A changed decision is not deleted; "→ changed by D-MMM" is appended.

| No | Date | Step | Decision | Reason |
| --- | --- | --- | --- | --- |
| D-001 | 2026-12-21 | planning | Rust stable, edition 2024, cargo workspace; one crate per area (`bimowl-core`, `bimowl-cli`, later `bimowl-ifc`, `bimowl-dxf`, …) | Fast, single static binary, WASM later for a playground; compiler errors give the agent quick feedback |
| D-002 | 2026-12-21 | planning | The `.bimowl` text model is the single source of truth; IFC, DXF, GLB, quantities are outputs | One model, no drift between drawings and quantities; outputs can be regenerated |
| D-003 | 2026-12-21 | planning | `bimowl-core` has zero external dependencies; every external tool sits behind its own adapter crate; the critical path (model → IFC → DXF → quantities) uses only code we own or can fork | A broken or abandoned tool must never block the product |
| D-004 | 2026-12-21 | planning | Licence AGPL-3.0-or-later, copyright Mustafa Keceli; commercial licensing and the name reserved (NOTICE.md); outside contributions only with a relicensing agreement | Public repo for GitHub Actions while protecting the owner's rights and a later commercial product |
| D-005 | 2026-12-21 | planning | Lengths are millimetres (f64) inside the model, angles degrees; the language may accept unit suffixes | Building practice is metric and millimetre-based; avoids unit bugs |
| D-006 | 2026-12-21 | planning | Diagnostics: `file:line:col severity CODE message` + optional one-line `hint:`; agent-facing output is summary-first | Few tokens, the agent can jump to the location and fix it |
| D-007 | 2026-12-21 | planning | Tests run only in the session container or GitHub Actions | The user does not run tests locally |
| D-008 | 2026-12-21 | planning | Everything in the repo is English; chat with the user is Turkish | Worldwide audience; user preference |
| D-009 | 2026-12-21 | planning | No structural analysis or engineering sign-off; only geometric checks, pre-sizing warnings and analytical-model export | Liability and scope; dedicated software exists |
| D-010 | 2026-12-21 | planning | Reuse: IFClite for IFC reading/viewing (adapter), IfcOpenShell as CI oracle only, BuildingML as a source of ideas (MIT), Revit MCP and structure tools optional; own IFC4 STEP writer | Do not reinvent the wheel, but keep the most important output off other projects' release schedules |
| D-011 | 2026-12-21 | planning | Deterministic output; element IDs are derived from the element's path in the model, not from generation order | Diffs, reviews, stable references from comments and re-imports |
| D-012 | 2026-12-21 | planning | Source file extension `.bimowl` | `.bim` is taken by the dotbim format; `.owl` by ontologies |
| D-013 | 2026-12-21 | planning | Phase order: own model and IFC out before reading foreign IFC | Keeps the first phases free of external dependencies (D-003) |
| D-014 | 2026-12-21 | planning | Phase order after IFC: quantities and cost (2), checks (3), agent tooling (4), drawings (5), IFC in (6) | Quantities are cheap and verify geometry; the agent loop is measured before the long-tail phases while the language is cheap to change; drawings need a stable language |
| D-015 | 2026-12-21 | planning | Cost in phase 2 uses a user-supplied price book (cost item, unit, unit price, mapping rule); regional official cost packs are phase 10 | No external data or licence decision blocks phase 2; contractors already keep their own prices |
| D-016 | 2026-12-21 | planning | Visuals: no renderer of our own and no separate render project. Phase 1 gives GLB with per-type materials and a dependency-free axonometric SVG preview; phase 9 adds an optional headless-Blender render bridge (separate process); phase 10 a web viewer and gallery; promotion videos use tinythree/tinyreel | Photoreal rendering is solved by existing tools; our value is the model. The SVG preview also lets the agent check its result by eye → changed by D-017 |
| D-017 | 2026-12-21 | planning | Photorealistic stills and video for construction and architecture firms are a product feature: new phase 8 "Visualization" in this repo (`bimowl-render` adapter driving headless Blender as a separate process; shots declared in the model; CC0 asset packs downloaded, not committed). No own render engine, no separate repo for now. Structure, Bridges, Productization become phases 9, 10, 11 (numbers in D-015 and D-016 shift) | Marketing visuals are what firms pay for; shots depend on model semantics (materials by type, cameras by level, sun by site), so it belongs with the model; a spin-off is possible later if rendering foreign IFC shows demand |
