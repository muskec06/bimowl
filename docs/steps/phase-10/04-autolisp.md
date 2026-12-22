# Phase 10 / 04 — AutoLISP target

**Goal:** A plan arrives in an open AutoCAD drawing and can be updated there.

**Facts (2026-12-22):** AutoCAD LT runs AutoLISP since 2024; `entmake` works there for the 2D objects
LT knows; ActiveX for 3D does not. No free interpreter was found to test with.

**To do**
- `draw … --lisp`: the same drawing as the DXF, as `entmake` calls in one command and one undo
  step; plain AutoLISP only, no `vla-` calls, so that LT takes it.
- Running it again replaces what bimowl drew (marked by extended data) and nothing else.
- Test: a small evaluator in scripts/ for exactly the functions we write; layers, counts and
  coordinates equal those of the DXF.

**Done when:** every example's plan passes that comparison; docs say "not run in AutoCAD"; push.

**Out of scope:** Reading changes back, dialogs, AutoCAD itself (owner's computer, optional).
