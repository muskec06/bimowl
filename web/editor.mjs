// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// A text field with line numbers, colours and marked lines: the textarea lies over a copy of its
// text, so that writing, undo, search and the keyboard of a phone stay those of the browser.

const PIECES = /("[^"]*"?)|(#.*)|(\b\d[\w.]*)|(^\s*[a-z]+)/g;
const KINDS = [, "text", "note", "number", "word"];

/** One line as coloured pieces. The text is only ever put in as text. */
function coloured(line) {
  const out = [];
  let from = 0;
  for (const m of line.matchAll(PIECES)) {
    if (m.index > from) out.push(line.slice(from, m.index));
    const span = document.createElement("span");
    span.className = KINDS[m.findIndex((v, i) => i && v !== undefined)];
    span.textContent = m[0];
    out.push(span);
    from = m.index + m[0].length;
  }
  if (from < line.length) out.push(line.slice(from));
  return out;
}

/** `field` is a textarea, `back` an empty element of the same size under it. */
export function editor(field, back, onchange) {
  let lines = [], marks = new Map(), here = 0;
  const follow = () => {
    back.scrollTop = field.scrollTop;
    back.scrollLeft = field.scrollLeft;
  };
  const row = (text, i) => {
    const e = document.createElement("div"), n = document.createElement("i");
    n.textContent = i + 1;
    e.append(n, ...coloured(text));
    return e;
  };
  function paint() {
    const now = field.value.split("\n");
    // only the lines that are others than before
    now.forEach((text, i) => {
      if (lines[i] === text) return;
      const e = row(text, i);
      if (back.children[i]) back.children[i].replaceWith(e);
      else back.append(e);
    });
    while (back.children.length > now.length) back.lastChild.remove();
    lines = now;
    [...back.children].forEach((e, i) => {
      e.className = `${marks.get(i + 1) ?? ""}${here === i + 1 ? " here" : ""}`;
    });
    follow();
  }
  field.addEventListener("input", () => {
    here = 0;
    paint();
    onchange(field.value);
  });
  field.addEventListener("scroll", follow, { passive: true });
  field.addEventListener("keydown", (e) => {
    if (e.key !== "Enter" || e.isComposing || e.ctrlKey || e.metaKey) return;
    const before = field.value.slice(0, field.selectionStart), indent = /[^\n]*$/.exec(before)[0].match(/^ */)[0];
    if (!indent) return;
    // the one way that undo still knows
    if (document.execCommand("insertText", false, `\n${indent}`)) e.preventDefault();
  });
  return {
    set(text) {
      field.value = text;
      field.scrollTop = field.scrollLeft = 0;
      marks = new Map();
      here = 0;
      paint();
    },
    /** `error` or `warning` by line number. */
    mark(by) {
      marks = by;
      paint();
    },
    /** Shows a line, and puts the cursor there. */
    go(line, col = 1) {
      const start = lines.slice(0, line - 1).reduce((n, l) => n + l.length + 1, 0);
      const at = Math.min(start + col - 1, field.value.length);
      field.setSelectionRange(at, at);
      const high = back.children[0]?.offsetHeight ?? 20;
      field.scrollTop = Math.max(0, (line - 0.5) * high - field.clientHeight / 2);
      field.scrollLeft = 0;
      here = line;
      paint();
    },
  };
}
