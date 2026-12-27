# Phase 20 / 02 — See what one has drawn

**Goal:** An agent looks at a sheet instead of reading its SVG. Opus read 15 SVG files as text to see whether its sheets were right.

**To do**
- `draw … -o <file>.png`: our own picture of a drawing (lines, fills, hatches, text) with a crate of its own, no dependency (D-003); size by `--width`, small enough to send to a model.
- The MCP tool `draw` can answer with the picture itself; the page and SVG stay as they are.
- `draw --tell`: the sheet in words, at most 15 lines: what stands on each wall of a room from left to right with sizes, or rooms, doors and what is beside what on a plan.

**Done when:** PNG of ten sheets looked at beside the SVG in a browser; same bytes on Linux, macOS and Windows; a plan under 0.2 s; words of a kitchen agree with its sheet.

**Out of scope:** Photographs, colours of `--colour` plans if they need more than fills.
