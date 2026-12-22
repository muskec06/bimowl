# Phase 10 / 01b — Transfer beams

**Goal:** A wide podium with thick columns and a slimmer tower above is judged fairly.

**Why (2026-12-22):** The owner asked about buildings that are no plain prisms. A trial (two parking
levels, a podium, a set-back tower with a cut corner) resolved and drew well, but a column on a
transfer beam was "on nothing" (W0504), its load did not reach the beam, and it clashed with the
beams it passes.

**To do**
- A column or bearing wall may start on a beam whose ends are held; its load follows the beam.
- A pre-sizing rule for the bending of such beams; no "thick" warning for them.
- A column on a beam's line is no clash. The analytical model joins them.

**Done when:** shares and moment match a hand calculation in tests; the examples and the recorded
runs keep their results; push.

**Out of scope:** Shear, floor load on the beam, frame action.
