# bimowl

**BIM as code, built for AI agents.** Describe a building in a short text model; bimowl
compiles it into IFC, drawings, quantities and a cost estimate.

> Status: early development. The session structure, the workspace and the diagnostics format
> exist; the model and the language are being built (see [docs/STATUS.md](docs/STATUS.md)).
> Nothing below is usable yet.

## Why

- BIM tools are expensive and built for people clicking in a GUI. Agents need a small, exact
  text interface and fast, located feedback.
- A building is mostly repetition. Thirty storeys should be one typical floor plus the
  exceptions, placed on a grid — not thousands of coordinates.
- Drawings, quantities and cost should come from one model, so they cannot disagree.

## Planned pipeline

```
brief → .bimowl text model → semantic model → IFC4 / GLB
                                            → plans, sections (SVG, DXF)
                                            → quantities → cost
                                            → checks (brief as tests, clash, lint)
```

A taste of the draft language:

```
building "Sample Tower"
grid x A..F every 7500
grid y 1..4 every 6000
levels L01..L28 from 3200 step 3000 use typical

template typical
  column C60 at grid *,*
  slab S25 within A/1 .. F/4
```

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
