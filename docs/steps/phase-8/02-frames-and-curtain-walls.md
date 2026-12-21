# Phase 8 / 02 — Frames and curtain walls

**Goal:** Windows, doors and glass facades have depth: frames, mullions, panels.

**To do**
- Window and door types: `frame 60 [panes 2x1] [material aluminium]`; sensible defaults, so
  today's models look better without an edit.
- `type curtain CW1 grid 1500x3400 mullion 50x150 glass 30 spandrel 900`, placed as a wall type;
  mullions follow the wall's grid axes.
- Detail is generated when it is written out (GLB, elevations, IFC parts), never listed as
  elements in the model; `build --detail low|high`, low by default for IFC.
- Glass area and mullion length in the takeoff.

**Done when:** a tower-30 elevation shows mullions, its default IFC keeps its element count and
compile time stays under 2 s; push.

**Out of scope:** Opening directions and hardware, shading devices.
