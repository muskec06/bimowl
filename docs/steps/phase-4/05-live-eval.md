# Phase 4 / 05 — Live agent eval

**Goal:** Real agents run the eval tasks; tokens per task and success rate are measured and
published in the README from the script (docs/PROJECT.md §7).

**To do**
- First ask the user (cost and external-service decision, CLAUDE.md): which agent/API,
  budget per run, where the key lives (CI secret or local only), how often it runs.
- Runner that starts the agent with docs/AGENT-PROMPT.md and the MCP server, records each
  session in the evals/runs format, then hands it to scripts/eval.py.
- Several runs per task; report success rate, median tool calls and tokens; README table.
- If no API is approved: the step stays partial with the runner tested on a mock agent.

**Done when:** at least one recorded live run per task and the README table; push.

**Out of scope:** Prompt optimisation loops, fine-tuning.
