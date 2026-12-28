# Phase 20 / 02a — See what one has drawn: the picture

**Goal:** An agent looks at a sheet instead of reading its SVG. Opus read 15 SVG files as text to see whether its sheets were right.

**To do**
- `draw … -o <file>.png`: our own picture of a drawing (lines, fills, hatches, text) with a crate of its own, no dependency (D-003); size by `--width`, small enough to send to a model.
- The MCP tool `draw` can answer with the picture itself; the page and SVG stay as they are.

**Done when:** PNG of ten sheets looked at beside the SVG in a browser; same bytes on Linux, macOS and Windows; a plan under 0.2 s.

**Out of scope:** Photographs, colours of `--colour` plans if they need more than fills; words (02b).
