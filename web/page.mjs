// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// The page: text on one side, the building, its plans, quantities and brief on the other.
//   #model=tower-30&tab=plan&cut=L05&pick=L05/column/B-2     an example
//   …&state=before or works                                   of a building that stands
//   #text=<packed files>&…                                    a model of one's own, whole
import { editor } from "./editor.mjs";
import { fold, unfold, zip } from "./pack.mjs";
import { viewer } from "./viewer.mjs";

const PAUSE = 300; // ms without a key before it compiles
const LONG = 8000; // letters of a link that many programs cut

const $ = (id) => document.getElementById(id);
const make = (tag, set = {}, ...inside) => {
  const e = Object.assign(document.createElement(tag), set);
  e.append(...inside);
  return e;
};
const cell = (v, number = false) => make("td", { className: number ? "n" : "", textContent: v ?? "" });

// two of them: the building need not wait for its warnings
const workers = [0, 1].map(() => new Worker(new URL("worker.mjs", import.meta.url), { type: "module" }));
const waiting = new Map();
for (const w of workers) {
  w.onmessage = ({ data }) => {
    waiting.get(data.n)?.(data);
    waiting.delete(data.n);
  };
  w.onerror = (e) => say(`The compiler did not start: ${e.message ?? "no reason given"}`, true);
}
let count = 0;
const bimowl = (args, files, second = false) =>
  new Promise((done) => {
    waiting.set(++count, done);
    workers[+second].postMessage({ n: count, args, files });
  });
/** `check` beside other work; while one runs, only the last that was asked for comes after it. */
let checking = Promise.resolve();
const check = (entry, files, still) =>
  (checking = checking.then(() => (still() ? bimowl(["check", entry], files, true) : null)));

function say(text, wrong = false) {
  $("said").textContent = text;
  $("said").classList.toggle("wrong", wrong);
  $("said").hidden = !text;
}

let view, text, examples = {};
/** What is being written: the files, the one to begin with, and the one in the editor. */
let work = { name: "", files: {}, entry: "", file: "" };
/** The last version that compiled; everything but the text shows this one. */
let good = null;
let version = 0, own = false;
/** `before`, `works` or `after`: what is looked at of a building that stands. */
let state = "after";

/** Remembers in the address what is looked at. */
function keep(change) {
  const all = new URLSearchParams(location.hash.slice(1));
  for (const [k, v] of Object.entries(change)) v === null ? all.delete(k) : all.set(k, v);
  history.replaceState(null, "", `#${all.toString().replaceAll("%2F", "/")}`);
}

// ---- text ----
const isText = (f) => typeof work.files[f] === "string";
const short = (f) => (f.startsWith(`${work.entry}/`) ? f.slice(work.entry.length + 1) : f.split("/").pop());

function open_file(name) {
  work.file = name;
  text.set(work.files[name]);
  mark();
  $("file").value = name;
}

function list_files() {
  const all = Object.keys(work.files).filter(isText);
  $("file").replaceChildren(...all.map((f) => make("option", { value: f, textContent: short(f) })));
  $("file").disabled = all.length < 2;
  $("code").readOnly = !all.length;
}

// ---- works on a building that stands ----
const MARKED = / \((down|new)\)$/;
const has_works = () => {
  const main = work.files[work.entry] !== undefined ? work.entry : `${work.entry}/main.bimowl`;
  return isText(main) && /^works\s*(#.*)?$/m.test(work.files[main]);
};
/** What the commands get to look at that state. */
const of_state = (s = good?.state) => (s === "before" ? ["--before"] : []);
/** What `build` shapes for that state: the works, the building faint with its pipes, or what becomes of pipes. */
const of_view = (s = good?.state) => [...(s === "works" ? ["--works"] : of_state(s)), ...(pipes ? ["--services"] : lit && s !== "works" ? ["--lux"] : [])];
let pipes = false, lit = false;
async function plumb(on) {
  pipes = on;
  if (on) lit = false;
  keep({ pipes: on ? 1 : null, lux: lit ? 1 : null });
  states();
  clearTimeout(timer);
  version++;
  await compile(true);
  if (on && good && !view.levels.some((l) => l.name === "pipes")) say("No pipes are found: they need a boiler, a meter or a shaft for water or drain.");
}
/** From so many lux on, as in crates/bimowl-glb/src/lux.rs. */
const LUX = [[0, "440154"], [50, "46327e"], [100, "365c8d"], [200, "277f8e"], [300, "1fa187"], [500, "4ac16d"], [750, "a0da39"], [1000, "fde725"]];
async function shine(on) {
  lit = on;
  if (on) pipes = false;
  if (on && state === "works") state = "after";
  keep({ lux: on ? 1 : null, pipes: pipes ? 1 : null, state: state === "after" ? null : state });
  states();
  clearTimeout(timer);
  version++;
  await compile(true);
  if (on && good && !view.lit) say("No room has a lamp.");
}
function states() {
  const some = has_works();
  if (!some && work.entry) state = "after";
  $("states").hidden = !some;
  for (const b of document.querySelectorAll("[data-state]")) b.setAttribute("aria-pressed", String(b.dataset.state === state));
  $("pipes").setAttribute("aria-pressed", String(pipes));
  $("light").setAttribute("aria-pressed", String(lit));
  $("scale").hidden = !lit;
  $("fates").hidden = state !== "works" || shown !== "view";
}
function fates() {
  const on = new Set([...document.querySelectorAll("#fates input:checked")].map((i) => i.value));
  view.only(good?.state === "works" ? (id) => id.startsWith("site/") || on.has(MARKED.exec(id)?.[1] ?? "stands") : undefined);
}
async function look_at(what) {
  state = what;
  if (what === "works") lit = false;
  keep({ state: what === "after" ? null : what, lux: lit ? 1 : null });
  states();
  clearTimeout(timer);
  version++;
  await compile(true);
}

let problems = [];
/** `file:line:col severity CODE message`, each with its hint. */
function problems_of(out) {
  const all = [];
  for (const line of out.split("\n")) {
    const m = /^(.+?):(\d+):(\d+) (error|warning|info) (.*)$/.exec(line);
    if (m) all.push({ file: m[1], line: +m[2], col: +m[3], severity: m[4], text: m[5], hint: "" });
    else if (/^\s+hint: /.test(line) && all.length) all.at(-1).hint = line.trim();
  }
  return all;
}

function mark() {
  const by = new Map();
  for (const p of problems) if (p.file === work.file && by.get(p.line) !== "error") by.set(p.line, p.severity);
  text.mark(by);
}

function go(file, line, col) {
  if (!isText(file)) return;
  if (file !== work.file) open_file(file);
  tab("text");
  text.go(line, col);
}

function tell(out, wrong) {
  problems = problems_of(out);
  $("state").className = wrong ? "wrong" : "";
  const lines = out.trim().split("\n"), n = problems.length;
  // the last line of `check` and `build` is the sum
  $("state").textContent = wrong && good ? `${lines.at(-1)}. You see the last version that compiled.` : lines.at(-1);
  $("problems").replaceChildren(
    ...problems.slice(0, 50).map((p) => {
      const b = make("button", { type: "button", className: p.severity });
      b.append(make("b", { textContent: `${short(p.file)}:${p.line}:${p.col}` }), ` ${p.severity} ${p.text}`);
      if (p.hint) b.append(make("small", { textContent: p.hint }));
      b.onclick = () => go(p.file, p.line, p.col);
      return make("li", {}, b);
    }),
    ...(n > 50 ? [make("li", { textContent: `and ${n - 50} more` })] : []),
  );
  if (wrong && !n) $("problems").replaceChildren(make("li", { textContent: out.trim() }));
  $("problems").hidden = !$("problems").children.length;
  mark();
}

let timer = 0, running = false;
let newer = () => {}; // ends the wait for the warnings of an older text
function changed(value) {
  work.files = { ...work.files, [work.file]: value };
  version++;
  own = true;
  $("model").value = "";
  clearTimeout(timer);
  timer = setTimeout(() => (newer(), compile(true).then(address)), PAUSE);
}

/** The model goes into the address, so that a reload or a link brings it back. */
async function address() {
  if (!own) return;
  const now = version;
  const files = Object.fromEntries(Object.entries(work.files).filter(([, v]) => typeof v === "string"));
  const letters = await fold({ name: work.name, entry: work.entry, files });
  if (now === version) keep({ text: letters, model: null });
}

/** Compiles the text of now; while it runs newer text waits. Gives whether there is a building. */
async function compile(same) {
  if (running) return;
  running = true;
  let done = false;
  try {
    for (let at = -1; at !== version; ) {
      at = version;
      states();
      const { name, entry, files } = work, start = performance.now(), now = state;
      const seen = of_view(now);
      // what `build` does not look for: the warnings of the lint
      const warned = check(entry, files, () => at === version);
      const r = await bimowl(["build", entry, "--no-ifc", "--glb", "out/m.glb", ...seen], files);
      if (at !== version) continue;
      const glb = r.files["out/m.glb"];
      if (!glb) {
        tell(r.out.trim() || r.err || "nothing came out", true);
        done = false;
        continue;
      }
      // another building gets another look at it
      const again = same && good?.entry === entry && good.name === name;
      good = { files, entry, name, state: now };
      put(name, glb, performance.now() - start, again);
      same = true;
      done = true;
      fill();
      const c = await Promise.race([warned, new Promise((done) => (newer = done))]);
      if (c && at === version) tell(c.out.trim() || c.err, c.code !== 0);
    }
  } finally {
    running = false;
  }
  return done;
}

// ---- 3D ----
const metres = (v) => `${v < -0.0005 ? "−" : v > 0.0005 ? "+" : "±"}${Math.abs(v).toFixed(2)}`;

function levels() {
  const cut = $("levels").dataset.cut ?? "";
  // as they stand: the roof on top; the site is no level
  const all = [...view.levels].reverse().sort((a, b) => (a.elevation === null) - (b.elevation === null));
  $("levels").replaceChildren(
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

let asked = 0, chosen = null;
async function picked(id) {
  const mine = ++asked;
  chosen = id;
  keep({ pick: id });
  $("card").hidden = id === null;
  if (id === null) return;
  $("id").textContent = id;
  $("facts").replaceChildren();
  if (!good || id.startsWith("site/")) return;
  const fate = MARKED.exec(id)?.[1], plain = id.replace(MARKED, "");
  const { out } = await bimowl(["show", good.entry, plain, "--json", ...(fate === "down" ? ["--before"] : of_state())], good.files);
  // in colours of light a room says how bright it is
  const bright = lit && plain.includes("/space/") ? await bimowl(["light", good.entry, "--points", plain, "--json"], good.files) : null;
  if (mine !== asked) return;
  let e, x;
  try {
    x = JSON.parse(bright?.out ?? "{}").rooms?.[0];
  } catch {
    // a room without lamps
  }
  try {
    e = JSON.parse(out).elements.find((v) => v.id === plain);
  } catch {
    return;
  }
  if (!e) return;
  const [, file, line, col] = /^(.*):(\d+):(\d+)$/.exec(e.at) ?? [];
  const source = make("button", { type: "button", className: "link", title: "Show it in the text" });
  source.append(file ? `${short(file)}:${line}` : e.at);
  source.onclick = () => file && go(file, +line, +col);
  // a pipe nobody wrote has the line of its boiler or meter; one from a shaft has none
  const words = [["carries", e.carries], ["from", e.from], ["rooms", e.rooms]].filter(([, v]) => v);
  const rows = [
    ...(good.state === "works" ? [["works", { down: "comes down", new: "is new" }[fate] ?? "stands"]] : []),
    ["type", e.type === "-" ? e.kind : `${e.type} (${e.kind})`],
    ...(e.at ? [[e.from ? "source of it" : "source", source, ...(e.block ? [`, ${e.block}`] : [])]] : []),
    ...(x ? [["light", `${x.mean.toFixed(0)} lx on the mean`], ["from, to", `${x.least.toFixed(0)}, ${x.most.toFixed(0)} lx`], ["even", x.even.toFixed(2)]] : []),
    ...words,
    ...(e.shape ? [["shape", e.shape]] : []),
    ...e.quantities.split(", ").filter(Boolean).map((q) => {
      const [name, ...value] = q.split(" ");
      return [name.replaceAll("_", " "), value.join(" ").replace(/m([23])$/, (_, n) => (n === "2" ? "m²" : "m³"))];
    }),
  ];
  $("facts").replaceChildren(...rows.flatMap(([k, ...v]) => [make("dt", { textContent: k }), make("dd", {}, ...v)]));
}

function put(name, glb, ms, same) {
  view.show(glb, same);
  $("name").textContent = name;
  document.title = `${name} — bimowl`;
  const ids = view.ids.filter((id) => !id.startsWith("site/"));
  const many = (end) => ids.filter((id) => id.endsWith(end)).length.toLocaleString("en");
  const sum = good?.state === "works" ? `${many(" (down)")} down, ${many(" (new)")} new` : `${ids.length.toLocaleString("en")} elements`;
  $("sum").textContent = sum + (ms ? `, ${(ms / 1000).toFixed(1)} s` : "");
  const cut = $("levels").dataset.cut;
  if (!same) $("levels").dataset.cut = "";
  else if (cut && !view.levels.some((l) => l.name === cut)) slice(null);
  $("whole").hidden = !$("levels").dataset.cut;
  fates();
  levels();
  picked(same && chosen !== null && view.ids.includes(chosen) ? chosen : null);
  say("");
}

// ---- plan, quantities, brief: made when looked at, from the last good version ----
const TABS = ["text", "view", "plan", "qto", "brief"];
let shown = "view";
function tab(name) {
  // beside the building the text is always there
  if (name === "text" && !narrow.matches) return $("code").focus({ preventScroll: true });
  shown = name;
  document.body.dataset.tab = name;
  for (const t of TABS) {
    const b = $(`tab-${t}`);
    b.setAttribute("aria-selected", String(t === name));
    b.tabIndex = t === name ? 0 : -1;
    // hidden but measured: the camera needs the size of the canvas
    $(`pane-${t}`).inert = t !== name && !(t === "text" && !narrow.matches);
  }
  states();
  keep({ tab: name === "view" ? null : name });
  fill();
}
const narrow = matchMedia("(max-width: 760px)");

const nothing = (where, what) => where.replaceChildren(make("p", { className: "none", textContent: what }));

async function plan() {
  // the storeys of the model, a roof last as in the building
  const all = view.levels.filter((l) => l.elevation !== null).map((l) => l.name), was = $("level").value;
  $("level").replaceChildren(...all.map((l) => make("option", { value: l, textContent: l })));
  $("level").value = all.includes(was) ? was : (all.find((l) => l === "L00") ?? all[0] ?? "");
  // colours have a meaning on a plan of works
  const works = good.state === "works";
  $("colour").disabled = works;
  const colour = works ? "" : $("colour").value, args = ["draw", good.entry, "--level", $("level").value, "-o", "out/p.svg", ...(works ? ["--works"] : of_state())];
  const r = await bimowl(colour ? [...args, "--colour", colour] : args, good.files);
  return () => {
    const svg = r.files["out/p.svg"];
    if (!svg) return nothing($("sheet"), (r.out || r.err).trim());
    // as a picture: nothing in it can run
    const img = $("sheet").querySelector("img") ?? make("img", { alt: "" });
    const old = img.src;
    img.src = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
    img.alt = `Plan of ${$("level").value}`;
    if (old) URL.revokeObjectURL(old);
    if (!img.isConnected) $("sheet").replaceChildren(img);
  };
}

const UNITS = { area: "m²", volume: "m³", length: "m", height: "m", perimeter: "m" };
const unit = (k) => Object.entries(UNITS).find(([end]) => k.endsWith(end))?.[1] ?? "";
const number = (v, k) => (typeof v !== "number" ? v : v.toLocaleString("en", unit(k) ? { minimumFractionDigits: 2, maximumFractionDigits: 2 } : {}));
function table(title, heads, rows) {
  const head = make("tr", {}, ...heads.map(([h, u], i) => make("th", { scope: "col", className: i ? "n" : "", textContent: u ? `${h}, ${u}` : h })));
  return make("table", {}, make("caption", { textContent: title }), make("thead", {}, head), make("tbody", {}, ...rows));
}

async function qto() {
  const works = good.state === "works";
  $("by").disabled = works;
  if (works) return qto_works();
  const by = $("by").value, r = await bimowl(["qto", good.entry, "--by", by, "--json", ...of_state()], good.files);
  return () => {
    let rows;
    try {
      rows = JSON.parse(r.out).rows;
    } catch {
      return nothing($("takeoff"), (r.out || r.err).trim());
    }
    if (!rows.length) return nothing($("takeoff"), by === "use" ? "The model names no spaces." : "Nothing to count.");
    if (by === "use") {
      const all = [...rows.map((v) => make("tr", {}, cell(v.use), cell(number(v.area, "area"), true)))];
      all.push(make("tr", { className: "sum" }, cell("all"), cell(number(rows.reduce((s, v) => s + v.area, 0), "area"), true)));
      return $("takeoff").replaceChildren(table("Spaces", [["use"], ["area", "m²"]], all));
    }
    // a table for every kind (or level), with the quantities that it has
    const key = by === "level" ? "level" : "kind", first = by === "level" ? "kind" : "type";
    const groups = Map.groupBy ? Map.groupBy(rows, (v) => v[key]) : rows.reduce((m, v) => m.set(v[key], [...(m.get(v[key]) ?? []), v]), new Map());
    $("takeoff").replaceChildren(
      ...[...groups].map(([name, list]) => {
        const keys = [...new Set(list.flatMap((v) => Object.keys(v.q)))].filter((k) => k !== "count");
        const heads = [[first], ["pieces"], ...keys.map((k) => [k.replaceAll("_", " "), unit(k)])];
        return table(name, heads, list.map((v) =>
          make("tr", {}, cell(v[first] === "-" ? "" : v[first]), cell(number(v.elements, ""), true), ...keys.map((k) => cell(number(v.q[k], k), true))),
        ));
      }),
    );
  };
}

/** What comes down and what is built, each by kind and type. */
async function qto_works() {
  const r = await bimowl(["works", good.entry, "--json"], good.files);
  return () => {
    let all;
    try {
      all = JSON.parse(r.out);
    } catch {
      return nothing($("takeoff"), (r.out || r.err).trim());
    }
    const one = (title, rows) => {
      const keys = [...new Set(rows.flatMap((v) => Object.keys(v.q)))].filter((k) => k !== "count");
      const heads = [["what"], ["pieces"], ...keys.map((k) => [k.replaceAll("_", " "), unit(k)])];
      return table(title, heads, rows.map((v) =>
        make("tr", {}, cell(`${v.kind} ${v.type === "-" ? "" : v.type}`), cell(number(v.q.count, ""), true), ...keys.map((k) => cell(number(v.q[k], k), true))),
      ));
    };
    const parts = [["comes down", all.down], ["is new", all.new]].filter(([, v]) => v.quantities.length);
    if (!parts.length) return nothing($("takeoff"), "Nothing comes down, and nothing is new.");
    $("takeoff").replaceChildren(...parts.map(([t, v]) => one(t, v.quantities)));
  };
}

async function brief() {
  const file = Object.keys(good.files).find((f) => f.endsWith(".req"));
  if (!file) return () => nothing($("asks"), "This model has no brief: a file brief.req with what the building must do.");
  const r = await bimowl(["test", good.entry, "--brief", file, "--json", ...of_state()], good.files);
  return () => {
    let all;
    try {
      all = JSON.parse(r.out);
    } catch {
      return nothing($("asks"), (r.out || r.err).trim());
    }
    const list = make("ul", { className: "asks" });
    list.append(
      ...all.results.map((v) => {
        const b = make("button", { type: "button", className: v.pass ? "met" : "missed" });
        b.append(
          make("b", { textContent: v.pass ? "met" : "missed" }),
          make("span", { textContent: v.requirement.replace(/^require /, "") }),
          make("span", { className: "got", textContent: v.got }),
        );
        b.onclick = () => go(file, v.line, 1);
        return make("li", {}, b);
      }),
    );
    $("asks").replaceChildren(make("p", { className: "score", textContent: `${all.passed} met, ${all.failed} missed` }), list);
  };
}

let filled = 0;
async function fill() {
  const make_it = { plan, qto, brief }[shown];
  if (!make_it || !good) return;
  const mine = ++filled, put_it = await make_it();
  // an older answer must not come over a newer one
  if (mine === filled) put_it();
}

// ---- in and out ----
/** Compiles and shows other files; what was on the screen stays if that fails. */
async function open(name, files, entry, is_own) {
  say(`Building ${name} …`);
  clearTimeout(timer);
  work = { name, files, entry, file: "" };
  own = is_own;
  version++;
  problems = [];
  list_files();
  const main = files[entry] !== undefined ? entry : `${entry}/main.bimowl`;
  open_file(isText(main) ? main : Object.keys(files).find(isText));
  while (running) await new Promise((done) => setTimeout(done, 20));
  const ok = await compile(false);
  say("");
  return ok;
}

async function example(name) {
  const all = await Promise.all(
    examples[name].files.map(async (f) => {
      const r = await fetch(new URL(f, import.meta.url));
      if (!r.ok) throw new Error(`${f}: ${r.status}`);
      return [f, await r.text()];
    }),
  );
  return open(name, Object.fromEntries(all), examples[name].entry, false);
}

async function given(list) {
  const files = [...list], glb = files.find((f) => /\.glb$/i.test(f.name));
  try {
    const all = {};
    for (const f of files) {
      const text = /\.(bimowl|req|prices)$/i.test(f.name);
      all[f.webkitRelativePath || f.name] = text ? await f.text() : new Uint8Array(await f.arrayBuffer());
    }
    const texts = Object.keys(all).filter((f) => f.endsWith(".bimowl"));
    const entry = texts.find((f) => /(^|\/)main\.bimowl$/.test(f)) ?? texts[0];
    if (!entry && !glb) return say("Give the .bimowl files of a model, or a .glb.", true);
    $("model").value = "";
    keep({ model: null, text: null, cut: null, pick: null, state: null });
    state = "after";
    if (entry) {
      await open(entry.split("/").pop(), all, entry, true);
      await address();
    } else {
      // only to look at: there is no text to it
      good = null;
      work = { name: glb.name, files: {}, entry: "", file: "" };
      version++;
      own = false;
      states();
      list_files();
      text.set("");
      tell("a GLB has no text", false);
      put(glb.name, all[glb.name], 0, false);
      for (const id of ["sheet", "takeoff", "asks"]) nothing($(id), "A GLB has only its shape.");
    }
  } catch (e) {
    say(e.message, true);
  }
}

function save(name, blob) {
  const a = make("a", { href: URL.createObjectURL(blob), download: name });
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 60000);
}

async function download(kind) {
  $("get").open = false;
  if (!good) return say("There is nothing to download yet.", true);
  const name = good.name.replace(/\.bimowl$/, "");
  if (kind === "text") {
    const all = Object.entries(work.files).map(([f, v]) => [f, typeof v === "string" ? new TextEncoder().encode(v) : v]);
    return all.length === 1 ? save(`${name}.bimowl`, new Blob([all[0][1]])) : save(`${name}.zip`, zip(Object.fromEntries(all)));
  }
  say(`Writing ${kind.toUpperCase()} …`);
  const seen = of_view();
  const args = { ifc: ["build", good.entry, "-o", "out/m.ifc", ...of_state()], glb: ["build", good.entry, "--no-ifc", "--glb", "out/m.glb", ...seen], dxf: ["draw", good.entry, "--all", "--dxf", "-o", "out", ...of_state()] };
  const r = await bimowl(args[kind], good.files);
  const made = Object.entries(r.files).filter(([f]) => f.endsWith(`.${kind}`));
  if (!made.length) return say((r.out || r.err).trim(), true);
  say("");
  if (made.length === 1) save(`${name}.${kind}`, new Blob([made[0][1]]));
  else save(`${name}-${kind}.zip`, zip(Object.fromEntries(made.map(([f, v]) => [f.split("/").pop(), v]))));
}

async function link() {
  await address();
  const long = location.href.length > LONG ? ` It has ${location.href.length.toLocaleString("en")} letters: some programs cut that.` : "";
  try {
    await navigator.clipboard.writeText(location.href);
    note(`Link copied.${own ? " The whole model is in it." : ""}${long}`);
  } catch {
    note(`The link is in the address bar.${long}`);
  }
}
let gone = 0;
function note(what) {
  say(what);
  clearTimeout(gone);
  gone = setTimeout(() => $("said").textContent === what && say(""), 3500);
}

function hands() {
  $("fit").onclick = () => view.fit();
  $("pipes").onclick = () => plumb(!pipes);
  $("light").onclick = () => shine(!lit);
  $("scale").append(...LUX.map(([v, c], i) => {
    const box = make("span", { textContent: v || "0" });
    box.style.cssText = `background:#${c};color:${i < 5 ? "#fff" : "#000"}`;
    return box;
  }));
  $("whole").onclick = () => slice(null);
  $("close").onclick = () => (view.select(null), picked(null));
  $("sides").onchange = (e) => {
    view.from(e.target.value);
    e.target.value = "";
  };
  $("open").onclick = () => $("files").click();
  $("files").onchange = (e) => given(e.target.files).then(() => (e.target.value = ""));
  $("file").onchange = (e) => open_file(e.target.value);
  $("link").onclick = link;
  for (const b of document.querySelectorAll("[data-state]")) b.onclick = () => look_at(b.dataset.state);
  for (const i of document.querySelectorAll("#fates input")) i.onchange = fates;
  for (const b of document.querySelectorAll("[data-get]")) b.onclick = () => download(b.dataset.get);
  for (const id of ["level", "colour", "by"]) $(id).onchange = fill;
  const zoom = (k) => {
    const s = $("sheet"), now = +(s.dataset.zoom ?? 1), then = Math.min(8, Math.max(1, now * k));
    const [x, y] = [(s.scrollLeft + s.clientWidth / 2) / now, (s.scrollTop + s.clientHeight / 2) / now];
    s.dataset.zoom = then;
    s.style.setProperty("--zoom", then);
    s.scrollTo(x * then - s.clientWidth / 2, y * then - s.clientHeight / 2);
  };
  $("larger").onclick = () => zoom(1.5);
  $("smaller").onclick = () => zoom(1 / 1.5);
  TABS.forEach((t) => ($(`tab-${t}`).onclick = () => tab(t)));
  $("tabs").onkeydown = (e) => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!step) return;
    const all = TABS.filter((t) => t !== "text" || narrow.matches);
    const next = all[(all.indexOf(shown) + step + all.length) % all.length];
    tab(next);
    $(`tab-${next}`).focus();
  };
  // another link in the same window
  addEventListener("hashchange", () => location.reload());
  narrow.onchange = () => tab(shown === "text" && !narrow.matches ? "view" : shown);
  addEventListener("dragover", (e) => e.preventDefault());
  addEventListener("drop", (e) => {
    if (!e.dataTransfer.files.length) return;
    e.preventDefault();
    given(e.dataTransfer.files);
  });
  addEventListener("pointerdown", (e) => {
    if (!$("get").contains(e.target)) $("get").open = false;
  });
  addEventListener("keydown", (e) => {
    if (e.key === "Escape") $("get").open = false;
    if (e.target.closest("input, select, textarea") || e.ctrlKey || e.metaKey || shown !== "view") return;
    if (e.key === "Escape") $("close").onclick();
    if (e.key === "f") view.fit();
  });
  $("model").onchange = async (e) => {
    const name = e.target.value;
    keep({ model: name, text: null, cut: null, pick: null, state: null });
    state = "after";
    await example(name).catch((x) => say(x.message, true));
  };
}

async function begin() {
  try {
    view = viewer($("view"), { onpick: picked, onlost: () => say("The graphics card stopped. Load the page again.", true) });
  } catch (e) {
    return say(e.message, true);
  }
  window.bimowl = { view };
  // on a narrow screen the list would hide the building
  if (narrow.matches) $("side").open = false;
  text = editor($("code"), $("back"), changed);
  hands();
  const now = new URLSearchParams(location.hash.slice(1));
  if (["before", "works"].includes(now.get("state"))) state = now.get("state");
  pipes = now.get("pipes") === "1";
  lit = !pipes && state !== "works" && now.get("lux") === "1";
  tab(TABS.includes(now.get("tab")) ? now.get("tab") : "view");
  examples = await (await fetch(new URL("examples.json", import.meta.url))).json();
  $("model").append(...Object.keys(examples).map((n) => make("option", { value: n, textContent: n })));
  let ok = false, given_text = null;
  if (now.get("text")) {
    try {
      const { name, entry, files } = await unfold(now.get("text"));
      if (![name, entry, ...Object.values(files)].every((v) => typeof v === "string")) throw new Error("no model in it");
      given_text = { name, entry, files };
    } catch (e) {
      note(`The model in the link cannot be read: ${e.message}`);
      keep({ text: null });
    }
  }
  if (given_text) {
    ok = await open(given_text.name, given_text.files, given_text.entry, true);
    $("model").value = "";
  } else {
    const first = Object.hasOwn(examples, now.get("model") ?? "") ? now.get("model") : "house";
    $("model").value = first;
    ok = await example(first);
  }
  if (!ok) return;
  if (now.get("cut")) slice(now.get("cut"));
  if (now.get("pick") && view.select(now.get("pick"))) await picked(now.get("pick"));
}

window.ready = begin().catch((e) => say(e.message, true));
