#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""The documents as web pages: docs/*.md, put into web/docs.html, go to target/site/docs.

Usage: python3 scripts/docs.py

Nothing is written twice: docs/LANGUAGE.md is one file there and a page for each of its topics here. Reads the
Markdown these documents use (headings, paragraphs, lists, tables, fenced code, links, bold, code) and stops at
anything it would show wrongly.
"""
import base64
import html
import json
import re
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "target/site/docs"
# heading of the list, then file or title and name in the list
PAGES = [
    ("Start", [("TUTORIAL.md", "Your first house")]),
    ("Language", None),
    ("Around a model", [("CODES.md", "All codes"), ("BRIEF.md", "Briefs"), ("PRICEBOOK.md", "Price books"), ("RULES.md", "Rules of a country"), ("FIRE.md", "Fire"), ("SOUND.md", "Sound"), ("HEAT.md", "Heat and damp"), ("LIGHT.md", "Light"),
                        ("AGENT-PROMPT.md", "For an agent"), ("FORMS.md", "Whole small models")]),
    ("Other programs", [("AUTOCAD.md", "AutoCAD"), ("REVIT.md", "Revit"), ("RENDERERS.md", "Renderers"),
                        ("FINISH.md", "Image models"), ("WEB.md", "Web page")]),
]


def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", re.sub(r"`|\(.*?\)", "", text).lower()).strip("-")


def inline(text, links):
    """Code first: nothing in it is markup."""
    kept = []

    def keep(made):
        kept.append(made)
        return f"\0{len(kept) - 1}\0"

    def file(m):
        to = links.get(m[1])
        return keep(f'<a href="{to}">{html.escape(m[1])}</a>') if to else m[0]

    text = re.sub(r"``(.+?)``|`([^`]+)`", lambda m: keep(f"<code>{html.escape((m[1] or m[2]).strip())}</code>"), text)
    text = re.sub(r"\[([^\]]+)\]\((https?://[^)\s]+|#[^)\s]+)\)",
                  lambda m: keep(f'<a href="{html.escape(m[2])}">{html.escape(m[1])}</a>'), text)
    text = re.sub(r"\[[^\]]+\]\((?:docs/)?([A-Z-]+\.md)\)", r"docs/\1", text)
    text = re.sub(r"docs/([A-Z-]+\.md)", file, text)
    text = re.sub(r"<(https?://[^>]+)>", lambda m: keep(f'<a href="{m[1]}">{m[1]}</a>'), text)
    text = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", html.escape(text, quote=False))
    while "\0" in text:
        text = re.sub(r"\0(\d+)\0", lambda m: kept[int(m[1])], text)
    return text


def code(info, lines):
    rows = []
    for line in lines:
        at = None if info.startswith("console") else re.search(r"(?:^|\s)#(?=\s)", line)
        cut = at.start() if at and line[: at.start()].count('"') % 2 == 0 else len(line)
        rest = html.escape(line[cut:], quote=False)
        rows.append(html.escape(line[:cut], quote=False) + (f"<i>{rest}</i>" if rest else ""))
    kind = ' class="said"' if info == "console" else ""
    return f"<pre{kind} tabindex=\"0\"><code>" + "\n".join(rows) + "</code></pre>"


def step(model, info, text):
    """The model of the tutorial after a block, as crates/bimowl-cli/tests/docs.rs puts it together."""
    m = re.fullmatch(r'bimowl(?: (add|replace)(?:="(.*)")?)?', info)
    if not m[1]:
        return text
    if not m[2]:
        return model + [""] + text
    at = model.index(m[2])
    if m[1] == "replace":
        return model[:at] + text + model[at + 1:]
    end = at + 1
    while end < len(model) and model[end].startswith(" "):
        end += 1
    return model[:end] + text + model[end:]


def opened(model):
    """A link that opens the model in the editor (web/pack.mjs)."""
    files = json.dumps({"name": "house", "entry": "main.bimowl", "files": {"main.bimowl": "\n".join(model) + "\n"}})
    pack = zlib.compressobj(9, zlib.DEFLATED, -15)
    letters = base64.urlsafe_b64encode(pack.compress(files.encode()) + pack.flush()).decode().rstrip("=")
    return f'<p class="try"><a href="../#text={letters}">Open the house so far in the editor</a></p>'


def cells(row):
    row = re.sub(r"`[^`]*`", lambda m: m[0].replace("|", "\1"), row.strip().strip("|").replace("\\|", "\1"))
    return [c.strip().replace("\1", "|") for c in row.split("|")]


ITEM = re.compile(r"(\s*)([-*]|\d+\.) +(.*)")


def convert(text, links):
    lines, out, i = re.sub(r"<!--.*?-->\n?", "", text, flags=re.S).split("\n"), [], 0
    model, shown = [], []

    def ends(line):
        return not line.strip() or line.startswith(("```", "#", "|", "> ")) or ITEM.match(line)

    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
        elif line.startswith("```"):
            end = lines.index("```", i + 1)
            info = line[3:].strip()
            if info == "console" and model != shown:
                out.append(opened(model))
                shown = model
            out.append(code(info, lines[i + 1:end]))
            if re.match(r"bimowl( |$)", info):
                model = step(model, info, lines[i + 1:end])
            i = end + 1
        elif m := re.match(r"(#+) (.*)", line):
            n = len(m[1])
            out.append(f'<h{n} id="{slug(m[2])}">{inline(m[2], links)}</h{n}>')
            i += 1
        elif line.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                rows.append(cells(lines[i]))
                i += 1
            if any(len(r) != len(rows[0]) for r in rows):
                sys.exit(f"docs: a table with uneven rows: {rows[0]}")
            row = lambda r, t: "<tr>" + "".join(f"<{t}>{inline(c, links)}</{t}>" for c in r) + "</tr>"
            body = "".join(row(r, "td") for r in rows[2:])
            out.append(f'<div class="wide"><table><thead>{row(rows[0], "th")}</thead><tbody>{body}</tbody></table></div>')
        elif m := ITEM.match(line):
            tag, items = "ol" if m[2][0].isdigit() else "ul", []
            while i < len(lines) and (m := ITEM.match(lines[i])):
                if m[1]:
                    sys.exit(f"docs: a list in a list: {lines[i]}")
                item, i = [m[3]], i + 1
                while i < len(lines) and lines[i].startswith(" ") and not ITEM.match(lines[i]):
                    item.append(lines[i].strip())
                    i += 1
                items.append(f"<li>{inline(' '.join(item), links)}</li>")
            out.append(f"<{tag}>{''.join(items)}</{tag}>")
        else:
            quote = line.startswith("> ")
            part = [line.removeprefix("> ")]
            i += 1
            while i < len(lines) and (lines[i].startswith("> ") if quote else not ends(lines[i])):
                part.append(lines[i].removeprefix("> ").strip())
                i += 1
            out.append(f"<p>{inline(' '.join(part), links)}</p>")
    return "\n".join(out)


def pages():
    """Heading of the list, name in it, file name, Markdown."""
    for head, files in PAGES:
        if files:
            for file, name in files:
                text = (ROOT / "docs" / file).read_text(encoding="utf-8")
                yield head, name, "index" if file == "TUTORIAL.md" else file[:-3].lower(), text
            continue
        first, *parts = re.split(r"^## ", (ROOT / "docs/LANGUAGE.md").read_text(encoding="utf-8"), flags=re.M)
        yield head, "How a file is written", "language", first.replace("# bimowl language v0", "# How a file is written")
        for part in parts:
            title = part.split("\n", 1)[0]
            name = re.sub(r" \(.*\)", "", title)
            body = re.sub(r"^###", "##", part.split("\n", 1)[1], flags=re.M)
            yield head, name, "language-" + slug(title), f"# {name}\n{body}"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    all = list(pages())
    links = {"LANGUAGE.md": "language.html", "TUTORIAL.md": "./"}
    for _, files in PAGES:
        links.update({f: f[:-3].lower() + ".html" for f, _ in files or [] if f not in links})
    template = (ROOT / "web/docs.html").read_text(encoding="utf-8")
    at = lambda file: "./" if file == "index" else f"{file}.html"
    for i, (_, name, file, text) in enumerate(all):
        menu, last = "", None
        for head, n, f, _ in all:
            if head != last:
                menu += ("</ul>" if last else "") + f"<h2>{head}</h2><ul>"
                last = head
            here = ' aria-current="page"' if f == file else ""
            menu += f'<li><a href="{at(f)}"{here}>{html.escape(n)}</a></li>'
        body = convert(text, links)
        if i + 1 < len(all):
            body += f'\n<p class="next">Next: <a href="{at(all[i + 1][2])}">{html.escape(all[i + 1][1])}</a></p>'
        page = template.replace("<!-- title -->", html.escape(name)).replace("<!-- pages -->", menu + "</ul>")
        (OUT / f"{file}.html").write_text(page.replace("<!-- text -->", body), encoding="utf-8")
    print(f"docs: {len(all)} pages")


if __name__ == "__main__":
    main()
