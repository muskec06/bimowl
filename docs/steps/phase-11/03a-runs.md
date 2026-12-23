# Phase 11 / 03 — Main runs

**Goal:** Ducts, pipes and trays are elements placed by relation, never by coordinates.

**Split:** 03a (done) types, `along`/`from … to`, heights, takeoff. 03b routes through rooms.

**To do**
- Types: `type duct SUP section 500x300 medium air`, `type pipe`, `type tray` (`diameter` for round).
- Placement: `duct SUP from shaft.air through corridor to office-1 under beams` — from a shaft along
  the middle line of the rooms named, with branches square to it; or `along <axis> from … to …
  offset …` as a beam. Height by relation: `under slab`, `under beams`, `above ceiling`, with a gap.
- Two runs in one corridor lie side by side in file order. IDs are stable (D-011).
- Bends are straight pieces that meet; no fittings.
- Kinds `Duct`, `Pipe`, `Tray` in the core, bodies in bimowl-geom, `show`, `stats`, `qto` (length and
  surface by type). Too big for one session: 03a types and `along`, 03b routes through rooms.

**Done when:** a corridor of examples/office has supply, extract and a tray in under ten lines and
the lengths match a hand calculation; push.

**Out of scope:** Sizing, pressure loss, slopes of drains, routing by search, terminals and devices.
