# Archive of changed decisions (moved from docs/DECISIONS.md)

| No | Date | Step | Decision | Reason |
| --- | --- | --- | --- | --- |
| D-016 | 2026-12-21 | planning | Visuals: no renderer of our own and no separate render project. Phase 1 gives GLB with per-type materials and a dependency-free axonometric SVG preview; phase 9 adds an optional headless-Blender render bridge (separate process); phase 10 a web viewer and gallery; promotion videos use tinythree/tinyreel | Photoreal rendering is solved by existing tools; our value is the model. The SVG preview also lets the agent check its result by eye → changed by D-017 |
