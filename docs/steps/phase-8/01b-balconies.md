# Phase 8 / 01b — Balconies

**Goal:** One line puts railed balconies on a facade.

**To do**
- `balcony S15 on 1 between A and B depth 1500 railing R11 [each bay]`: a slab outside the facade
  and its railing on the free sides; element names derived like those of windows.
- Balcony area (m2) apart from the floor area; `compare`: a balcony slab must not turn the facade
  behind it into an inner wall or count as gross area (`summary`).
- W0507 (1 m outside the grid) must not fire on balconies; lint: a balcony without a door to it.
- residential-6 gets balconies and balcony doors in its typical floor.

**Done when:** residential-6 has railed balconies in IFC, drawings and preview; goldens and evals
pass; push.

**Out of scope:** Balconies set back into the building, dividers between neighbours.
