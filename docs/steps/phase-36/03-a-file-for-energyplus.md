# Phase 36 / 03 — A file for EnergyPlus

**Goal:** What bimowl knows goes on in a program made for it.

**To do**
- Own crate; `bimowl heat --idf <file>`: zones by room, surfaces with their layers, windows, what adjoins what, simple loads for ideal heating.
- EnergyPlus (BSD-like licence) runs the file in this container, if it can be had; else the file is checked against its own dictionary.

**Done when:** a fixture runs without a severe error, and its yearly heat is told beside ours.

**Out of scope:** Plant, controls, daylight.
