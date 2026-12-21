# bimowl progress report — 2026-12-21 — Phase 0 interim

At most 40 lines. Raw data: `python3 scripts/progress.py`.

## Summary
Phase 0 has a working model core, language v0, resolver, `bimowl check` and `bimowl stats`,
and three example buildings. The first fresh-agent test reached a clean check of a 4-storey
office in 4 runs, using only docs/LANGUAGE.md; its two blocking problems are fixed.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01-model-core | 5b8bb3a | Semantic model, stable path IDs, IFC GlobalIds, builder and queries. |
| 02-language-v0 | db97882 | Grammar doc, hand-written lexer/parser, 6 golden files, ~35 error cases. |
| 03-resolve-and-check | f1249db | Imports, ranges, templates, overrides, hosts; E0101–E0116, W0101–W0104. |
| 04-example-buildings | see STATUS | house, residential-6, tower-30; stats; README numbers by script. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 31 passed, check green | — | green |
| tower-30: source lines / elements / resolve time | 105 / 7,617 / ~21 ms release | — | <150 / ~20,000 / <2 s |
| Fresh-agent test: check runs to clean / file lines | 4 / 65 | — | few |

## Fresh-agent test (subagent, LANGUAGE.md only, 4-storey office brief)
- Hit: E0001 on `remove window 1.C-D` (lexer refused names starting with a digit) → fixed.
- Hit: W0103 on `remove window at C..D/1` (hosted elements had no grid points) → fixed.
- Confusing in the doc, now clarified: how to write dotted names, which grid points `at`
  matches, `on` takes one axis, offsets work in every reference, voids count as openings,
  top-level stairs, one template per level and using overrides instead of copying.
- Not fixed (language change, decide in phase 3/4): a level may not `use` two templates;
  overlaps such as a door over a window are not detected (phase 3 lint).

## New decisions
- D-018 Mm alias; D-019 GlobalId hash; D-020 placement conventions; D-021 language v0;
  D-022 resolver rules.

## Risks and open questions
- tower-30 has 7,617 elements, not ~20,000: the gap is facade detail (panels, mullions,
  railings) the language does not have yet → phase 7/8 adds it; README shows real numbers.
- Derived names make IDs stable, but renaming an axis renames every element on it → accepted
  (D-011), revisit when IFC round trips arrive.

## Next
- 05-phase-1-plan: write phase-1 step files (IFC4 writer, GLB, SVG preview, CI validation).
- Needed from the user: none.
