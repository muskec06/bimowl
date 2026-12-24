// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// The page round the viewer: which model, its levels, and what was picked.
//   #model=tower-30&cut=L05&pick=L05/column/B-2
import { viewer } from "./viewer.mjs";

const $ = (id) => document.getElementById(id);
const make = (tag, set = {}, ...inside) => {
  const e = Object.assign(document.createElement(tag), set);
  e.append(...inside);
  return e;
};

const worker = new Worker(new URL("worker.mjs", import.meta.url), { type: "module" });
const waiting = new Map();
worker.onmessage = ({ data }) => {
  waiting.get(data.n)?.(data);
  waiting.delete(data.n);
};
worker.onerror = (e) => say(`The compiler did not start: ${e.message ?? "no reason given"}`, true);
let count = 0;
const bimowl = (args, files) =>
  new Promise((done) => {
    waiting.set(++count, done);
    worker.postMessage({ n: count, args, files });
  });

function say(text, wrong = false) {
  $("said").textContent = text;
  $("said").classList.toggle("wrong", wrong);
  $("said").hidden = !text;
}

let view;
/** The model on the screen: its files and the one to begin with; a GLB alone has neither. */
let shown = { files: null, entry: null };

const metres = (v) => `${v < -0.0005 ? "−" : v > 0.0005 ? "+" : "±"}${Math.abs(v).toFixed(2)}`;

function levels() {
  const list = $("levels"), cut = $("levels").dataset.cut ?? "";
  // as they stand: the roof on top; the site is no level
  const all = [...view.levels].reverse().sort((a, b) => (a.elevation === null) - (b.elevation === null));
  list.replaceChildren(
    ...all.map((l) => {
      const eye = make("input", { type: "checkbox", checked: l.on, title: `Show ${l.name}` });
      eye.setAttribute("aria-label", `Show ${l.name}`);
      eye.onchange = () => view.level(l.name, eye.checked);
      const row = make("li", {}, eye);
      if (l.elevation === null) row.append(make("span", { className: "name", textContent: l.name }));
      else {
        const b = make("button", { type: "button", title: `Cut the building at ${l.name}` });
        b.append(make("span", { className: "name", textContent: l.name }), make("span", { className: "at", textContent: metres(l.elevation) }));
        b.setAttribute("aria-pressed", String(l.name === cut));
        b.onclick = () => slice(l.name === $("levels").dataset.cut ? null : l.name);
        row.append(b);
      }
      return row;
    }),
  );
}

function slice(name) {
  const now = view.cut(name);
  $("levels").dataset.cut = now ?? "";
  $("whole").hidden = now === null;
  levels();
  keep({ cut: now });
}

/** Remembers in the address what is looked at. */
function keep(change) {
  const all = new URLSearchParams(location.hash.slice(1));
  for (const [k, v] of Object.entries(change)) v === null ? all.delete(k) : all.set(k, v);
  history.replaceState(null, "", `#${all.toString().replaceAll("%2F", "/")}`);
}

let asked = 0;
async function picked(id) {
  const mine = ++asked, card = $("card");
  keep({ pick: id });
  card.hidden = id === null;
  if (id === null) return;
  $("id").textContent = id;
  const facts = $("facts");
  facts.replaceChildren();
  if (!shown.files || id.startsWith("site/")) return;
  const { out } = await bimowl(["show", shown.entry, id, "--json"], shown.files);
  if (mine !== asked) return;
  let e;
  try {
    e = JSON.parse(out).elements.find((v) => v.id === id);
  } catch {
    return;
  }
  if (!e) return;
  const rows = [
    ["type", e.type === "-" ? e.kind : `${e.type} (${e.kind})`],
    ["source", e.block ? `${e.at}, ${e.block}` : e.at],
    ...(e.shape ? [["shape", e.shape]] : []),
    ...e.quantities.split(", ").filter(Boolean).map((q) => {
      const [name, ...value] = q.split(" ");
      return [name.replaceAll("_", " "), value.join(" ").replace(/m([23])$/, (_, n) => (n === "2" ? "m²" : "m³"))];
    }),
  ];
  facts.append(...rows.flatMap(([k, v]) => [make("dt", { textContent: k }), make("dd", { textContent: v })]));
}

/** Compiles and shows; the old picture stays if that fails. */
async function open(name, files, entry) {
  say(`Building ${name} …`);
  const start = performance.now();
  const r = await bimowl(["build", entry, "-o", "out/m.ifc", "--glb", "out/m.glb"], files);
  const glb = r.files["out/m.glb"];
  if (!glb) {
    say((r.out || r.err || "nothing came out").trim(), true);
    return false;
  }
  shown = { files, entry };
  put(name, glb, performance.now() - start);
  return true;
}

function put(name, glb, ms) {
  view.show(glb);
  $("name").textContent = name;
  document.title = `${name} — bimowl`;
  const n = view.ids.filter((id) => !id.startsWith("site/")).length;
  $("sum").textContent = `${n.toLocaleString("en")} elements` + (ms ? `, built in ${(ms / 1000).toFixed(1)} s` : "");
  $("levels").dataset.cut = "";
  $("whole").hidden = true;
  levels();
  picked(null);
  say("");
}

async function example(name) {
  const list = examples[name];
  const all = await Promise.all(
    list.map(async (f) => {
      const r = await fetch(new URL(f, import.meta.url));
      if (!r.ok) throw new Error(`${f}: ${r.status}`);
      return [f, await r.text()];
    }),
  );
  return open(name, Object.fromEntries(all), `examples/${name}`);
}

async function given(list) {
  const files = [...list], glb = files.find((f) => /\.glb$/i.test(f.name));
  try {
    if (glb) {
      const bytes = new Uint8Array(await glb.arrayBuffer());
      shown = { files: null, entry: null };
      put(glb.name, bytes);
    } else {
      const all = {};
      for (const f of files) all[f.webkitRelativePath || f.name] = new Uint8Array(await f.arrayBuffer());
      const texts = Object.keys(all).filter((f) => f.endsWith(".bimowl"));
      const entry = texts.find((f) => /(^|\/)main\.bimowl$/.test(f)) ?? texts[0];
      if (!entry) return say("Give a .glb, or the .bimowl files of a model.", true);
      await open(entry.replace(/\/?main\.bimowl$/, "") || entry, all, entry);
    }
    $("model").value = "";
    keep({ model: null, cut: null, pick: null });
  } catch (e) {
    say(e.message, true);
  }
}

let examples = {};
async function begin() {
  try {
    view = viewer($("view"), { onpick: picked, onlost: () => say("The graphics card stopped. Load the page again.", true) });
  } catch (e) {
    return say(e.message, true);
  }
  window.bimowl = { view };
  // on a narrow screen the list would hide the building
  if (matchMedia("(max-width: 640px)").matches) $("side").open = false;
  $("fit").onclick = () => view.fit();
  $("whole").onclick = () => slice(null);
  $("close").onclick = () => (view.select(null), picked(null));
  $("sides").onchange = (e) => {
    view.from(e.target.value);
    e.target.value = "";
  };
  $("open").onclick = () => $("files").click();
  $("files").onchange = (e) => given(e.target.files);
  addEventListener("dragover", (e) => e.preventDefault());
  addEventListener("drop", (e) => {
    e.preventDefault();
    if (e.dataTransfer.files.length) given(e.dataTransfer.files);
  });
  addEventListener("keydown", (e) => {
    if (e.target.closest("input, select, textarea") || e.ctrlKey || e.metaKey) return;
    if (e.key === "Escape") $("close").onclick();
    if (e.key === "f") view.fit();
  });
  examples = await (await fetch(new URL("examples.json", import.meta.url))).json();
  const now = new URLSearchParams(location.hash.slice(1));
  $("model").append(...Object.keys(examples).map((n) => make("option", { value: n, textContent: n })));
  $("model").onchange = async (e) => {
    const name = e.target.value;
    if (await example(name).catch((x) => say(x.message, true))) keep({ model: name, cut: null, pick: null });
  };
  const first = examples[now.get("model")] ? now.get("model") : "house";
  $("model").value = first;
  if (!(await example(first))) return;
  if (now.get("cut")) slice(now.get("cut"));
  if (now.get("pick") && view.select(now.get("pick"))) await picked(now.get("pick"));
}

window.ready = begin().catch((e) => say(e.message, true));
