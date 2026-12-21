# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Size of the agent prompt files: bytes and estimated tokens (bytes / 4, an estimate, not a
tokenizer count). Exit 1 when docs/AGENT-PROMPT.md is over the 2,500-token budget."""
import os
import sys

ROOT = os.path.join(os.path.dirname(__file__), "..")
BUDGET = 2500

over = False
for name in ["docs/AGENT-PROMPT.md", "AGENTS.md"]:
    n = os.path.getsize(os.path.join(ROOT, name))
    tokens = n // 4
    print(f"{name}: {n:,} bytes, ~{tokens:,} tokens (estimated, bytes/4)")
    over |= name == "docs/AGENT-PROMPT.md" and tokens > BUDGET
sys.exit(1 if over else 0)
