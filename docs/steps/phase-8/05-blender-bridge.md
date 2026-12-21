# Phase 8 / 05 — Blender bridge

**Goal:** `bimowl render <model> --shot street` writes a PNG.

**To do**
- New crate `bimowl-render`: writes the high-detail GLB and a small JSON (camera, sun, looks),
  then runs Blender headless as a separate process with a script of ours (D-017). Nothing of
  Blender is linked, imported or shipped; the program is found by `--blender` or on PATH.
- Pin the Blender version; `scripts/setup-blender.sh` downloads it with its checksum for the
  container and CI only. Without Blender the command says so in one line with a hint.
- `--draft` (small, few samples) for agents. Measure draft and full time on 4 CPU cores and
  write both in the handoff note.
- CI: one draft render of the house on demand (workflow_dispatch), image as an artifact.
- DECISIONS line: version, separate process, fallback (GLB and SVG preview stay without it).

**Done when:** a draft of each example renders in the container; images are looked at, sent to
the user and not committed; push.

**Out of scope:** Textures, video, other renderers.
