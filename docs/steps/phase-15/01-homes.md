# Phase 15 / 01 — Homes as a thing of the model

**Goal:** A buyer buys a home, and the model only knows rooms.

**To do**
- A home is the rooms before one dot (`flat-1.living`, as `rules tr` already reads them); a line gives it a type name. How many rooms it has (`2+1`) is read from their uses, never typed.
- `bimowl homes`: per home and per type the net area, gross area, balconies, count, storeys, side it faces; net to gross; the mix of the building; `--json`, `--csv`.
- Net and gross as the regulation defines them: read the article, quote it in docs/RULES.md; where walls and shafts are shared, say who gets which part. The rooms of a home always add up to its net area.
- Same type means same rooms, turned or mirrored too; a warning where two homes of one type differ, and where a room belongs to no home.
- Brief: `require home 2+1 count >= 12`, `require home type A net >= 60 m2`. IFC: one IfcZone for each home, checked by IfcOpenShell.

**Done when:** residential-6 and the flat fixture list their homes, areas agree with a hand calculation; push.

**Out of scope:** Prices (08), pages (05).
