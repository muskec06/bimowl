// The page of homes: filters, a list, a home. `viewer` stands above (web/viewer.mjs).

const $ = (id) => document.getElementById(id);
/** An element with attributes, or properties of the same name, and what is in it. */
const make = (tag, set = {}, ...inside) => {
  const e = Object.assign(document.createElement(tag), set);
  e.append(...inside.filter((x) => x !== null));
  return e;
};
async function unpack(id) {
  const bytes = Uint8Array.from(atob($(id).textContent), (c) => c.charCodeAt(0));
  $(id).remove();
  return new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream("deflate-raw"))).arrayBuffer();
}

const data = JSON.parse(new TextDecoder().decode(await unpack("homes")));
const say = data.words, homes = data.homes;
const number = (v, to = 1) => v.toLocaleString(data.language, { maximumFractionDigits: to });
const m2 = (v) => `${number(v)} m²`;
const price = (h) => (h.price === null ? "" : `${number(h.price, 2)} ${data.currency}`);
const levels = data.levels.filter((l) => homes.some((h) => h.levels.includes(l.name)));
// storey by storey, `Home 2` before `Home 10`
const floor = (h) => data.levels.findIndex((l) => l.name === h.levels[0]);
homes.sort((a, b) => floor(a) - floor(b) || a.name.localeCompare(b.name, data.language, { numeric: true }));
const mixes = [...new Set(homes.map((h) => h.rooms).filter(Boolean))].sort();
const kept = homes.some((h) => h.state !== null);
const badge = (h) => (h.state === null ? null : make("span", { className: `state ${h.state}`, textContent: say[h.state] }));

const asks = { rooms: "", storey: "", area: 0, free: false };
let one = null, view = null;
const fits = (h) =>
  (!asks.rooms || h.rooms === asks.rooms) && (!asks.storey || h.levels.includes(asks.storey)) &&
  h.gross >= asks.area && (!asks.free || h.state === "free");

// ---- the picture ----
const SOFT = [0.16, 0.45, 0.93, 0.3], STRONG = [0.04, 0.3, 0.95, 0.62];
/** The rooms of a home as triangles in metres, y up; in a cut only their floors. */
function body(h) {
  const out = [], put = (x, y, z) => out.push(x / 1000, z / 1000, -y / 1000);
  for (const { level, z: [low, high], ring, floor } of h.bodies) {
    const cut = asks.storey !== "";
    if (cut && data.levels[level].name !== asks.storey) continue;
    for (let i = 0; i < floor.length; i += 2) {
      put(floor[i], floor[i + 1], cut ? low + 60 : high);
      if (!cut) put(floor[i], floor[i + 1], low);
    }
    if (cut) continue;
    for (let i = 0; i < ring.length; i += 2) {
      const [ax, ay, bx, by] = [ring[i], ring[i + 1], ring[(i + 2) % ring.length], ring[(i + 3) % ring.length]];
      for (const [x, y, z] of [[ax, ay, low], [bx, by, low], [bx, by, high], [ax, ay, low], [bx, by, high], [ax, ay, high]]) put(x, y, z);
    }
  }
  return out;
}
function mark() {
  if (!view) return;
  const some = asks.rooms || asks.storey || asks.area || asks.free;
  const list = [];
  if (one) list.push({ at: body(one), colour: STRONG });
  if (some) for (const h of homes) if (h !== one && fits(h)) list.push({ at: body(h), colour: SOFT });
  view.mark(list.filter((m) => m.at.length), asks.storey === "");
}
/** How far a point is from a room, in plan. */
function away(ring, x, y) {
  let least = Infinity, inside = false;
  for (let i = 0; i < ring.length; i += 2) {
    const [ax, ay, bx, by] = [ring[i], ring[i + 1], ring[(i + 2) % ring.length], ring[(i + 3) % ring.length]];
    if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) inside = !inside;
    const [dx, dy] = [bx - ax, by - ay], t = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
    least = Math.min(least, Math.hypot(x - ax - t * dx, y - ay - t * dy));
  }
  return inside ? 0 : least;
}
/** The home at a place of the picture: a wall or a balcony is that of the nearest one. */
function home_at([x, up, z]) {
  let best = null, least = 2200;
  for (const h of homes) {
    for (const { level, z: [low, high], ring } of h.bodies) {
      if (asks.storey && data.levels[level].name !== asks.storey) continue;
      const off = Math.max(low - up * 1000, up * 1000 - high, 0);
      const d = away(ring, x * 1000, -z * 1000) + 3 * off;
      if (d < least) [best, least] = [h, d];
    }
  }
  return best;
}

// ---- the list and a home ----
const facts = (h) => [h.rooms, h.levels.join(" – "), m2(h.gross), h.looks.join(" ")].filter(Boolean).join(" · ");
function list() {
  const found = homes.filter(fits);
  $("list").replaceChildren(...found.map((h) => {
    const b = make("button", { type: "button", className: h.state === "sold" ? "gone" : "" },
      make("b", { textContent: h.name }),
      make("span", { className: "end", textContent: h.state === "sold" ? "" : price(h) }),
      make("small", { textContent: facts(h) }), make("span", { className: "end" }, badge(h)));
    b.dataset.id = h.id;
    b.addEventListener("click", () => open(h));
    return make("li", {}, b);
  }));
  $("none").hidden = found.length > 0;
  const free = homes.filter((h) => h.state === "free").length;
  const some = found.length === homes.length ? "" : `${found.length} / `;
  $("sum").textContent = [`${say.homes}: ${some}${homes.length}`, kept && `${say.free}: ${free}`].filter(Boolean).join(" · ");
  mark();
}
const pictures = new Map();
function picture(k) {
  if (!pictures.has(k)) pictures.set(k, URL.createObjectURL(new Blob([data.plans[k].svg], { type: "image/svg+xml" })));
  return pictures.get(k);
}
const table = (rows) =>
  make("dl", {}, ...rows.filter(([, v]) => v).flatMap(([k, v]) => [make("dt", { textContent: k }), make("dd", { textContent: v })]));
function about(h) {
  const plans = h.plans.map(({ plan, rooms }, i) => {
    const [width, height] = data.plans[plan].size;
    const level = h.plans.length > 1 ? h.levels[i] : "";
    const near = make("button", { type: "button" }, make("img", { src: picture(plan), width, height, alt: [h.name, level].filter(Boolean).join(", ") }));
    // the place under the finger stays there
    near.addEventListener("click", (e) => {
      const r = near.getBoundingClientRect(), [x, y] = [(e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height];
      if (!near.classList.toggle("near")) return;
      near.scrollTo(x * near.scrollWidth - near.clientWidth / 2, y * near.scrollHeight - near.clientHeight / 2);
    });
    return make("figure", {}, near, make("figcaption", { textContent: [level && `${say.level} ${level}`, ...rooms].filter(Boolean).join(" · ") }));
  });
  const parts = [
    make("h2", { textContent: h.name, tabIndex: -1 }),
    make("p", { className: "sub", textContent: [h.type && `${say.type} ${h.type}`, h.rooms, h.levels.join(" – ")].filter(Boolean).join(" · ") }),
    badge(h),
    h.price === null || h.state === "sold" ? null : make("p", { className: "cost", textContent: price(h) }),
    ...plans,
    make("h3", { textContent: say.m2 }),
    table([[say.net, m2(h.net)], [say.gross, m2(h.gross)], [say.balconies, h.balcony > 0 ? m2(h.balcony) : ""], [say.looks, h.looks.join(", ")]]),
  ];
  if (h.sun) {
    const days = [say.dec, say.mar, say.jun].map((d, i) => [d, `${number(h.sun[i])} ${say.hours}`]);
    parts.push(make("h3", { textContent: say.sun }), table(days), make("p", { className: "note", textContent: say.sunnote }));
  }
  if (h.areas.length) parts.push(make("h3", { textContent: say.rooms }), table(h.areas.map(([n, a]) => [n, m2(a)])));
  return parts.filter(Boolean);
}
let place = 0; // of the list, for the way back
function open(h, move = true) {
  if (!one) place = $("side").scrollTop;
  one = h;
  $("about").replaceChildren(...about(h));
  $("all").hidden = true;
  $("one").hidden = false;
  $("side").scrollTop = 0;
  history.replaceState(null, "", `#${encodeURIComponent(h.id)}`);
  if (move) $("about").querySelector("h2").focus({ preventScroll: true });
  mark();
}
function close() {
  if (!one) return;
  const id = one.id;
  one = null;
  $("one").hidden = true;
  $("all").hidden = false;
  history.replaceState(null, "", "#");
  $("side").scrollTop = place;
  $("list").querySelector(`[data-id="${CSS.escape(id)}"]`)?.focus({ preventScroll: true });
  mark();
}

// ---- what one asks for ----
function pick(title, all, change) {
  const s = make("select", {}, make("option", { value: "", textContent: say.any }), ...all.map((v) => make("option", { value: v, textContent: v })));
  s.addEventListener("change", () => change(s.value));
  return make("label", { textContent: title }, s);
}
function storey(name) {
  asks.storey = name;
  view?.cut(name || null);
  list();
}
const ask = $("ask");
ask.addEventListener("submit", (e) => e.preventDefault());
if (mixes.length > 1) ask.append(pick(say.rooms, mixes, (v) => ((asks.rooms = v), list())));
if (levels.length > 1) ask.append(pick(say.storey, levels.map((l) => l.name), storey));
const sizes = homes.map((h) => h.gross), [small, large] = [Math.floor(Math.min(...sizes)), Math.floor(Math.max(...sizes))];
if (large > small) {
  const text = make("span"), range = make("input", { type: "range", min: small, max: large, value: small });
  const show = () => (text.textContent = `${say.gross} ≥ ${m2(Number(range.value))}`);
  range.addEventListener("input", () => {
    // the smallest value asks for nothing
    asks.area = Number(range.value) > small ? Number(range.value) : 0;
    show();
    list();
  });
  show();
  ask.append(make("label", {}, text, range));
}
if (kept) {
  const box = make("input", { type: "checkbox" });
  box.addEventListener("change", () => ((asks.free = box.checked), list()));
  ask.append(make("label", { className: "tick" }, box, say.onlyfree));
}
ask.hidden = !ask.children.length;

$("name").textContent = data.name;
$("none").textContent = say.nofit;
$("back").textContent = say.back;
$("whole").textContent = say.building;
$("top").textContent = say.fromtop;
$("no3d").textContent = say.no3d;
$("foot").textContent = [say.touch, data.asof && `${say.asof} ${data.asof}`, data.office].filter(Boolean).join(" · ");
if (data.logo) {
  $("logo").src = URL.createObjectURL(new Blob([data.logo], { type: "image/svg+xml" }));
  $("logo").alt = data.office ?? "";
  $("logo").hidden = false;
}
$("back").addEventListener("click", close);
addEventListener("keydown", (e) => e.key === "Escape" && close());

const lost = () => {
  view = null;
  $("view").hidden = $("look").hidden = true;
  $("no3d").hidden = false;
};
try {
  view = viewer($("view"), {
    onlost: lost,
    onpick(id, at) {
      view.select(null);
      const h = id && at && !id.startsWith("site/") ? home_at(at) : null;
      if (h) open(h, false);
    },
  });
  view.show(new Uint8Array(await unpack("model")));
} catch (e) {
  console.warn(e);
  lost();
}
$("whole").addEventListener("click", () => {
  const s = [...ask.querySelectorAll("select")].at(-1);
  if (asks.storey) s.value = "";
  storey("");
  view.from("iso");
});
$("top").addEventListener("click", () => view.from("top"));
list();
const named = () => homes.find((h) => h.id === decodeURIComponent(location.hash.slice(1)));
if (named()) open(named(), false);
addEventListener("hashchange", () => (named() ? open(named()) : close()));
window.page = { data, home_at, view: () => view };
