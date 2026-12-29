#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""AutoLISP files of `bimowl draw --lisp`, run by a small evaluator (D-092).

Usage: lisp-check.py <example dir> ...

The evaluator knows exactly the AutoLISP functions that the files use and stops at any other.  It
stands for the open drawing: entmake takes only entities whose layer, line type and styles are
there and whose values have the type of their group code.  For every drawing it checks that
  - the command puts the entities of the DXF file into model space, group code by group code;
  - a second run leaves the same entities, and keeps those of the user and of other drawings;
  - entities on a locked layer stay and are counted; on a layout nothing happens;
  - an error in the middle closes the undo step and puts the settings back.
It is not AutoCAD: it shows what the file asks for, not what AutoCAD makes of it.
"""
import collections
import glob
import os
import re
import subprocess
import sys
import tempfile

BIMOWL = os.environ.get("BIMOWL", "target/release/bimowl")
KINDS = {"LINE", "LWPOLYLINE", "HATCH", "CIRCLE", "ARC", "TEXT", "DIMENSION"}
TABLES = {"LTYPE", "LAYER", "STYLE", "DIMSTYLE"}


class LispError(Exception):
    pass


class Sym(str):
    pass


Dot = collections.namedtuple("Dot", "car cdr")
Token = re.compile(r""";[^\n]*|\s+|(?P<t>[()']|"(?:[^"\\]|\\.)*"|[^\s()'";]+)""")
SAYS = {"\\\\": "\\", '\\"': '"', "\\n": "\n"}


def read(text):
    """All forms of a file: lists, dotted pairs, strings, numbers and lower-case symbols."""
    stack, at = [[]], 0
    quotes = [[]]  # how many quotes wait for the next form, per depth

    def put(x):
        for _ in range(quotes[-1].count(1)):
            x = [Sym("quote"), x]
        quotes[-1].clear()
        stack[-1].append(x)

    while at < len(text):
        m = Token.match(text, at)
        if not m:
            raise LispError(f"cannot read {text[at:at + 30]!r}")
        at = m.end()
        t = m.group("t")
        if t is None:
            continue
        if t == "'":
            quotes[-1].append(1)
        elif t == "(":
            stack.append([])
            quotes.append([])
        elif t == ")":
            if len(stack) == 1:
                raise LispError("one ) too many")
            x = stack.pop()
            quotes.pop()
            if len(x) == 3 and x[1] == Sym(".") and isinstance(x[1], Sym):
                x = Dot(x[0], x[2])
            put(x or None)
        elif t[0] == '"':
            put(re.sub(r"\\.", lambda e: SAYS[e.group()], t[1:-1]))
        elif re.fullmatch(r"-?\d+", t):
            put(int(t))
        elif re.fullmatch(r"-?\d+\.\d+", t):
            put(float(t))
        else:
            put(Sym(t.lower()))
    if len(stack) != 1:
        raise LispError(f"{len(stack) - 1} ) missing")
    return stack[0]


def pairs(data):
    """An entity list as flat group codes, points taken apart."""
    out = []
    for x in data:
        if isinstance(x, Dot):
            out.append((x.car, x.cdr))
        elif x[0] == -3:
            out.append((-3, x[1]))
        else:
            out.extend((x[0] + 10 * i, v) for i, v in enumerate(x[1:]))
    return out


def fits(code, v):
    if code <= 9 or 100 <= code <= 109 or 1000 <= code <= 1009:
        return isinstance(v, str) and v.isascii() and "\n" not in v and len(v) < 256
    if code <= 59 or 110 <= code <= 149 or 210 <= code <= 239:
        return isinstance(v, float)
    if code == 340:
        return isinstance(v, Record)
    return isinstance(v, int) and not isinstance(v, bool)


class Record:
    """An entity or a table record; `mark` is the extended data of BIMOWL."""

    def __init__(self, kind, groups, mark):
        self.kind, self.groups, self.mark, self.alive = kind, groups, mark, True

    def get(self, code):
        return next((v for c, v in self.groups if c == code), None)


class Drawing:
    def __init__(self):
        self.apps, self.entities, self.locked = set(), [], set()
        self.vars = {"CMDECHO": 1, "CTAB": "Model", "LTSCALE": 2.0}
        self.tables = {t: {} for t in TABLES}
        for table, name in [("LTYPE", "Continuous"), ("LAYER", "0"), ("STYLE", "Standard")]:
            self.tables[table][name.upper()] = Record(table, [(2, name)], None)
        self.undo, self.steps, self.said, self.fail_at = 0, 0, "", None

    def alive(self):
        return [e for e in self.entities if e.alive]

    def has(self, table, name):
        return isinstance(name, str) and name.upper() in self.tables[table]

    def make(self, data):
        groups = pairs(data)
        kind = groups[0][1] if groups[0][0] == 0 else None
        marks = [v for c, v in groups if c == -3]
        groups = [g for g in groups[1:] if g[0] != -3]
        for c, v in groups:
            if not fits(c, v):
                raise LispError(f"{kind}: group {c} holds {v!r}")
        r = Record(kind, groups, None)
        if kind in TABLES:
            if groups[0] != (100, "AcDbSymbolTableRecord") or not r.get(2):
                raise LispError(f"{kind}: no table record")
            if kind == "LAYER" and not self.has("LTYPE", r.get(6)):
                raise LispError(f"LAYER {r.get(2)}: no line type {r.get(6)}")
            self.tables[kind][r.get(2).upper()] = r
            return data
        if kind not in KINDS or groups[0] != (100, "AcDbEntity"):
            raise LispError(f"no entity: {kind}")
        need = [("LAYER", 8)] + {"TEXT": [("STYLE", 7)], "DIMENSION": [("DIMSTYLE", 3)]}.get(kind, [])
        for table, code in need:
            if not self.has(table, r.get(code)):
                raise LispError(f"{kind}: no {table} {r.get(code)}")
        for m in marks:
            if m[0] not in self.apps:
                raise LispError(f"application {m[0]} is not registered")
            if not all(isinstance(x, Dot) and fits(x.car, x.cdr) for x in m[1:]):
                raise LispError(f"extended data {m}")
            r.mark = m
        if self.fail_at == len(self.entities):
            raise LispError("made to fail")
        self.entities.append(r)
        return r


class Lisp:
    """Dynamic scope, as in AutoLISP: a call saves the old values of its names."""

    def __init__(self, dwg):
        self.d, self.names = dwg, {"t": True, "nil": None, "pi": 3.141592653589793}
        self.given = {n: getattr(self, "f_" + w) for n, w in {
            "car": "car", "cdr": "cdr", "cadr": "cadr", "caddr": "caddr", "cadddr": "cadddr",
            "cons": "cons", "list": "list", "append": "append", "member": "member",
            "assoc": "assoc", "length": "length", "not": "not", "strcat": "strcat", "itoa": "itoa",
            "princ": "princ", "getvar": "getvar", "setvar": "setvar", "command": "command",
            "command-s": "command", "regapp": "regapp", "tblsearch": "tblobjname",
            "tblobjname": "tblobjname", "entmake": "entmake", "entmakex": "entmake",
            "entdel": "entdel", "entget": "entget", "ssget": "ssget", "sslength": "length",
            "ssname": "ssname", "=": "same", "/=": "differs", "<": "less", ">": "more",
            "+": "add", "-": "sub", "/": "div", "1+": "inc"}.items()}

    def load(self, text):
        for form in read(text):
            self.ev(form)

    def command(self, name):
        """What typing the command does: an error goes to its own *error*."""
        self.call(self.names[name], [])

    def ev(self, x):
        if isinstance(x, Sym):
            return self.names.get(x)
        if not isinstance(x, list):
            if isinstance(x, Dot):
                raise LispError(f"bad list {x}")
            return x
        head, rest = x[0], x[1:]
        special = getattr(self, "s_" + head, None) if isinstance(head, Sym) and head.isalpha() else None
        if special:
            return special(rest)
        fn = self.names.get(head) or self.given.get(head)
        if fn is None:
            raise LispError(f"no function {head}")
        args = [self.ev(a) for a in rest]
        return self.call(fn, args) if isinstance(fn, tuple) else fn(*args)

    def body(self, forms):
        v = None
        for f in forms:
            v = self.ev(f)
        return v

    def call(self, fn, args):
        params, own, body = fn
        if len(params) != len(args):
            raise LispError(f"{len(args)} arguments for {params}")
        old = {n: self.names.get(n) for n in [*params, *own]}
        self.names.update({n: None for n in own}, **dict(zip(params, args)))
        try:
            return self.body(body)
        except LispError as e:
            if "*error*" in own and self.names["*error*"]:
                return self.call(self.names["*error*"], [str(e)])
            raise
        finally:
            self.names.update(old)

    def s_quote(self, r):
        return r[0]

    def s_setq(self, r):
        for n, v in zip(r[::2], r[1::2], strict=True):
            self.names[n] = v = self.ev(v)
        return v

    def s_defun(self, r):
        a = r[1] or []
        cut = a.index("/") if "/" in a else len(a)
        self.names[r[0]] = (a[:cut], a[cut + 1:], r[2:])

    def s_if(self, r):
        if len(r) not in (2, 3):
            raise LispError("if with too many forms")
        return self.ev(r[1]) if self.ev(r[0]) is not None else self.body(r[2:])

    def s_progn(self, r):
        return self.body(r)

    def s_and(self, r):
        return True if all(self.ev(x) is not None for x in r) else None

    def s_while(self, r):
        while self.ev(r[0]) is not None:
            self.body(r[1:])

    def s_foreach(self, r):
        old = self.names.get(r[0])
        for x in self.ev(r[1]) or []:
            self.names[r[0]] = x
            self.body(r[2:])
        self.names[r[0]] = old

    @staticmethod
    def f_car(x):
        return None if x is None else x[0]

    @staticmethod
    def f_cdr(x):
        return None if x is None else x.cdr if isinstance(x, Dot) else x[1:] or None

    def f_cadr(self, x):
        return self.f_car(self.f_cdr(x))

    def f_caddr(self, x):
        return self.f_cadr(self.f_cdr(x))

    def f_cadddr(self, x):
        return self.f_caddr(self.f_cdr(x))

    @staticmethod
    def f_cons(a, b):
        return [a, *(b or [])] if b is None or isinstance(b, list) else Dot(a, b)

    @staticmethod
    def f_list(*a):
        return list(a) or None

    @staticmethod
    def f_append(*a):
        if not all(x is None or isinstance(x, list) for x in a):
            raise LispError("append takes lists")
        return [y for x in a for y in x or []] or None

    @staticmethod
    def f_member(x, a):
        return a[a.index(x):] if x in (a or []) else None

    @staticmethod
    def f_assoc(k, a):
        return next((x for x in a or [] if x[0] == k), None)

    @staticmethod
    def f_length(a):
        return len(a or [])

    @staticmethod
    def f_not(x):
        return True if x is None else None

    @staticmethod
    def f_strcat(*a):
        if not all(isinstance(x, str) for x in a):
            raise LispError(f"strcat of {a}")
        return "".join(a)

    @staticmethod
    def f_itoa(n):
        if not isinstance(n, int):
            raise LispError(f"itoa of {n}")
        return str(n)

    def f_princ(self, x=""):
        self.d.said += str(x)
        return x

    def f_getvar(self, n):
        return self.d.vars[n]

    def f_setvar(self, n, v):
        if type(self.d.vars[n]) is not type(v):
            raise LispError(f"setvar {n} {v}")
        self.d.vars[n] = v

    def f_command(self, *a):
        step = {("_.UNDO", "_Begin"): 1, ("_.UNDO", "_End"): -1}.get(a)
        if step is None:
            raise LispError(f"no command {a}")
        self.d.undo += step
        self.d.steps += step > 0

    def f_regapp(self, n):
        self.d.apps.add(n)

    def f_tblobjname(self, table, name):
        return self.d.tables[table].get(name.upper())

    def f_entmake(self, data):
        return self.d.make(data)

    def f_entdel(self, e):
        if e.get(8) in self.d.locked:
            return None
        e.alive = not e.alive
        return e

    @staticmethod
    def f_entget(e, apps):
        data = [Dot(-1, e), Dot(0, e.kind), Dot(8, e.get(8))]
        return data + ([[-3, e.mark]] if e.mark and e.mark[0] in apps else [])

    def f_ssget(self, how, want):
        if how != "_X" or want != [[-3, ["BIMOWL"]]]:
            raise LispError(f"ssget {how} {want}")
        return [e for e in self.d.alive() if e.mark and e.mark[0] == "BIMOWL"] or None

    @staticmethod
    def f_ssname(s, i):
        return s[i]

    @staticmethod
    def f_same(a, b):
        return True if a == b else None

    @staticmethod
    def f_differs(a, b):
        return True if a != b else None

    @staticmethod
    def f_less(a, b):
        return True if a < b else None

    @staticmethod
    def f_more(a, b):
        return True if a > b else None

    @staticmethod
    def f_add(*a):
        return sum(a)

    @staticmethod
    def f_sub(a, b):
        return a - b

    @staticmethod
    def f_div(a, b):
        return a // b if isinstance(a, int) and isinstance(b, int) else a / b

    @staticmethod
    def f_inc(a):
        return a + 1


def dxf_entities(path):
    """(kind, layer, id, groups) of every entity, straight from the text of the file; border and title
    block stay out: a drawing of yours has its own."""
    lines = open(path, encoding="ascii").read().splitlines()
    tags = [(int(c), v) for c, v in zip(lines[::2], lines[1::2])]
    out = []
    for c, v in tags[tags.index((2, "ENTITIES")) + 1:]:
        if (c, v) == (0, "ENDSEC"):
            return [e for e in out if e[1] != "A-ANNO-TTLB"]
        if c == 0:
            out.append([v, "", "", []])
        elif c == 8:
            out[-1][1] = v
        elif c == 1000:
            out[-1][2] = v
        elif c in (5, 330, 1001) or (c, v) == (100, "AcDbEntity"):
            pass
        else:
            out[-1][3].append((c, v))


def same(e, want, scale, ltscale):
    """Does an entity in the drawing hold what the DXF file says? None, or what is different."""
    kind, layer, ident, groups = want
    skip = {"DIMENSION": {2, 3, 42}, "TEXT": {7}}.get(kind, set())
    groups = [g for g in groups if g[0] not in skip]
    if (e.kind, e.get(8), e.mark[1].cdr) != (kind, layer, ident):
        return "kind, layer or element id"
    got = [g for g in e.groups[2:] if g[0] not in skip]
    if layer in ("S-GRID", "S-SLAB-EDGE", "A-LEVEL", "C-PROP", "C-SETB", "A-OVHD", "A-OPNG", "A-DEMO", "M-HOTW-RETN", "E-LITE-SWCH"):
        if got[0][0] != 48 or abs(got[0][1] * ltscale - scale) > 1e-6:
            return "line type scale"
        got = got[1:]
    if [c for c, _ in got] != [c for c, _ in groups]:
        return "group codes"
    for (c, a), (_, b) in zip(got, groups):
        if (a != b) if isinstance(a, str) else abs(a - float(b)) > 1e-9:
            return f"group {c}: {a!r}, not {b!r}"
    return None


def check(lsp, dxf):
    want = dxf_entities(dxf)
    d = Drawing()
    lisp = Lisp(d)
    lisp.load(open(lsp, encoding="ascii").read())
    if d.entities:
        yield "draws without being asked"
    scale = lisp.names["bimowl:scale"]

    def against(what):
        ours = [e for e in d.alive() if e.mark and len(e.mark) > 2 and e.mark[2].cdr == lisp.names["bimowl:key"]]
        if len(ours) != len(want):
            yield f"{what}: {len(ours)} entities, the DXF has {len(want)}"
        for e, w in zip(ours, want):
            why = same(e, w, scale, d.vars["LTSCALE"])
            if why:
                yield f"{what}: {w[0]} on {w[1]} of {w[2]}: {why}"
                break

    d.vars["CTAB"] = "Layout1"
    lisp.command("c:bimowl")
    if d.entities or "Model tab" not in d.said:
        yield "draws on a layout"
    d.vars["CTAB"] = "Model"
    lisp.command("c:bimowl")
    if "stopped:" in d.said:
        yield f"first run: {d.said.splitlines()[-1]}"
        return
    yield from against("first run")

    # what is not ours: a line of the user, and one of another drawing of bimowl
    mine = [Dot(0, "LINE"), Dot(100, "AcDbEntity"), Dot(8, "A-WALL")]
    kept = [d.make(mine), d.make([*mine, [-3, ["BIMOWL", Dot(1000, "x"), Dot(1000, "other-L00")]]]),
            d.make([*mine, [-3, ["BIMOWL", Dot(1000, "a")]]])]
    lisp.command("c:bimowl")
    yield from against("second run")
    if not all(e.alive for e in kept):
        yield "takes out what is not its own"

    d.locked = {want[0][1]}
    stay = sum(w[1] in d.locked for w in want)
    d.said = ""
    lisp.command("c:bimowl")
    if f"{stay} are on a locked layer" not in d.said:
        yield f"locked layer: says {d.said!r}"
    if d.undo or d.steps != 4 or d.vars["CMDECHO"] != 1:
        yield "an undo step or a setting is left open"

    d.fail_at = len(d.entities) + len(want) // 2
    d.said = ""
    lisp.command("c:bimowl")
    if d.undo or d.vars["CMDECHO"] != 1 or "stopped: made to fail" not in d.said:
        yield "an error leaves an undo step or a setting open"


def main():
    bad = len(sys.argv) < 2
    for model in sys.argv[1:]:
        problems, total = [], 0
        with tempfile.TemporaryDirectory(prefix="bimowl-lisp-") as tmp:
            for how in ("--dxf", "--lisp"):
                r = subprocess.run([BIMOWL, "draw", model, "--all", how, "-o", tmp],
                                   capture_output=True, text=True)
                if r.returncode:
                    problems.append(f"draw {how}: {(r.stdout + r.stderr).strip()}")
            files = sorted(glob.glob(os.path.join(tmp, "*.lsp")))
            for lsp in files:
                name = os.path.basename(lsp)[:-4]
                try:
                    problems += [f"{name}: {p}" for p in check(lsp, lsp[:-4] + ".dxf")]
                except LispError as e:
                    problems.append(f"{name}: {e}")
                total += len(dxf_entities(lsp[:-4] + ".dxf"))
        problems += [] if files else ["no drawing"]
        print(f"{model}: {len(files)} AutoLISP files, {total} entities, {'ok' if not problems else 'failed'}")
        for p in problems[:5]:
            print(f"  error {p}")
        bad = bad or bool(problems)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
