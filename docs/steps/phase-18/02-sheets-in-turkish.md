# Phase 18 / 02 — Working drawings in the language of the model

**Goal:** With `language tr` (or `de`) the whole set reads in that language, not the coloured plans alone.

**To do**
- Words of plans, sections, elevations, site plan, lists, cover and title block from one table (as assets/rooms.txt), decimal comma where it is usual; English stays byte for byte as it is.
- Title block and cover also in DXF (and so DWG); letters like ş and ğ in DXF text.
- A test that no English word of the table is left on a Turkish sheet.

**Done when:** `draw examples/villa --all` with `language tr` is a Turkish set as PDF and DXF, looked at.

**Out of scope:** Messages of the program; translation of the docs.
