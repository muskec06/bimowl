# Phase 21 / 01 — One answer

**Goal:** An agent that has a clean model knows it and stops. The live runs of 20/07 had right models after a third of their calls; the rest went into looking.

**To do**
- `eval.py` counts beside the calls the call after which the model was clean for good, in docs/EVALS.md too.
- Words both models used for points: `fused`, `heater`, `fixed` mean `power`. An error in one line no longer hides those of the lines below (`fused` hid the well that was too short).
- One call for what took five: `forms works interiors homes` said where topics are listed, `draw --all --tell` in a few lines a sheet, `draw --site --tell`, `furnish . kitchen bath --with shower`, `<command> --help`.
- `test --final` says what the sheets of `sheets rooms …` hold, so nobody has to look for it.

**Done when:** the recorded runs of storey-new and fitter-new meet no refusal that is not a fault of the design.

**Out of scope:** Live runs (06).
