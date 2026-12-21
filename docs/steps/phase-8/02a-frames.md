# Phase 8 / 02a — Frames

**Goal:** Windows and doors have depth: frames, sashes, panes, leaves.

**To do**
- Window and door types: `frame 60 [panes 2x1] [material aluminium]`, doors `infill glass`;
  sensible defaults, so today's models look better without an edit.
- Detail is generated when it is written out (GLB, preview, elevations, IFC), never listed as
  elements in the model; `build --detail low|high`, low by default for IFC.
- Glass area in the takeoff, also after an IFC round trip.

**Done when:** residential-6 shows sashes in elevation and preview, the default IFC keeps its
element count, tower-30 compiles under 2 s; push.

**Out of scope:** Curtain walls (02b), opening directions and hardware, shading devices.
