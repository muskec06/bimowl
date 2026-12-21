# Phase 7 / 01 — Parameters

**Goal:** A number that drives the design is written once and can be varied from outside.

**To do**
- `let bay = 7500` (project statement; lengths and plain numbers). A name or an expression
  (`+ - * /`, parentheses) is accepted wherever the language takes a number or a length:
  `every bay`, `+(core/2, 0)`, `height floor-700`.
- `--set bay=8100` on every command that loads a model (repeatable); MCP `set` argument.
- Diagnostics: unknown name, defined twice, cycle, division by zero, unused `let` (warning),
  each located, with a hint for near names.
- LANGUAGE.md, the agent prompt card, golden language test; prompt size stays in its budget.

**Done when:** tower-30 with `--set` on its bay builds with zero errors and the existing
golden outputs stay byte-identical; push.

**Out of scope:** Functions, conditions, loops, units other than those the lexer knows.
