# Phase 37 / 01 — Pressure of heating

**Goal:** The model says what pump its radiators ask for.

**To do**
- `bimowl heat --pipes` already finds ways, watts and sizes: add for each radiator the drop along its way there and back (friction by size, flow and stuff of the pipe; bends and valves as a share), the farthest one, m3/h and kPa of the pump.
- What friction rests on is told with its source; one worked example of an open text is met in a test.
- `rule heat pressure max …`: a way that asks more is a warning with the size that would do.

**Done when:** `heat --pipes` names the farthest radiator and the pump; a new docs/PIPES.md says what is left out.

**Out of scope:** Settings of valves, curves of real pumps.
