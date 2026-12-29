# Phase 28 / 05 — Circuits in the IFC and in works

**Goal:** Another program sees which point hangs on which circuit, and works count only what is new.

**To do**
- IFC: the board as IfcElectricDistributionBoard, circuits as IfcDistributionCircuit with their points; validator, round trip and our own import.
- After a `works` line points and cables that stand stay (as D-240 for pipes); `works` lists what is new per circuit.

**Done when:** scripts/ifc-validate.py is clean on the villa; `refit-pipes` says what its bathroom needs of the electrician.

**Out of scope:** Data and weak current.
