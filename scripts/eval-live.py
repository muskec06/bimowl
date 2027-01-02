#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Live eval runs with an agent that has a shell (docs/EVALS.md, D-039).

  python3 scripts/eval-live.py prepare <task> <run> <agent> <workspace-dir>
      Creates the workspace (task start, brief.req, sample.prices), a `./bw` command in it,
      and evals/runs/<task>/<run>.jsonl with a meta line; prints the prompt for the agent.
  ./bw <command> ...          (inside the workspace; this script's `shim` mode)
      read <file> | write <file> (content on stdin) | any bimowl command (check, test, ...).
      Each call is appended to the run as a `call` record, then executed.
  python3 scripts/eval-live.py finish <task> <run> <total_tokens> [note]
      Appends the usage record the agent runner reported.
  python3 scripts/eval-live.py failed <task> <run> <why>
      Marks a run that did not pass; it is kept and counted as a failure.

Then `python3 scripts/eval.py <task>` replays the run and scores it.
"""
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIMOWL = os.environ.get("BIMOWL", str(ROOT / "target" / "release" / "bimowl"))
TASKS, RUNS = ROOT / "evals" / "tasks", ROOT / "evals" / "runs"


def append(log, rec):
    with open(log, "a", encoding="utf-8") as f:
        f.write(json.dumps(rec) + "\n")


def inside(path):
    return path and not os.path.isabs(path) and ".." not in Path(path).parts


def prompt_text():
    doc = (ROOT / "docs" / "AGENT-PROMPT.md").read_text(encoding="utf-8")
    return doc[doc.index("## Prompt"):]


def prepare(task, run, agent, ws):
    meta = json.loads((TASKS / task / "task.json").read_text())
    ws = Path(ws).resolve()
    if ws.exists():
        shutil.rmtree(ws)
    if meta["start"] is None:
        ws.mkdir(parents=True)
    elif meta["start"] == "start":
        shutil.copytree(TASKS / task / "start", ws)
    else:
        shutil.copytree(ROOT / meta["start"], ws)
    shutil.copy(TASKS / task / "brief.req", ws / "brief.req")
    shutil.copy(ROOT / "examples" / "sample.prices", ws / "sample.prices")
    seen_file(ws).write_text(json.dumps(models(ws)))
    log = RUNS / task / f"{run}.jsonl"
    log.parent.mkdir(parents=True, exist_ok=True)
    log.write_text(json.dumps({"type": "meta", "task": task, "agent": agent, "moved": True}) + "\n")
    bw = ws / "bw"
    bw.write_text(f'#!/bin/sh\nexec python3 "{Path(__file__).resolve()}" shim "{log}" "$@"\n')
    bw.chmod(0o755)
    print(f"""{prompt_text()}
## Tools
Your only tool is the command `./bw`, run from the directory {ws}
(always `cd {ws} && ./bw ...`). Do not read, write or run anything else.
- `./bw read <file>` prints a file, each line after its number and a tab; `./bw write <file> <<'EOF' ... EOF` writes one.
- `./bw test . --final [--also "<report>; <report>"]` (check, brief and clash in one: are you done?), `./bw check . [--mend --write]`,
  `./bw forms <topic> …`, `./bw furnish . <room> --write`, `./bw core . <region> [--persons 8] --write`, `./bw stairs . --mend --write`, `./bw cars --grid <bays>`, `./bw cars . --lay <level> --write`, `./bw structure . --mend --write`, `./bw shots .`, `./bw structure .`, `./bw services .`,
  `./bw cost . --prices sample.prices`, `./bw qto .`, `./bw show . '<id glob>'`, `./bw where . main.bimowl:<n>`,
  `./bw edit <file> --line N --old '<exact line>' --new '<line>' [--line M --old … --new …] [<file 2> --line …] [--rename <type> <new name>] --check . --final [--also "…"]`
Paths are relative to that directory. Use as few calls as you can.

## Task
{(TASKS / task / "task.md").read_text(encoding="utf-8")}""")


def seen_file(ws):
    """Where the last known text of the workspace's models is kept (beside it, not in it)."""
    return ws.parent / f".{ws.name}.seen"


def models(ws):
    return {str(f.relative_to(ws)): f.read_text(encoding="utf-8", errors="replace")
            for f in sorted(ws.rglob("*.bimowl"))}


def shim(log, argv):
    """One recorded call. A model changed by other means (sed, an editor) since the last one is
    recorded first, as the write it was, so that the replay has the same model."""
    ws = Path.cwd()
    seen = seen_file(ws)
    before = json.loads(seen.read_text()) if seen.exists() else models(ws)
    for path, text in models(ws).items():
        if before.get(path) != text:
            append(log, {"type": "call", "tool": "write_file", "outside": True,
                         "arguments": {"path": path, "content": text}})
    code = call(log, argv)
    seen.write_text(json.dumps(models(ws)))
    return code


def call(log, argv):
    if not argv:
        print("bw: give a command (read, write, check, test, clash, ...)")
        return 2
    if argv[0] == "read":
        path = argv[1] if len(argv) > 1 else ""
        append(log, {"type": "call", "tool": "read_file", "arguments": {"path": path}})
        if not inside(path):
            print(f"bw read: {path!r} must be a relative path inside the workspace")
            return 1
        try:
            # numbered, as agents' own tools show a file
            for n, line in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), 1):
                print(f"{n:>4}\t{line}")
            return 0
        except OSError as e:
            print(f"bw read: {e}")
            return 1
    if argv[0] == "write":
        path = argv[1] if len(argv) > 1 else ""
        content = sys.stdin.read()
        append(log, {"type": "call", "tool": "write_file",
                     "arguments": {"path": path, "content": content}})
        if not inside(path):
            print(f"bw write: {path!r} must be a relative path inside the workspace")
            return 1
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        Path(path).write_text(content, encoding="utf-8")
        print(f"wrote {path}: {len(content.splitlines())} lines")
        return 0
    append(log, {"type": "call", "tool": argv[0], "argv": argv})
    if argv[0] == "mcp":
        print("bw: mcp is not available here")
        return 2
    return subprocess.run([BIMOWL, *argv]).returncode


def finish(task, run, total, note=""):
    rec = {"type": "usage", "total_tokens": int(total)}
    if note:
        rec["note"] = note
    append(RUNS / task / f"{run}.jsonl", rec)


def failed(task, run, why):
    append(RUNS / task / f"{run}.jsonl", {"type": "outcome", "success": False, "why": why})


def main(a):
    if a[:1] == ["prepare"] and len(a) == 5:
        prepare(*a[1:])
    elif a[:1] == ["shim"] and len(a) >= 2:
        return shim(a[1], a[2:])
    elif a[:1] == ["finish"] and len(a) in (4, 5):
        finish(*a[1:])
    elif a[:1] == ["failed"] and len(a) == 4:
        failed(*a[1:])
    else:
        print(__doc__.strip())
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
