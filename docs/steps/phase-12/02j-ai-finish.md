# Phase 12 / 02j — Interiors: an optional finish by an image model

**Goal:** `render … --finish` may send a finished picture to an image model of the user; everything works without it.

**To do**
- Own adapter, off by default, key only from the environment; first provider: the owner's Google Gemini. It says before
  each call what is sent, to whom and the listed price.
- Trial done 2026-12-23 (docs/reports/2026-12-23-interiors.md): clearly better cloth, stone and curtains for about
  $0.05 a picture at 2K, but a curtain became a wooden screen. Use the interactions endpoint, header x-goog-api-key.
- Guard: compare edges with our picture, and colours per element (the curtain kept its edges); walls, openings and furniture moved → keep ours and say so.
- The file name and metadata say that an image model finished it; never a source for quantities or drawings.

**Done when:** living room and plan finished with one command, the changed curtain of the trial is caught; `check: ok`; push.

**Out of scope:** AI video, AI layouts, any call in CI.
