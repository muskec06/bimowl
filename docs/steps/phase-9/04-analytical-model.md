# Phase 9 / 04 — Analytical model export

**Goal:** An engineer starts from our members and loads, not from a blank page.

**To do**
- Nodes, members and surfaces on axes, joined where the load path says so; no gaps from offsets.
- IFC4 `IfcStructuralAnalysisModel` with members, connections and load groups, in a file of its
  own (`build --analytical out.ifc`); a plain CSV of nodes, members and loads beside it.
- CI oracle: IfcOpenShell validates it; every member node is connected; the sum of the loads
  equals the take-down of step 02.
- Optional check with PyNite (MIT) in CI only: reactions under self weight equal the weight.

**Done when:** the three examples pass both oracles; push.

**Out of scope:** Solving in bimowl, supports other than fixed or pinned feet.
