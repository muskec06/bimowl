#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Replays recorded agent sessions against the current bimowl and scores them (docs/EVALS.md).

Usage: python3 scripts/eval.py [--json] [--verbose] [--readme | --readme-check] [task ...]

For every task in evals/tasks (or the ones named) and every run in evals/runs/<task>/*.jsonl:
copy the task's start into a fresh workspace (with brief.req and examples/sample.prices),
send each recorded tool call to `bimowl mcp --root <workspace>` (or, for write_file, write
the file), then score: success = check, test and clash all clean and no more tool calls
than the task allows, and the outputs named in its `expect` match (warnings the start of the
task has already do not count). Tokens come from the run's usage records; without them they are
estimated as bytes / 4 of prompt, messages, arguments and results, and marked "est".
The start of every task must fail its brief (else the task tests nothing).
--readme writes the table into docs/EVALS.md and its last lines into README.md, --readme-check
fails if they are out of date.
"""
import json
import re
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIMOWL = os.environ.get("BIMOWL", str(ROOT / "target" / "release" / "bimowl"))
BIMOWL = str(Path(BIMOWL).resolve())  # commands run inside a workspace
TASKS, RUNS = ROOT / "evals" / "tasks", ROOT / "evals" / "runs"
PROMPT = ROOT / "docs" / "AGENT-PROMPT.md"
START, END = "<!-- evals:start -->", "<!-- evals:end -->"
VERBOSE = "--verbose" in sys.argv


def workspace(task, tmp):
    meta = {**json.loads((TASKS / task / "task.json").read_text()), "task": task}
    ws = Path(tmp) / task
    if meta["start"] is None:
        ws.mkdir(parents=True)
    elif meta["start"] == "start":
        shutil.copytree(TASKS / task / "start", ws)
    else:
        shutil.copytree(ROOT / meta["start"], ws)
    shutil.copy(TASKS / task / "brief.req", ws / "brief.req")
    shutil.copy(ROOT / "examples" / "sample.prices", ws / "sample.prices")
    return meta, ws


def clean(ws, model):
    """(check, test, clash) all clean on the workspace model."""
    m = str(ws / model)
    if not (Path(m) / "main.bimowl").exists() and not Path(m).is_file():
        return False
    for cmd in (["check", m], ["test", m, "--brief", str(ws / "brief.req"), "--final"], ["clash", m]):
        if subprocess.run([BIMOWL, *cmd], capture_output=True).returncode != 0:
            return False
    return True


class Mcp:
    def __init__(self, root):
        self.p = subprocess.Popen([BIMOWL, "mcp", "--root", str(root)], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, text=True)
        self.n = 0
        self.ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": {"name": "bimowl-eval", "version": "0"}})

    def ask(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method,
                                       "params": params}) + "\n")
        self.p.stdin.flush()
        return json.loads(self.p.stdout.readline())

    def call(self, tool, args):
        r = self.ask("tools/call", {"name": tool, "arguments": args})
        if "error" in r:
            return r["error"]["message"], True
        res = r["result"]
        return "\n".join(c["text"] for c in res["content"]), res["isError"]

    def close(self):
        self.p.stdin.close()
        self.p.wait()


def write_file(ws, args):
    path = args.get("path", "")
    if not path or os.path.isabs(path) or ".." in Path(path).parts:
        return f"write_file: path {path!r} must stay inside the workspace", True
    f = ws / path
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text(args.get("content", ""), encoding="utf-8")
    return f"wrote {path}: {len(args.get('content', ''))} bytes", False


def read_file(ws, args):
    path = args.get("path", "")
    if not path or os.path.isabs(path) or ".." in Path(path).parts:
        return f"read_file: path {path!r} must stay inside the workspace", True
    try:
        return (ws / path).read_text(encoding="utf-8"), False
    except OSError as e:
        return f"read_file: {e}", True


def strays(ws, argv):
    """Whether --line does not read the --old text. `edit` refused that until it learnt to find lines
    that moved; the agent then tried again, so a run recorded before is replayed with the refusal."""
    if argv[:1] != ["edit"] or "--line" not in argv or "--old" not in argv:
        return False
    try:
        at = int(argv[argv.index("--line") + 1])
        lines = (ws / argv[1]).read_text(encoding="utf-8").splitlines()
        return lines[at - 1].rstrip() != argv[argv.index("--old") + 1].split("\n")[0].rstrip()
    except IndexError:
        return True
    except (OSError, ValueError):
        return False


def cli(ws, argv, moved=True):
    """A bimowl command line recorded by scripts/eval-live.py, run in the workspace."""
    if not moved and strays(ws, argv):
        return "refused: the line reads otherwise", True
    text = {i + 1 for i, a in enumerate(argv) if a in ("--old", "--new")}  # line text, not paths
    paths = [a for i, a in enumerate(argv) if i not in text]
    if not argv or argv[0] == "mcp" or any(os.path.isabs(a) or ".." in Path(a).parts
                                           for a in paths):
        return f"refused: {argv}", True
    r = subprocess.run([BIMOWL, *argv], cwd=ws, capture_output=True, text=True)
    return (r.stdout + r.stderr).rstrip(), r.returncode != 0


def warnings(out):
    """The warnings of `check` without where, how often and on which level they stand."""
    found = re.findall(r"(?m)^\S+ warning (W\d+ .*?)(?: \(×\d+\))?$", out)
    # a storey the task makes higher is a deeper fall, not another fault
    found = [re.sub(r": one falls [\d.]+ m$", "", w) for w in found]
    return [re.sub(r"\b[A-Z]+\d*/|(?<= on )[A-Z]+\d*\b", "", w) for w in found]


def given(ws, meta, out):
    """The output of `check` without the warnings that the start of the task has already: checks
    that came later find faults in it that no brief asks to mend and no agent was told of."""
    if meta["start"] is None:
        return out
    start = TASKS / meta["task"] / "start" if meta["start"] == "start" else ROOT / meta["start"]
    r = subprocess.run([BIMOWL, "check", str(start)], capture_output=True, text=True)
    known = set(warnings(r.stdout))
    now = warnings(out)
    left = [w for w in now if w not in known]
    if not now or left:
        return out
    return re.sub(r"(?m)^ok with \d+ warnings?", "ok", "\n".join(
        x for x in out.split("\n") if " warning W" not in x and not x.startswith("  hint:")))


def shows(ws, meta):
    """What the brief cannot see: the output of `bimowl <command> <model>` must match."""
    def ok(command, pattern):
        name, *more = command.split()
        r = subprocess.run([BIMOWL, name, meta["model"], *more], cwd=ws, capture_output=True, text=True)
        out = given(ws, meta, r.stdout) if name == "check" else r.stdout
        return r.returncode == 0 and re.search(pattern, out) is not None
    return all(ok(*e) for e in meta.get("expect", []))


def without_fault(ws, meta):
    """Whether the design is done after this call: brief met, no clash, no warning of its own."""
    def out(*cmd):
        r = subprocess.run([BIMOWL, *cmd], cwd=ws, capture_output=True, text=True)
        return r.stdout if r.returncode == 0 else " warning "
    m = meta["model"]
    if " warning " in out("test", m, "--brief", "brief.req", "--final"):
        return " warning " not in given(ws, meta, out("check", m)) and clean(ws, m)
    return True


def replay(task, run, tmp, keep=None):
    """Scores one run; `keep`: a folder that gets the files as the agent left them."""
    meta, ws = workspace(task, tmp)
    started = clean(ws, meta["model"]) and shows(ws, meta)
    lines = [json.loads(x) for x in run.read_text().splitlines() if x.strip()]
    nbytes = len(PROMPT.read_bytes()) + len((TASKS / task / "task.md").read_bytes())
    usage = [x for x in lines if x.get("type") == "usage"]
    # what is left out of a record too long to keep counts all the same
    calls, errors = sum(x.get("left_out", 0) for x in lines if x.get("type") == "meta"), 0
    right = None  # the call after which the design was without a fault and stayed so
    moved = any(x.get("moved") for x in lines if x.get("type") == "meta")
    mcp = Mcp(ws)
    for x in lines:
        if x.get("type") == "message":
            nbytes += len(x.get("text", "").encode())
        elif x.get("type") == "call":
            calls += 1
            args = x.get("arguments", {})
            if x["tool"] == "write_file":
                out, err = write_file(ws, args)
            elif x["tool"] == "read_file":
                out, err = read_file(ws, args)
            elif "argv" in x:
                out, err = cli(ws, x["argv"], moved)
            else:
                out, err = mcp.call(x["tool"], args)
            errors += err
            if x["tool"] in ("write_file", "edit", "furnish", "stairs") or args.get("write") or "--write" in x.get("argv", []):
                right = (right or calls) if without_fault(ws, meta) else None
            if VERBOSE:
                print(f"--- {x['tool']} {json.dumps(args)}\n{out}")
            # run times vary; count them as a fixed-width placeholder
            stable = re.sub(r"\d+(\.\d+)? ms", "<t> ms", out)
            nbytes += len(json.dumps(args).encode()) + len(stable.encode())
    mcp.close()
    ok = clean(ws, meta["model"]) and shows(ws, meta) and calls <= meta["max_calls"]
    if usage:
        tokens = sum(u.get("total_tokens", u.get("input_tokens", 0) + u.get("output_tokens", 0))
                     for u in usage)
        est = False
    else:
        tokens, est = nbytes // 4, True
    agent = next((x.get("agent", "?") for x in lines if x.get("type") == "meta"), "?")
    if keep:
        shutil.copytree(ws, keep, dirs_exist_ok=True)
    shutil.rmtree(ws)
    # a recorded run that failed stays a failure; it only must not change unnoticed
    known = next((x for x in lines if x.get("type") == "outcome"), {"success": True})
    return {"task": task, "run": run.stem, "as_recorded": ok == known["success"],
            "why": known.get("why", ""), "agent": agent, "start_clean": started,
            "success": ok, "calls": calls, "right_after": right, "tool_errors": errors, "tokens": tokens,
            "tokens_estimated": est}


def table(results):
    rows = ["| Task | Agent | Runs | Success | Median tool calls | … until right | Median tokens |",
            "| --- | --- | ---: | ---: | ---: | ---: | ---: |"]
    agents = sorted({r["agent"] for r in results})
    for task in sorted({r["task"] for r in results}):
        for agent in agents:
            rs = [r for r in results if r["task"] == task and r["agent"] == agent]
            if not rs:
                continue
            right = [r["right_after"] for r in rs if r["right_after"]]
            right = f"{statistics.median(right):g}" if right else "–"
            est = " (est.)" if any(r["tokens_estimated"] for r in rs) else ""
            rows.append(f"| {task} | {agent} | {len(rs)} | {sum(r['success'] for r in rs)}/{len(rs)} "
                        f"| {statistics.median(r['calls'] for r in rs):g} | {right} | "
                        f"{statistics.median(r['tokens'] for r in rs):,.0f}{est} |")
    rows.append("")
    for agent in agents:
        rs = [r for r in results if r["agent"] == agent]
        rows.append(f"- {agent}: {sum(r['success'] for r in rs)}/{len(rs)} runs pass, median "
                    f"{statistics.median(r['calls'] for r in rs):g} tool calls, median "
                    f"{statistics.median(r['tokens'] for r in rs):,.0f} tokens per task.")
    rows.append("\n… until right: the call after which the design met its brief, without clashes and warnings, for good "
                "(median of the runs that got there, by the checks of today); what follows is looking. "
                "Runs are replayed with the commands of today: where these write other lines, later edits of a run miss.")
    rows.append("\nTokens marked est. are bytes / 4 of prompt, messages, tool arguments and "
                "results. Subagent totals are reported by Claude Code and include the subagent's "
                "own system prompt and tool definitions, so most of them is fixed overhead.")
    return "\n".join(rows)


def main(argv):
    flags = {a for a in argv if a.startswith("--")}
    names = [a for a in argv if not a.startswith("--")] or sorted(
        p.name for p in TASKS.iterdir() if p.is_dir())
    results, bad = [], []
    # each run replays in its own folder, so they can go side by side; results keep their order
    with tempfile.TemporaryDirectory() as tmp, ThreadPoolExecutor(4) as pool:
        jobs = {}
        for task in names:
            for run in sorted((RUNS / task).glob("*.jsonl")):
                own = Path(tmp) / task / run.stem
                own.mkdir(parents=True)
                jobs[run] = pool.submit(replay, task, run, own)
        for task in names:
            runs = sorted((RUNS / task).glob("*.jsonl")) if (RUNS / task).is_dir() else []
            if not runs:
                bad.append(f"{task}: no recorded run")
            for run in runs:
                r = jobs[run].result()
                results.append(r)
                if r["start_clean"]:
                    bad.append(f"{task}: the start already meets the brief")
    if "--json" in flags:
        print(json.dumps(results, indent=1))
    else:
        for r in results:
            est = " est" if r["tokens_estimated"] else ""
            state = "pass" if r["success"] else "FAIL"
            state += "" if r["as_recorded"] else " (recorded otherwise)"
            right = f", right after {r['right_after']}" if r["right_after"] else ""
            print(f"{r['task']}/{r['run']}: {state}, {r['calls']} calls{right} "
                  f"({r['tool_errors']} errors), {r['tokens']:,} tokens{est}"
                  + (f"; {r['why']}" if r["why"] else ""))
        ok = sum(r["success"] for r in results)
        print(f"eval: {ok}/{len(results)} runs pass on {len(names)} tasks")
    for b in bad:
        print(f"eval: {b}")
    if "--readme" in flags or "--readme-check" in flags:
        whole = table(results)
        sums = "\n".join(line for line in whole.split("\n") if line.startswith("- "))
        for file, part in (("docs/EVALS.md", whole), ("README.md", sums)):
            text = (ROOT / file).read_text(encoding="utf-8")
            a, b = text.index(START) + len(START), text.index(END)
            new = text[:a] + "\n" + part + "\n" + text[b:]
            if "--readme" in flags:
                (ROOT / file).write_text(new, encoding="utf-8")
            elif new != text:
                print(f"eval: {file} is out of date; run python3 scripts/eval.py --readme")
                return 1
    want_all = "--allow-fail" not in flags
    return 1 if bad or (want_all and not all(r["as_recorded"] for r in results)) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
