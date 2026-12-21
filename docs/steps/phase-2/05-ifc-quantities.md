# Phase 2 / 05 — IFC base quantities and the 0.5 % criterion

**Goal:** Quantities travel with the IFC and agree with an independent reading (§7).

**To do**
- IFC export adds `IfcElementQuantity` sets (Qto_WallBaseQuantities, Qto_SlabBaseQuantities,
  Qto_ColumnBaseQuantities, Qto_BeamBaseQuantities, Qto_SpaceBaseQuantities, door/window
  areas) from `bimowl-qto`, linked with IfcRelDefinesByProperties.
- `scripts/ifc-validate.py` grows a quantity check: IfcOpenShell geometry volumes and areas
  per kind on the house and residential examples vs `bimowl qto --json`, within 0.5 %; and
  the stored Qto values vs the same JSON exactly.
- Golden IFC updated; every difference explained in the commit message.

**Done when:** check and the CI job `ifc-validate` are green with the quantity check; push.

**Out of scope:** Reading foreign IFC quantities (phase 6).
