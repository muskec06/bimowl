# Phase 8 / 02b — Curtain walls

**Goal:** Glass facades with mullions, panels and spandrels as a wall type.

**To do**
- `type wall CW thickness 150 material glass mullion 50 every 1500 spandrel 700` (a wall type,
  D-061); mullions follow the wall's grid axes.
- Parts come from `Item.parts` like window frames (02a); IFC low writes one body, high the parts.
- Glass area and mullion length in the takeoff; price map and `summary` facade area still right.
- tower-30 gets a curtain wall facade in place of its rows of windows, if brief and evals allow.

**Done when:** a tower-30 elevation shows mullions, its default IFC keeps one element per wall
and compile time stays under 2 s; push.

**Out of scope:** Opening panels, shading devices.
