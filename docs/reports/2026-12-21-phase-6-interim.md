# bimowl progress report — 2026-12-21 — phase 6 interim

## Summary
Phase 6 has 4 of 6 steps done. An IFC4 file can now stand in for a model in every command
that only reads: check, qto, cost, clash, test, stats, show, where, draw and preview. All
quantities of the three examples come back from their own IFC with no measurable difference
(limit 0.5 %). No file written by another tool has been read yet; that is the next step.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-6/01-step-reader | a3dbe7f | Own ISO 10303-21 reader, no dependencies, references checked. |
| phase-6/02-ifclite-adapter | 9292f08 | Decision only: IFClite is not adopted. |
| phase-6/03-ifc-to-model | 29107f4 | IFC4 to levels, elements and prisms; every loss is a W06xx warning. |
| phase-6/04-foreign-takeoff-checks | b44edf6 | Reading commands accept `.ifc`; round-trip table in CI. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 103 passed + ifc, xlsx, ids, dxf, roundtrip | 85 passed | green |
| Quantities model vs re-imported IFC | 0.000 % on every measure, 3 examples | – | ≤ 0.5 % |
| tower-30 IFC (10 MB, 179,623 entities): qto / check / clash | 0.33 / 0.34 / 0.60 s | – | – |

## New decisions
- D-046: own STEP reader. D-047: IFClite not adopted (version churn, Unicode-3.0 licence).
- D-048: import rules: upright extrusions become prisms, the rest is skipped and counted.
- D-049: `.ifc` as a model for reading commands; lines and types recovered from the solids.

## Risks and open questions
- The round trip uses our writer and our reader, so it cannot show a misreading both share.
  → One hand-computed fixture exists; step 05 adds files written by IfcOpenShell.
- Breps, clipped walls and curved profiles are skipped, and real exports use them often.
  → Measure the skip rate in step 05, then reconsider D-047 (the licence is the owner's call).

## Next
- phase-6/05-foreign-fixtures, phase-6/06-phase-7-plan (phase-end report)
- Needed from the user: none; a real IFC4 export (Revit, Archicad) would be a useful test
