# Phase 10 / 03 — DWG through a converter

**Goal:** `bimowl draw … --dwg` when the user has a converter, a clear message when not.

**Facts (2026-12-22):** LibreDWG (GPL-3.0, 0.14) has `dxf2dwg`; its manual calls it experimental and
its default is R2000. ODA File Converter is free of charge but not free software: its agreement
allows use for conversion and forbids passing it on.

**To do**
- Find a converter on the path or by flag and run it as a separate process on our DXF; bimowl
  ships, downloads and links neither (D-003). Without one: one line with a hint.
- Report which converter wrote the file and which DWG version.
- CI with LibreDWG as a tool, if it can be installed there: DXF → DWG → DXF keeps the number of
  entities per layer. If it loses something, write down what.

**Done when:** a stand-in converter covers found, missing and failing in tests; the way there and
back is measured or the reason why not is written down; push.

**Out of scope:** An own DWG writer. Accepting ODA's agreement: only the owner can, on request.
