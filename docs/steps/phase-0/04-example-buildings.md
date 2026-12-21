# Phase 0 / 04 — Example buildings

**Goal:** Three reference buildings that every later phase compiles and measures against.

**To do**
- `examples/house` (2 storeys, load-bearing walls, doors and windows),
  `examples/residential-6` (6 storeys, multi-file project, typical floor + ground-floor override),
  `examples/tower-30` (30 storeys, frame and two cores, the PROJECT.md §7 building).
- `bimowl stats <file|dir>`: element counts per kind and per level, source line count, compile
  time; short table by default, `--json` for scripts.
- Golden tests: `check` and `stats` output of all three examples.
- Fresh-agent test (the first agent eval, in this session, no API key): give a subagent only
  docs/LANGUAGE.md and a one-paragraph brief for a 4-storey building; it must reach a clean
  `bimowl check`. Record tool calls, diagnostics hit and what confused it in
  docs/reports/; fix the language doc or diagnostics that caused avoidable errors.
- CI runs `bimowl check` on every example.
- README: replace the status section with the three examples and their numbers, taken from
  `bimowl stats` by a script (`scripts/readme-numbers.py --check` in check.sh).

**Done when:** check is clean; tower-30 source is under 150 lines and resolves in well under
a second; README numbers are script-checked; push.

**Out of scope:** Geometry and exports; realism beyond what the language supports today.
