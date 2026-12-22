# Phase 10 / 05 — Revit

**Goal:** The shortest honest way from a bimowl model into Revit.

**Facts (2026-12-22):** Autodesk's Revit MCP server is a technical preview for Revit 2027.2 and later;
it runs on the user's Windows computer beside Revit and offers read, write and experimental tools.
IFC import was not found in its description, nor its licence terms: read both first.

**To do**
- Our IFC for Revit: names, levels, types and materials as its importer maps them, from its
  documentation; an IDS file that checks this in CI.
- A recipe for an agent with both servers: bimowl designs, Revit receives; what goes by IFC and
  what by tool calls; how a later change is sent (stable ids, D-011).
- If the preview cannot do it, say so and stop at the IFC way.

**Done when:** the IDS check passes on the examples; the recipe names what is untested; push.

**Out of scope:** An own add-in, RVT files, a Revit licence.
**Owner, optional:** open tower-30.ifc in Revit and say what is wrong (PROJECT.md §7).
