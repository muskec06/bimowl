# Phase 10 / 06 — Phase 11 plan (gate)

**Goal:** Close phase 10 and write the steps of phase 11 (building services, preliminary design).

**To do**
- Check phase 10 against docs/PROJECT.md §5 and §7; rerun the evals.
- Write docs/steps/phase-11/NN-*.md after D-094:
  1. Room for services: shafts through storeys, plant rooms, ceiling void; checks that wet rooms lie
     over each other and near a shaft, and that a shaft is open on every storey.
  2. Main runs: duct, pipe and cable tray along a corridor or from shaft to room, placed by relation;
     clash with beams, clear height below them, quantities, plans, IFC (`IfcDuctSegment`, …).
  3. An example with services and a live run.
  Devices by rule and rough loads (kW per m²) come only if 1 and 2 prove useful on a real project;
  the numbers per m² need a source from the owner.
- Update STATUS tables; phase 10 notes to docs/history/phase-10.md; phase-end report.
- Remind the owner of the AutoCAD and Revit trials.

**What buildings that are no prisms still need** (from 01d; estimates in sessions, by the size of
01b to 01d; the owner picks which come before publishing)

| What | Now | Work | Sessions |
| --- | --- | --- | ---: |
| Rotated grid | walls, beams and slabs at an angle by points only | a second `grid` with origin and angle, axis names of its own, bubbles and dimensions along it | 3 |
| Split levels | whole storeys | a slab at an offset from its level; what then rests on what | 2 |

**Done when:** phase-11 step files exist, STATUS points at phase-11/01, report pushed.

**Out of scope:** Publishing anything; sizing of cables, pipes or ducts, pressure loss, diagrams.
