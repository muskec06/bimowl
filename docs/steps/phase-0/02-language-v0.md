# Phase 0 / 02 — Language v0

**Goal:** Fix the first version of the `.bimowl` language (docs/PROJECT.md §4) and parse it.

**To do**
- docs/LANGUAGE.md: the grammar and one example per statement, at most 120 lines. Statements:
  `building`, `grid`, `level`, `levels … use`, `type`, `template`, `override`, element
  statements (column, wall, slab, beam, door, window, space) and `import`.
- Design test before coding: write the 30-storey tower from PROJECT.md §7 by hand in the draft
  syntax; it must stay under 150 lines and need no raw coordinates. Adjust the syntax until it does.
- `bimowl-core::lang`: hand-written lexer and recursive-descent parser → AST with source spans
  (line, column). No parser-generator dependency (D-003).
- Syntax errors as `Diagnostic` (D-006) with a hint where one is obvious; the parser recovers
  at the next line so one run reports several errors.
- Golden tests: valid files → AST summary; broken files → expected diagnostics.

**Done when:** check is clean; the hand-written tower parses; golden tests cover every
statement and at least 10 error cases; push.

**Out of scope:** Name resolution, templates being expanded, the semantic model, the CLI command.
