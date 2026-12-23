# Phase 11 / 05a — Services in IFC and cost

**Goal:** Runs arrive in IFC and cost like every other element (05b: drawings and looks).

**To do**
- Take the exception for runs out of scripts/ifc-roundtrip.py and the note out of `build`.
- IFC: `IfcDuctSegment`, `IfcPipeSegment`, `IfcCableCarrierSegment` with quantities, grouped in an
  `IfcDistributionSystem` per medium and shaft; validated by scripts/ifc-validate.py in the
  IfcOpenShell kernel and by the Revit rules (D-093). Our import reads them back.
- Price lines for ducts, pipes and trays in examples/sample.prices.

**Done when:** round trip within 0.5 % for the office and tests/fixtures/runs; push.

**Out of scope:** Fittings, port connections, segments of foreign files.
