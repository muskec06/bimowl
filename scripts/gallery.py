#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""The gallery (docs/WEB.md): every model of gallery/gallery.json with pictures, plan, numbers and text.

Usage: python3 scripts/gallery.py page                  gallery.html, plans and examples.json in target/site
       python3 scripts/gallery.py pictures [name ...]   renders what is missing into target/pictures
       python3 scripts/gallery.py missing [name ...]    how many pictures are missing
       python3 scripts/gallery.py names                 the names, as JSON

Nothing on the page is typed by hand but the title and the two sentences of gallery.json: numbers come from
bimowl, a model with "run" is what a recorded agent run left behind (scripts/eval.py), the table is the one of
docs/EVALS.md. GALLERY_WHOLE=true: a missing picture is an error. A picture carries a key of all that goes into it, so only what changed is rendered again.
"""
import hashlib
import html
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
os.chdir(ROOT)
sys.path.insert(0, str(ROOT / "scripts"))
import eval as evals  # noqa: E402

BIMOWL = evals.BIMOWL
SITE, PICTURES, MADE = Path("target/site"), Path("target/pictures"), Path("target/gallery")
ENTRIES = json.loads(Path("gallery/gallery.json").read_text())
WIDTHS = (1600, 800)
# the picture on top of README.md, under a name that stays
README = ("podium-tower", "evening")
esc = html.escape

# stands in for Blender: hashes what it would get, without the folders of this machine
KEY = r"""#!/usr/bin/env python3
import hashlib, os, re, sys
from pathlib import Path
job = Path(sys.argv[-1])
text = job.read_text().replace(str(job.parent), "").replace(str(Path.home()), "")
h = hashlib.sha256(text.encode())
for f in ("model.glb", "render.py"):
    # a new version number is no new picture
    h.update(re.sub(rb"bimowl \d+\.\d+\.\d+", b"bimowl", (job.parent / f).read_bytes()))
Path(os.environ["KEY_TO"]).write_text(h.hexdigest()[:16])
sys.exit(1)
"""

# Blender makes the web pictures too: one tool less
SHRINK = """
import bpy, sys
png, *outs = sys.argv[sys.argv.index("--") + 1:]
for o in outs:
    width, to = o.split("=", 1)
    i = bpy.data.images.load(png)
    w, h = i.size
    k = min(1, int(width) / w)
    i.scale(round(w * k), round(h * k))
    i.file_format = "WEBP"
    i.save(filepath=to, quality=84)
"""


def run(*args, ok=True):
    r = subprocess.run([BIMOWL, *map(str, args)], capture_output=True, text=True)
    if ok and r.returncode:
        sys.exit(f"gallery: bimowl {' '.join(map(str, args))}: {(r.stdout + r.stderr).strip()[:500]}")
    return r.stdout


def model(e):
    """The folder of the model; what an agent run left is made from its record."""
    if "model" in e:
        return Path(e["model"])
    to = MADE / e["name"]
    if not (to / "main.bimowl").exists():
        task, name = e["run"].split("/")
        with tempfile.TemporaryDirectory() as tmp:
            e["score"] = evals.replay(task, evals.RUNS / task / f"{name}.jsonl", tmp, keep=to)
    return to


def asked(shot):
    """What `render` is asked for: `garden-pipes` is the shot garden, looked through."""
    name = shot.removesuffix("-pipes")
    return ["--shot", name, *(["--services"] if name != shot else [])]


def key(e, shot):
    with tempfile.TemporaryDirectory() as tmp:
        fake, to = Path(tmp) / "blender", Path(tmp) / "key"
        fake.write_text(KEY)
        fake.chmod(0o755)
        r = subprocess.run([BIMOWL, "render", str(model(e)), *asked(shot), "--blender", str(fake), "-o", f"{tmp}/x.png"],
                           capture_output=True, text=True, env={**os.environ, "KEY_TO": str(to)})
        if not to.exists():
            sys.exit(f"gallery: {e['name']}/{shot}: {(r.stdout + r.stderr).strip()[:500]}")
        # the version of Blender is part of it, and how the web pictures are made
        rest = Path("scripts/setup-blender.sh").read_text() + SHRINK + str(WIDTHS)
        return hashlib.sha256((to.read_text() + rest).encode()).hexdigest()[:12]


def wanted(names):
    """(entry, shot, file without width) of every picture."""
    for e in ENTRIES:
        if not names or e["name"] in names:
            for shot in e["shots"]:
                yield e, shot, f"{e['name']}-{shot}-{key(e, shot)}"


def missing(names):
    return [w for w in wanted(names) if not all((PICTURES / f"{w[2]}-{n}.webp").exists() for n in WIDTHS)]


def pictures(names):
    PICTURES.mkdir(parents=True, exist_ok=True)
    good = {f"{f}-{n}.webp" for _, _, f in wanted(names) for n in WIDTHS}
    for e, shot, f in missing(names):
        with tempfile.TemporaryDirectory() as tmp:
            png = f"{tmp}/x.png"
            print(run("render", model(e), *asked(shot), "-o", png).strip(), flush=True)
            (Path(tmp) / "shrink.py").write_text(SHRINK)
            blender = os.environ.get("BLENDER", str(Path.home() / ".cache/bimowl/blender/blender"))
            outs = [f"{n}={tmp}/{n}.webp" for n in WIDTHS]
            r = subprocess.run([blender, "-b", "--factory-startup", "--python-exit-code", "1", "--python", f"{tmp}/shrink.py", "--", png, *outs],
                               capture_output=True, text=True)
            if r.returncode:
                sys.exit(f"gallery: {f}: {(r.stdout + r.stderr)[-500:]}")
            for n in WIDTHS:
                shutil.copy(f"{tmp}/{n}.webp", PICTURES / f"{f}-{n}.webp")
    # pictures of an older version of these models
    for old in PICTURES.glob("*.webp"):
        if any(old.name.startswith(f"{e['name']}-{s}-") for e in ENTRIES for s in e["shots"] if not names or e["name"] in names) and old.name not in good:
            old.unlink()


def sources(folder):
    """All files a model reads, its own folder first: imports and price books may lie elsewhere."""
    found, ask = [], sorted(f for f in folder.rglob("*") if f.is_file())
    while ask:
        f = ask.pop(0)
        if f in found:
            continue
        found.append(f)
        for name in re.findall(r'^\s*(?:import|prices)\s+"([^"]+)"', f.read_text(), re.M):
            ask.append(Path(os.path.normpath(f.parent / name)))
    return found


def picture(e, shot, lead):
    """One picture in two widths, or nothing if this build has none. Taken as it is there: `pictures` keeps
    only the right one, and its key cannot be made again on a machine without the textures."""
    have = [p for p in PICTURES.glob(f"{e['name']}-{shot}-*-1600.webp") if re.fullmatch(re.escape(f"{e['name']}-{shot}-") + r"[0-9a-f]{12}-1600\.webp", p.name)]
    if not have:
        if os.environ.get("GALLERY_WHOLE") == "true":
            sys.exit(f"gallery: no picture {e['name']}-{shot} in {PICTURES}")
        return ""
    f, alt = max(have, key=lambda p: p.stat().st_mtime).name[:-10], f"{e['title']}: {shot.replace('-', ', ')}"
    for n in WIDTHS:
        shutil.copy(PICTURES / f"{f}-{n}.webp", SITE / "gallery")
    if (e["name"], shot) == README:
        shutil.copy(PICTURES / f"{f}-1600.webp", SITE / f"gallery/readme-{e['name']}-{shot}.webp")
    w, h = size(PICTURES / f"{f}-1600.webp")
    sizes = "(max-width: 1240px) 100vw, 1200px" if lead else "(max-width: 760px) 100vw, 600px"
    return (f'<a class="{"lead" if lead else "more"}" href="gallery/{f}-1600.webp"><img src="gallery/{f}-800.webp" '
            f'srcset="gallery/{f}-800.webp 800w, gallery/{f}-1600.webp 1600w" sizes="{sizes}" width="{w}" height="{h}" '
            f'loading="lazy" alt="{esc(alt)}"></a>')


def size(webp):
    """Width and height out of the head of a WebP file."""
    b = webp.read_bytes()[:64]
    if b[12:16] == b"VP8X":
        return 1 + int.from_bytes(b[24:27], "little"), 1 + int.from_bytes(b[27:30], "little")
    if b[12:16] == b"VP8 ":
        return int.from_bytes(b[26:28], "little") & 0x3FFF, int.from_bytes(b[28:30], "little") & 0x3FFF
    v = int.from_bytes(b[21:25], "little")
    return 1 + (v & 0x3FFF), 1 + (v >> 14 & 0x3FFF)


def numbers(e, folder):
    s = json.loads(run("stats", folder, "--json"))
    check = run("check", folder, ok=False).strip().splitlines()
    warnings = int(m[1]) if (m := re.search(r"(\d+) warnings?", check[-1] if check[-1].startswith("ok") else check[-2])) else 0
    clashes = int(re.search(r"([\d,]+) clash", run("clash", folder, ok=False).strip().splitlines()[-1])[1].replace(",", ""))
    rows = [("levels", s["levels"], ""), ("elements", f"{s['elements']:,}", ""), ("lines of text", f"{s['source_lines']:,}", ""),
            ("warnings of check", warnings, "bad" if warnings else "good"), ("clashes", clashes, "bad" if clashes else "good")]
    if (folder / "brief.req").exists():
        t = json.loads(run("test", folder, "--json", ok=False))
        rows.append(("brief", f"{t['passed']} met, {t['failed']} missed", "bad" if t["failed"] else "good"))
    if e.get("score"):
        rows.append(("made by", f"{e['score']['agent']}, {e['score']['calls']} tool calls", ""))
    return rows


def section(e, files):
    folder = model(e)
    plan = f"gallery/{e['name']}-plan.svg"
    run("draw", folder, "--level", e["plan"], "--colour", "warm", "-o", SITE / plan)
    book = ""
    if e.get("catalogue"):
        # every page as a drawing for the PDF, one of them to look at here
        run("catalogue", folder, "-o", SITE / f"gallery/{e['name']}.pdf")
        sheet = f"gallery/{e['name']}-home.svg"
        run("draw", folder, "--home", e["catalogue"], "-o", SITE / sheet)
        book = (f'<a class="more" href="gallery/{e["name"]}.pdf"><img src="{sheet}" width="420" height="297" loading="lazy" '
                f'alt="Page of the catalogue"></a>')
    link = f' · <a href="gallery/{e["name"]}.pdf">Catalogue of the homes (PDF)</a>' if book else ""
    if book:
        # a page of its own; made-up prices would only confuse here
        run("catalogue", folder, "--web", "-o", SITE / f"gallery/{e['name']}-homes.html")
        link = f' · <a href="gallery/{e["name"]}-homes.html">Choose a home (3D, for a phone)</a>' + link
    got = [picture(e, s, not i) for i, s in enumerate(e["shots"])]
    if e.get("board"):
        sheet = f"gallery/{e['name']}-board"
        for end in ("svg", "pdf"):
            run("board", folder, e["board"], "-o", SITE / f"{sheet}.{end}")
        book += (f'<a class="more" href="{sheet}.pdf"><img src="{sheet}.svg" width="420" height="297" loading="lazy" '
                 f'alt="Presentation board"></a>')
        link += f' · <a href="{sheet}.pdf">Board, A1 (PDF)</a>'
    if " for drain" in "".join(f.read_text() for f in files if f.suffix == ".bimowl"):
        # what lies in the floors and shafts, and a link to it in 3D
        sheet = f"gallery/{e['name']}-pipes.svg"
        run("preview", folder, "--services", "-o", SITE / sheet)
        book += (f'<a class="more" href="{sheet}"><img src="{sheet}" width="420" height="297" loading="lazy" '
                 f'alt="Pipes for heating, water and waste"></a>')
        link += f' · <a href="./#model={e["name"]}&pipes=1">Its pipes in 3D</a>'
    facts = "".join(f'<div><dt>{esc(k)}</dt><dd class="{c}">{esc(str(v))}</dd></div>' for k, v, c in numbers(e, folder))
    texts = "".join(f"<h4>{esc(str(f))}</h4><pre>{esc(f.read_text())}</pre>" for f in files if f.suffix in (".bimowl", ".req"))
    lines = sum(len(f.read_text().splitlines()) for f in files if f.suffix == ".bimowl")
    return f"""<section id="{e['name']}">
<h2>{esc(e['title'])}</h2>
<p class="about">{esc(e['about'])}</p>
{got[0]}
<dl>{facts}</dl>
<div class="more-of">{''.join(got[1:])}<a class="more" href="{plan}"><img src="{plan}" width="420" height="297" loading="lazy" alt="Coloured plan of {e['plan']}"></a>{book}</div>
<p class="go"><a href="./#model={e['name']}">Open it in the editor</a>{link}</p>
<details><summary>The whole text, {lines} lines</summary>{texts}</details>
</section>"""


def agents():
    """The eval table of docs/EVALS.md, and why runs failed."""
    text = Path("docs/EVALS.md").read_text()
    lines = text[text.index(evals.START) + len(evals.START):text.index(evals.END)].strip().splitlines()
    cells = [[c.strip() for c in x.strip("|").split("|")] for x in lines if x.startswith("|")]
    row = lambda tag, r: "<tr>" + "".join(f'<{tag}{" class=n" if i > 1 else ""}>{esc(c)}</{tag}>' for i, c in enumerate(r)) + "</tr>"
    table = f"<table><thead>{row('th', cells[0])}</thead><tbody>{''.join(row('td', r) for r in cells[2:])}</tbody></table>"
    notes = "".join(f"<li>{esc(x[2:])}</li>" for x in lines if x.startswith("- "))
    failed = []
    for f in sorted(evals.RUNS.glob("*/*.jsonl")):
        for x in map(json.loads, filter(str.strip, f.read_text().splitlines())):
            if x.get("type") == "outcome" and not x["success"]:
                failed.append(f"<li><b>{f.parent.name}/{f.stem}</b> {esc(x.get('why', ''))}</li>")
    return f"""<section id="agents"><h2>How agents did</h2>
<p class="about">Every task gives an agent a brief and a limit of tool calls. A run counts only if the model is complete, checks clean and stays within the limit. The records are in the repository and are replayed on every change.</p>
<ul>{notes}</ul><div class="wide">{table}</div>
<h3>The {len(failed)} runs that failed, and why</h3><ul class="failed">{''.join(failed)}</ul></section>"""


def page():
    (SITE / "gallery").mkdir(parents=True, exist_ok=True)
    known = {}
    for d in sorted(Path("examples").iterdir()):
        if d.is_dir():
            known[d.name] = {"entry": str(d), "files": [str(f) for f in sources(d)]}
    files = {}
    for e in ENTRIES:
        folder = model(e)
        files[e["name"]] = sources(folder)
        at = lambda f: Path("gallery") / f.relative_to(MADE) if f.is_relative_to(MADE) else f
        for f in files[e["name"]]:
            (SITE / at(f)).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(f, SITE / at(f))
        # the same building, or one that takes it in; not another that hides it in the list of the page
        twin = Path("examples") / e["name"] / "main.bimowl"
        if twin.exists() and twin.resolve() not in [f.resolve() for f in files[e["name"]]]:
            sys.exit(f"gallery: {e['name']} is the name of an example and of another model")
        known[e["name"]] = {"entry": str(at(folder)), "files": [str(at(f)) for f in files[e["name"]]]}
    # a building that stands: the page shows it before, after and with the works
    (SITE / "gallery" / "refit").mkdir(parents=True, exist_ok=True)
    shutil.copy("tests/fixtures/refit/main.bimowl", SITE / "gallery" / "refit" / "main.bimowl")
    known["refit"] = {"entry": "gallery/refit", "files": ["gallery/refit/main.bimowl"]}
    # the largest there is
    (SITE / "gallery" / "flats-40").mkdir(parents=True, exist_ok=True)
    shutil.copy("tests/fixtures/flats-40/main.bimowl", SITE / "gallery" / "flats-40" / "main.bimowl")
    known["flats-40"] = {"entry": "gallery/flats-40", "files": ["gallery/flats-40/main.bimowl"]}
    (SITE / "examples.json").write_text(json.dumps(known))
    with ThreadPoolExecutor(4) as pool:
        all_of = list(pool.map(lambda e: section(e, files[e["name"]]), ENTRIES))
    index = "".join(f'<li><a href="#{e["name"]}">{esc(e["title"])}</a></li>' for e in ENTRIES)
    out = Path("web/gallery.html").read_text().replace("<!-- index -->", index).replace("<!-- all -->", "\n".join([*all_of, agents()]))
    (SITE / "gallery.html").write_text(out)
    n = len(list((SITE / "gallery").glob("*-1600.webp")))
    print(f"gallery: {len(ENTRIES)} models, {n} of {sum(len(e['shots']) for e in ENTRIES)} pictures")


def main(argv):
    what, names = (argv or [""])[0], argv[1:]
    unknown = [n for n in names if n not in {e["name"] for e in ENTRIES}]
    if what not in ("page", "pictures", "missing", "names") or unknown:
        print(__doc__ if not unknown else f"gallery: unknown {', '.join(unknown)}")
        return 2
    if what in ("pictures", "missing", "page"):
        # always anew: the record or the program may have changed
        shutil.rmtree(MADE, ignore_errors=True)
    if what == "page":
        page()
    elif what == "pictures":
        pictures(names)
    elif what == "missing":
        print(len(missing(names)))
    else:
        print(json.dumps([e["name"] for e in ENTRIES]))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
