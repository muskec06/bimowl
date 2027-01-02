#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Where the calls of the live runs go (phase 39): what they are spent on, before the design is right and after,
and which message stands for how many rounds of mending. Replays the recorded runs with the bimowl of today.

    BIMOWL=<binary> python3 scripts/eval-calls.py [task …] [--agent opus] [--newest 40] [--run <task>/<run>]

--newest N: the N runs recorded last; older ones were not told much of what is said today. --run: one run, call by call."""
import collections
import importlib.util
import json
import re
import statistics
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

spec = importlib.util.spec_from_file_location("evals", Path(__file__).with_name("eval.py"))
ev = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ev)

KINDS = {"write_file": "write", "edit": "write", "furnish": "write", "stairs": "write", "test": "judge", "check": "judge",
         "clash": "judge", "read_file": "read", "forms": "learn", "rules": "learn"}


def kind(call):
    argv = call.get("argv", [])
    if "--help" in argv or argv[:1] == ["help"]:
        return "learn"
    return KINDS.get(call["tool"], "look")


def said(out):
    """Messages of one answer, without where they stand: code and its first words."""
    found = set()
    for line in out.splitlines():
        m = re.match(r"\S+?:\d+:\d+ (error|warning) ([A-Z]\d+) (.*)", line)
        if m:
            words = re.sub(r"\S*[\d/\"'`]\S*", "…", m[3])
            found.add((m[2], re.sub(r"(… ?)+", "… ", words)[:60].strip()))
    return found


def walk(task, run, tmp):
    meta, ws = ev.workspace(task, tmp)
    lines = [json.loads(x) for x in run.read_text().splitlines() if x.strip()]
    moved = any(x.get("moved") for x in lines if x.get("type") == "meta")
    mcp, steps, right = ev.Mcp(ws), [], None
    for x in lines:
        if x.get("type") != "call":
            continue
        args = x.get("arguments", {})
        if x["tool"] in ("write_file", "read_file"):
            out, err = getattr(ev, x["tool"])(ws, args)
        elif "argv" in x:
            out, err = ev.cli(ws, x["argv"], moved)
        else:
            out, err = mcp.call(x["tool"], args)
        k = kind(x)
        if k == "write":
            right = (right if right is not None else len(steps)) if ev.without_fault(ws, meta) else None
        steps.append((k, x, said(out), err, out))
    mcp.close()
    return steps, right


def main(argv):
    opts = {k: argv[argv.index(k) + 1] for k in ("--agent", "--newest", "--run") if k in argv}
    given = [a for i, a in enumerate(argv) if not a.startswith("--") and (i == 0 or argv[i - 1] not in opts)]
    runs = collections.defaultdict(list)
    for run in sorted(ev.RUNS.glob("*/*.jsonl")):
        task = run.parent.name
        agent = json.loads(run.read_text().splitlines()[0]).get("agent", "?")
        if "subagent" not in agent or given and task not in given or opts.get("--agent", "") not in agent:
            continue
        runs[task, agent].append(run)
    if "--run" in opts:
        task, name = opts["--run"].split("/")
        with tempfile.TemporaryDirectory() as tmp:
            steps, right = walk(task, ev.RUNS / task / f"{name}.jsonl", Path(tmp))
        for i, (k, x, codes, err, out) in enumerate(steps, 1):
            what = " ".join(map(str, x.get("argv") or [x["tool"], x.get("arguments", {}).get("path", "")]))
            print(f"{i:3} {k:5} {'!' if err else ' '} {what[:110]!r} {' '.join(sorted({c for c, _ in codes}))}")
        print(f"right after {right + 1 if right is not None else '–'}")
        return 0
    if "--newest" in opts:
        log = ["git", "-C", str(ev.ROOT), "log", "--format=", "--diff-filter=A", "--name-only", "--", "evals/runs"]
        names = [Path(x).relative_to("evals/runs") for x in subprocess.check_output(log, text=True).split()]
        names = [x for x in names if any(ev.RUNS / x in r for r in runs.values())][: int(opts["--newest"])]
        runs = {k: [r for r in v if r.relative_to(ev.RUNS) in names] for k, v in runs.items()}
    jobs = []
    with tempfile.TemporaryDirectory() as tmp, ThreadPoolExecutor(4) as pool:
        for (task, agent), all_ in runs.items():
            for run in all_:
                own = Path(tmp) / task / run.stem
                own.mkdir(parents=True)
                jobs.append((f"{task}/{run.stem}", pool.submit(walk, task, run, own)))
        done = [(name, j.result()) for name, j in jobs]
    spent, rounds, met, example = collections.Counter(), collections.Counter(), collections.Counter(), {}
    refused, looks = collections.Counter(), collections.Counter()
    for name, (steps, right) in done:
        for i, (k, x, codes, err, out) in enumerate(steps):
            late = right is not None and i > right
            spent[k, late] += 1
            if k == "look":
                argv = x.get("argv", [x["tool"]])
                flags = sorted({a for a in argv[1:] if a.startswith("--") and a not in ("--json",)})
                looks[" ".join([argv[0], *flags[:2]]), late] += 1
            if err and k in ("look", "learn") or err and k == "write" and not codes:
                refused[re.sub(r"\S*[\d/\"'`]\S*", "…", (out.splitlines() or [""])[0])[:90]] += 1
        seen = set()
        for k, x, codes, err, out in steps:
            if k in ("judge", "write"):
                for c in codes:
                    rounds[c] += 1
                    seen.add(c)
                    example.setdefault(c, name)
        met.update(seen)
    n = len(done)
    total = sum(spent.values())
    print(f"{n} runs, {total} calls; {total / max(n, 1):.1f} a run")
    rounds_of = sorted(sum(k == "write" for k, *_ in steps[: right + 1]) for _, (steps, right) in done if right is not None)
    if rounds_of:
        print(f"{len(rounds_of)} came right, after {statistics.median(rounds_of):g} rounds of writing (median)")
    for k in ("learn", "read", "write", "judge", "look"):
        print(f"  {k:6} {spent[k, False]:5} until right, {spent[k, True]:5} after")
    names = collections.Counter()
    for (what, _), r in looks.items():
        names[what] += r
    print("looks (until right, after):")
    for what, _ in names.most_common(25):
        print(f"  {looks[what, False]:5} {looks[what, True]:5}  {what}")
    print("messages by the answers they stood in (answers, runs, first seen in):")
    for c, r in rounds.most_common(40):
        print(f"  {r:4} {met[c]:3}  {c[0]} {c[1]}  [{example[c]}]")
    print("calls refused or failed:")
    for c, r in refused.most_common(15):
        print(f"  {r:4}  {c}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
