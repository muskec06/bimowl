// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// Opens every example of target/site (scripts/site.sh) in a browser, clicks a known element and
// finds its id, type and source line; cuts, hides, taps on a narrow screen. Then writes in the text
// and looks at plan, quantities, brief, link and downloads. Nothing may be asked of another server.
//   NODE_PATH=<where playwright or playwright-core is> node scripts/viewer-check.mjs [--quick] [--only choose] [--time] [--shots <dir>]
// --quick: one example instead of all
// BROWSER_CHANNEL=chrome takes the installed Chrome instead of playwright's own browser.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { cpus, tmpdir } from "node:os";
import { join } from "node:path";

const need = createRequire(import.meta.url);
let playwright;
try {
  playwright = need("playwright");
} catch {
  playwright = need("playwright-core");
}
const ROOT = "target/site";
const TYPES = { html: "text/html", mjs: "text/javascript", wasm: "application/wasm", json: "application/json", svg: "image/svg+xml", webp: "image/webp" };
// something in an outer wall, the side it is seen from, its type and source line
const KNOWN = JSON.parse(await readFile(new URL("viewer-check.json", import.meta.url)));
// the line is looked up: an example may get lines above it
for (const [name, k] of Object.entries(KNOWN)) {
  const lines = readFileSync(new URL(`../examples/${name}/main.bimowl`, import.meta.url), "utf8").split("\n");
  k.line = `main.bimowl:${lines.findIndex((l) => l.trim() === k.source) + 1}`;
}
const given = (name) => (process.argv.includes(name) ? (process.argv[process.argv.indexOf(name) + 1] ?? true) : null);
const shots = given("--shots");
const WIDE = { viewport: { width: 1200, height: 760 } };

const server = createServer(async (ask, answer) => {
  const path = decodeURIComponent(new URL(ask.url, "http://x").pathname).replace(/\/$/, "/index.html");
  try {
    const body = await readFile(ROOT + path);
    answer.writeHead(200, { "content-type": TYPES[path.split(".").pop()] ?? "text/plain" });
    answer.end(body);
  } catch {
    answer.writeHead(404).end();
  }
}).listen(0);
await new Promise((done) => server.once("listening", done));
const home = `http://localhost:${server.address().port}/`;
const browser = await playwright.chromium.launch({
  channel: process.env.BROWSER_CHANNEL || undefined,
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});

let bad = 0;
const must = (ok, what) => {
  if (ok) return;
  console.log(`error: ${what}`);
  bad++;
};

async function visit(hash, options, noted = false) {
  const page = await browser.newPage(options);
  page.on("pageerror", (e) => must(false, `${hash}: ${e.message}`));
  page.on("request", (r) => must(r.url().startsWith(home) || /^(data|blob):/.test(r.url()), `${hash}: asks ${r.url()}`));
  page.on("response", (r) => must(r.ok(), `${hash}: ${r.status()} ${r.url()}`));
  await page.goto(`${home}#${hash}`);
  await page.evaluate(() => window.ready);
  must(noted || !(await page.locator("#said").isVisible()), `${hash}: says ${await page.textContent("#said")}`);
  return page;
}
/** Turns to a side and gives the place on the screen of the middle of an element. */
const place = (page, side, id) =>
  page.evaluate(([side, id]) => {
    const { view } = window.bimowl, r = document.getElementById("view").getBoundingClientRect();
    view.from(side);
    const [a, b] = view.box(id);
    const [x, y] = view.project(a.map((v, k) => (v + b[k]) / 2));
    return [x + r.left, y + r.top];
  }, [side, id]);
const shot = async (page, name) => {
  if (!shots) return;
  await page.evaluate(() => window.bimowl.view.settled());
  await page.screenshot({ path: `${shots}/${name}.png` });
};

async function wide(name) {
  const { id, side, type, line } = KNOWN[name];
  const page = await visit(`model=${name}`, { viewport: shots ? { width: 1280, height: 800 } : { width: 1100, height: 640 } });
  const [x, y] = await place(page, side, id);
  await page.mouse.click(x, y);
  await page.waitForFunction(() => document.querySelector("#facts dd"), null, { timeout: 20000 }).catch(() => {});
  must((await page.textContent("#id")) === id, `${name}: clicked ${id}, got ${await page.textContent("#id")}`);
  const facts = await page.textContent("#facts");
  must(facts.includes(type) && facts.includes(line), `${name}: ${id} shows ${facts}`);
  must(page.url().includes(`pick=${id}`), `${name}: address ${page.url()}`);
  await shot(page, `${name}-pick`);

  // without its level it is not there
  const level = id.split("/")[0];
  await page.getByRole("checkbox", { name: `Show ${level}`, exact: true }).uncheck();
  const other = await page.evaluate(([x, y]) => {
    const r = document.getElementById("view").getBoundingClientRect();
    return window.bimowl.view.hit(x - r.left, y - r.top).id;
  }, [x, y]);
  must(!other?.startsWith(`${level}/`), `${name}: hidden ${level} still gives ${other}`);
  await page.getByRole("checkbox", { name: `Show ${level}`, exact: true }).check();

  // from above a cut shows that level or what lies below it, and never what is above
  await page.getByRole("button", { name: level }).click();
  const seen = await page.evaluate(() => {
    const { view } = window.bimowl;
    view.from("top");
    const c = document.getElementById("view");
    const all = new Set();
    for (let i = 1; i < 12; i++) for (let k = 1; k < 12; k++) all.add(view.hit((c.clientWidth * i) / 12, (c.clientHeight * k) / 12).id);
    const at = new Map(view.levels.map((l) => [l.name, l.elevation]));
    return [...all].filter((id) => id && !id.startsWith("site/")).map((id) => [id, at.get(id.split("/")[0])]);
  });
  const height = Number((await page.locator('#levels [aria-pressed="true"] .at').textContent()).replace("−", "-").replace("±", ""));
  must(seen.some(([id]) => id.startsWith(`${level}/`)), `${name}: the cut shows nothing of ${level}`);
  const above = seen.filter(([, z]) => z > height + 1.3);
  must(!above.length, `${name}: above the cut at ${level}: ${above[0]}`);
  await shot(page, `${name}-cut`);
  if (given("--time")) {
    const [machine, ms] = await page.evaluate(async () => {
      const { view } = window.bimowl;
      view.cut(null);
      view.from("iso");
      await new Promise(requestAnimationFrame);
      const start = performance.now();
      for (let i = 0; i < 20; i++) {
        view.turn(0.05);
        await new Promise(requestAnimationFrame);
        view.finish();
      }
      return [view.machine, (performance.now() - start) / 20];
    });
    console.log(`${name}: ${ms.toFixed(0)} ms a picture while turning; ${machine}; ${cpus()[0].model}, ${cpus().length} cores`);
  }
  await page.close();
}

// where the entrance of the house stands in its file
const ENTRANCE = KNOWN.house.line.split(":")[1];

async function narrow() {
  const name = "house", { id, side } = KNOWN[name];
  const page = await visit(`model=${name}`, { viewport: { width: 390, height: 780 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true });
  must(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "narrow: wider than the screen");
  must(!(await page.locator("#side").getAttribute("open")) , "narrow: the list of levels is open and hides the building");
  const [x, y] = await place(page, side, id);
  await page.touchscreen.tap(x, y);
  await page.waitForFunction(() => document.querySelector("#facts dd"), null, { timeout: 20000 }).catch(() => {});
  must((await page.textContent("#id")) === id && (await page.locator("#card").isVisible()), `narrow: tapped ${id}, got ${await page.textContent("#id")}`);
  await shot(page, "narrow-pick");
  await page.locator("#facts .link").tap();
  must(await page.locator("#code").isVisible() && (await page.locator("#back .here i").textContent()) === ENTRANCE, "narrow: the source line is not shown");
  await shot(page, "narrow-text");
  for (const t of ["plan", "qto", "brief"]) {
    await page.locator(`#tab-${t}`).tap();
    must(!(await page.locator(`#pane-${t}`).evaluate((e) => e.inert || e.scrollWidth > e.clientWidth)), `narrow: ${t} is not shown or too wide`);
    await shot(page, `narrow-${t}`);
  }
  await page.close();
}

/** Files of one's own: a model that is wrong says where, and the last picture stays. */
async function own() {
  const page = await visit("model=house", WIDE);
  const text = String(await readFile("examples/house/main.bimowl"));
  const give = (t) => page.setInputFiles("#files", { name: "mine.bimowl", mimeType: "text/plain", buffer: Buffer.from(t) });
  await give(text.replace(/^grid x/m, "gridd x"));
  await page.locator("#state.wrong").waitFor({ timeout: 20000 });
  must(/mine\.bimowl:4:1 error/.test(await page.textContent("#problems")), `own: ${await page.textContent("#problems")}`);
  must((await page.textContent("#name")) === "house", "own: the last good model is gone");
  await give(text);
  await page.waitForFunction(() => document.getElementById("name").textContent === "mine.bimowl", null, { timeout: 20000 }).catch(() => must(false, "own: a good file does not open"));
  await page.close();
}

/** Writes: another height gives another area and a brief that is missed; wrong text keeps the building. */
async function written() {
  const page = await visit("model=house&tab=qto", { ...WIDE, acceptDownloads: true });
  const says = (where, what, why) =>
    page.waitForFunction(([w, t]) => document.querySelector(w).textContent.includes(t), [where, what], { timeout: 20000 })
      .catch(async () => must(false, `written: ${why}: ${(await page.textContent(where)).slice(0, 200)}`));
  const write = async (a, b) => {
    const at = (await page.inputValue("#code")).indexOf(a);
    must(at >= 0, `written: no "${a}" in the text`);
    await page.locator("#code").evaluate((e, [from, to]) => (e.focus(), e.setSelectionRange(from, to)), [at, at + a.length]);
    await page.keyboard.insertText(b);
  };
  const before = given_by(["qto", "examples/house"]);
  await says("#takeoff", before, "the area of the example");
  await write("level RF at 5800", "level RF at 6400");
  const after = given_by(["qto", "examples/house"], (t) => t.replace("level RF at 5800", "level RF at 6400"));
  must(before !== after, "written: the height changes nothing");
  await says("#takeoff", after, `the area after a change, ${after}`);
  await page.click("#tab-brief");
  await says("#asks", "missedheight <= 6 m6.4 m", "the brief does not see the height");
  await shot(page, "brief");
  await page.click("#tab-plan");
  await page.locator("#sheet img").waitFor();
  must(await page.locator("#sheet img").evaluate((e) => e.decode().then(() => e.naturalWidth > 0)), "written: no plan");

  // a wrong line is marked and told, and a click goes there
  await write("door D100 on 1", "door D101 on 1");
  await page.locator("#back .error").waitFor({ timeout: 20000 });
  must((await page.locator("#back .error i").textContent()) === ENTRANCE, "written: another line is marked");
  must((await page.evaluate(() => window.bimowl.view.box("L00/door/entrance"))) !== null, "written: the building is gone");
  await page.locator("#problems button").first().click();
  must((await page.locator("#code").evaluate((e) => e.value.slice(0, e.selectionStart).split("\n").length)) === +ENTRANCE, "written: the click on a problem goes elsewhere");
  await shot(page, "wrong");
  await write("door D101 on 1", "door D100 on 1");
  await page.locator("#back .error").waitFor({ state: "detached", timeout: 20000 });
  // what is quick to write is not compiled letter by letter, and the last word counts
  await page.waitForFunction(() => location.hash.includes("text="));
  const link = await page.evaluate(async () => {
    const before = location.href;
    for (let i = 0; i < 20 && location.href === before; i++) await new Promise((done) => setTimeout(done, 100));
    return location.href;
  });

  for (const [kind, name, start] of [["ifc", "house.ifc", "ISO-10303-21"], ["glb", "house.glb", "glTF"], ["dxf", "house-dxf.zip", "PK"], ["text", "house.zip", "PK"]]) {
    await page.click("#get summary");
    const [file] = await Promise.all([page.waitForEvent("download", { timeout: 20000 }), page.click(`[data-get="${kind}"]`)]);
    const bytes = await readFile(await file.path());
    must(file.suggestedFilename() === name && String(bytes.subarray(0, start.length)) === start, `written: ${kind} gives ${file.suggestedFilename()}`);
    if (start === "PK") {
      // read by another program than the one that wrote it
      const list = execFileSync("python3", ["-I", "-c", "import sys,zipfile;z=zipfile.ZipFile(sys.argv[1]);assert z.testzip() is None;print(len(z.namelist()))", await file.path()]);
      must(Number(list) > 1, `written: ${name} holds ${list}`);
    }
  }
  await page.close();

  const other = await visit(link.split("#")[1], WIDE);
  must((await other.inputValue("#code")).includes("level RF at 6400"), "written: the link has another text");
  must((await other.locator("#levels .at").first().textContent()) === "+6.40", "written: the link shows another building");
  await other.close();
  const broken = await visit("text=bm9uc2Vuc2U", WIDE, true);
  must((await broken.textContent("#name")) === "house", "written: a broken link shows nothing");
  await broken.close();
}

/** Twenty thousand elements: while they move only what makes a difference, at rest all of them. */
async function large() {
  const page = await visit("model=flats-40", { viewport: { width: 390, height: 780 }, hasTouch: true });
  const [moving, id, rest] = await page.evaluate(async () => {
    const { view } = window.bimowl;
    view.turn(0.05);
    await new Promise(requestAnimationFrame);
    await new Promise((done) => setTimeout(done, 0));
    const moving = view.drawn;
    // a click asks all that is there
    view.from("south");
    const [a, b] = view.box("L20/slab/balcony.1.A-B") ?? view.box("L20/wall/1.A-I");
    const id = view.hit(...view.project(a.map((v, k) => (v + b[k]) / 2))).id;
    return [moving, id, view.drawn];
  });
  must(moving > 50000 && moving < rest / 5, `large: ${moving} triangles while it moves, ${rest} at rest`);
  must(id?.startsWith("L20/") || id?.startsWith("L19/"), `large: a click on L20 gives ${id}`);
  await page.close();
}

/** Light in colours on the floors, a scale beside it, and a room that says how bright it is. */
async function light() {
  const page = await visit("model=villa", WIDE);
  const scale = page.locator("#scale");
  must(!(await scale.isVisible()), "light: the scale is there at first");
  await page.locator("#light").click();
  const room = "L00/space/villa.living";
  const there = (on) => page.waitForFunction((on) => window.bimowl.view.lit === on, on, { timeout: 30000 })
    .catch(() => must(false, `light: the colours are ${on ? "not there" : "still there"}`));
  await there(true);
  must((await scale.isVisible()) && (await scale.locator("span").count()) === 8, "light: no scale of 8 steps");
  must(page.url().includes("lux=1"), `light: address ${page.url()}`);
  await page.evaluate(() => window.bimowl.view.from("iso"));
  await shot(page, "light");
  await page.locator("#light").click();
  await there(false);
  await page.close();
  const card = await visit(`model=villa&lux=1&cut=L00&pick=${room}`, WIDE);
  await card.waitForFunction(() => document.querySelector("#facts dd"), null, { timeout: 20000 }).catch(() => {});
  must(/\d+ lx on the mean/.test(await card.textContent("#facts")), `light: ${room} says ${await card.textContent("#facts")}`);
  await shot(card, "light-card");
  await card.close();
}

/** The pipes nobody wrote: off at first, in a layer of their own with the building faint, and off again. */
async function pipes() {
  const page = await visit("model=villa", WIDE);
  const there = () => page.evaluate(() => window.bimowl.view.levels.some((l) => l.name === "pipes"));
  must(!(await there()), "pipes: they are there at first");
  const turn = async (on) => {
    await page.locator("#pipes").click();
    await page.waitForFunction((on) => window.bimowl.view.levels.some((l) => l.name === "pipes") === on, on, { timeout: 30000 })
      .catch(() => must(false, `pipes: still ${on ? "away" : "there"}`));
  };
  await turn(true);
  must(page.url().includes("pipes=1"), `pipes: address ${page.url()}`);
  const of = await page.evaluate(() => window.bimowl.view.ids.filter((i) => i.includes("/pipe/")));
  must(["heating", "cold", "stack", "boiler"].some((w) => of.some((i) => i.includes(w))) && of.length > 20, `pipes: ${of.length} of them`);
  await shot(page, "pipes");
  await turn(false);
  await page.close();

  // a pipe nobody wrote says what it is
  const one = of.find((i) => /boiler\.flow-/.test(i)), card = await visit(`model=villa&pipes=1&pick=${one}`, WIDE);
  await card.waitForFunction(() => document.querySelector("#facts dd"), null, { timeout: 20000 }).catch(() => {});
  must(/warm water to the radiators.*boiler/s.test(await card.textContent("#facts")), `pipes: ${one} says ${await card.textContent("#facts")}`);
  await shot(card, "pipes-card");
  await card.close();

  // what becomes of pipes in works: a boiler and radiators before, one more after
  const works = await visit("model=refit&state=works", WIDE);
  await works.locator("#code").evaluate((e) => {
    e.focus();
    e.value = `${e.value.replace("\nworks\n", `
type piece R10 shape radiator size 1000x100 height 600 watts 1000
override L00
  furnish living: boiler on east from north 600, R10 on south as low
  furnish hall: R10 on north from west 300 as hall
works
`)}  furnish bed: R10 on west as bed\n`;
    e.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await works.waitForFunction(() => window.bimowl.view.ids.some((i) => i.includes("bed.bed (new)")), null, { timeout: 30000 })
    .catch(() => must(false, "pipes: the radiator of the works is not there"));
  await works.locator("#pipes").click();
  await works.waitForFunction(() => window.bimowl.view.levels.some((l) => l.name === "pipes"), null, { timeout: 30000 })
    .catch(() => must(false, "pipes: none among the works"));
  const fates = await works.evaluate(() => window.bimowl.view.ids.filter((i) => i.includes("/pipe/")).map((i) => / \((\w+)\)$/.exec(i)?.[1] ?? "stands"));
  must(["stands", "down", "new"].every((f) => fates.includes(f)), `pipes: of works only ${[...new Set(fates)]}`);
  await shot(works, "pipes-works");
  await works.close();
}

/** A building that stands: before, works and after, in 3D, on the plan and in numbers, on a phone. */
async function works() {
  const page = await visit("model=refit&state=works", { viewport: { width: 390, height: 780 }, hasTouch: true });
  const ids = () => page.evaluate(() => window.bimowl.view.ids);
  const has = async (all, none, when) => {
    const now = await ids();
    must(all.every((i) => now.includes(i)) && !none.some((i) => now.includes(i)), `works: ${when} shows ${now.filter((i) => /middle|rooms|A\.1-2/.test(i))}`);
  };
  await has(["L00/wall/middle (down)", "L00/wall/rooms (new)", "L00/wall/A.1-2", "L00/wall/A.1-2 (down)"], ["L00/wall/middle"], "works");
  // the piece broken out of the wall can be clicked, and says where it is written
  const [x, y] = await place(page, "west", "L00/wall/A.1-2 (down)");
  await page.touchscreen.tap(x, y);
  await page.waitForFunction(() => document.querySelector("#facts dd"), null, { timeout: 20000 }).catch(() => {});
  const facts = await page.textContent("#facts");
  must(facts.includes("comes down") && facts.includes("W30") && facts.includes("main.bimowl:"), `works: the piece says ${facts}`);
  // without what comes down one looks through the new opening
  await page.evaluate(() => document.querySelector('#fates input[value="down"]').click());
  const through = await page.evaluate(([x, y]) => {
    const r = document.getElementById("view").getBoundingClientRect();
    return window.bimowl.view.hit(x - r.left, y - r.top).id;
  }, [x, y]);
  must(through !== "L00/wall/A.1-2 (down)" && through !== "L00/wall/A.1-2", `works: in the new opening is ${through}`);
  await page.locator("#tab-plan").tap();
  await page.locator("#sheet img").waitFor();
  await page.locator("#tab-qto").tap();
  await page.locator("#takeoff table").first().waitFor();
  must(/comes down.*is new/s.test(await page.textContent("#takeoff")), "works: the numbers have not both parts");
  must(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "works: wider than the screen");
  const turn = async (to) => {
    await page.locator(`[data-state="${to}"]`).tap();
    await page.waitForFunction((n) => !window.bimowl.view.ids.some((i) => /\)$/.test(i)) && window.bimowl.view.ids.includes(n), to === "before" ? "L00/wall/middle" : "L00/wall/rooms", { timeout: 20000 })
      .catch(async () => must(false, `works: ${to} shows ${await ids()}`));
  };
  await turn("before");
  must(page.url().includes("state=before"), `works: address ${page.url()}`);
  await turn("after");
  await page.close();
}

/** The gallery: nothing missing, nothing wider than the screen, every building opens in the editor. */
async function gallery() {
  const page = await browser.newPage({ viewport: { width: 390, height: 780 } });
  page.on("response", (r) => must(r.ok(), `gallery: ${r.status()} ${r.url()}`));
  page.on("request", (r) => must(r.url().startsWith(home) || r.url().startsWith("data:"), `gallery: asks ${r.url()}`));
  await page.goto(`${home}gallery.html`);
  must(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "gallery: wider than the screen");
  const broken = await page.evaluate(async () => {
    const all = [...document.images];
    for (const i of all) i.loading = "eager";
    await Promise.all(all.map((i) => i.decode().catch(() => {})));
    return all.filter((i) => !i.naturalWidth).map((i) => i.src);
  });
  must(!broken.length, `gallery: no picture at ${broken}`);
  const links = await page.$$eval(".go a[href*='#model=']", (all) => all.map((a) => a.hash.slice(1)));
  must(links.length > 5, `gallery: ${links.length} buildings`);
  await page.close();
  for (const l of process.argv.includes("--quick") ? links.slice(1, 2) : links) {
    const e = await visit(l, WIDE);
    must((await e.textContent("#name")) === new URLSearchParams(l).get("model"), `gallery: ${l} opens ${await e.textContent("#name")}`);
    await e.close();
  }
}

/** The page to choose a home on, at the size of a phone: list, picture, filters, one home. */
async function choose() {
  const page = await browser.newPage({ viewport: { width: 390, height: 780 }, hasTouch: true });
  page.on("pageerror", (e) => must(false, `choose: ${e.message}`));
  const url = `${home}gallery/bend-homes.html`;
  page.on("request", (r) => must(r.url() === url || /^(data|blob):/.test(r.url()), `choose: asks ${r.url()}`));
  must((await page.goto(url)).ok(), `choose: no ${url}`);
  await page.waitForFunction(() => window.page, null, { timeout: 60000 });
  const count = () => page.locator("#list button").count(), title = () => page.textContent("h2");
  const all = await count();
  must(all === 20, `choose: ${all} homes`);
  must(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth && !!window.page.view()), "choose: too wide, or no picture");
  must(!/TRY/.test(await page.textContent("body")), "choose: a price nobody asked for");
  // a finger on the front of a home opens that home
  const [x, y] = await page.evaluate(() => {
    const view = window.page.view(), h = window.page.data.homes.find((h) => h.id === "L02/flat-4");
    view.from("south");
    const b = h.bodies.find((b) => b.ring.some((v, i) => i % 2 && v < 500)), n = b.ring.length / 2;
    const [px, py] = [0, 1].map((k) => b.ring.filter((_, i) => i % 2 === k).reduce((s, v) => s + v, 0) / n / 1000);
    const [u, v] = view.project([px, (b.z[0] + b.z[1]) / 2000, -py]), r = document.getElementById("view").getBoundingClientRect();
    return [u + r.left, v + r.top];
  });
  await page.touchscreen.tap(x, y);
  must((await title()) === "Home 4" && page.url().endsWith("#L02%2Fflat-4"), `choose: the picture opens ${await title()} at ${page.url()}`);
  const one = await page.textContent("#about");
  must(/132 m²/.test(one) && /21 Dec8\.1 h/.test(one) && /Free/.test(one), `choose: Home 4 says ${one}`);
  must(await page.locator("figure img").evaluate((i) => i.decode().then(() => i.naturalWidth > 0)), "choose: no plan");
  await page.tap("#back");
  // two rooms and a living room on L03, then what is not sold
  await page.locator("#ask select").nth(0).selectOption("2+1");
  must((await count()) === 1, `choose: ${await count()} homes of 2+1`);
  await page.locator("#ask select").nth(0).selectOption("");
  await page.locator("#ask select").nth(1).selectOption("L00");
  must((await count()) === 5, `choose: ${await count()} homes on L00`);
  await page.locator(".tick input").check();
  must((await count()) === 3, `choose: ${await count()} free homes on L00`);
  await page.locator('#ask input[type="range"]').fill("150");
  must((await count()) === 0 && (await page.locator("#none").isVisible()), "choose: nothing fits, and nobody says so");
  must(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "choose: wider than the screen");
  await page.close();
}

/** The documents: every link leads somewhere, nothing wider than the screen, every step of the tutorial opens. */
async function docs() {
  const page = await browser.newPage({ viewport: { width: 390, height: 780 } });
  page.on("request", (r) => must(r.url().startsWith(home) || r.url().startsWith("data:"), `docs: asks ${r.url()}`));
  const todo = [`${home}docs/`], seen = new Set(todo), steps = new Set();
  for (const url of todo) {
    const r = await page.goto(url);
    must(r.ok(), `docs: ${r.status()} ${url}`);
    must(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), `docs: wider than the screen: ${url}`);
    const { links, lost } = await page.evaluate(() => {
      const all = [...document.links];
      const lost = all.filter((a) => a.getAttribute("href").startsWith("#") && !document.getElementById(a.hash.slice(1)));
      return { links: all.map((a) => a.href), lost: lost.map((a) => a.hash) };
    });
    must(!lost.length, `docs: ${url} has no ${lost}`);
    for (const l of links) {
      if (l.startsWith(`${home}#`)) steps.add(l.slice(home.length + 1));
      const to = l.split("#")[0];
      if (to.startsWith(`${home}docs/`) && !seen.has(to)) { seen.add(to); todo.push(to); }
    }
  }
  must(todo.length > 20 && steps.size > 3, `docs: ${todo.length} pages, ${steps.size} steps`);
  await page.close();
  for (const l of process.argv.includes("--quick") ? [...steps].slice(-1) : steps) {
    const e = await visit(l, WIDE);
    must(/^\d+ elements/.test(await e.textContent("#sum")), `docs: a step says ${await e.textContent("#sum")}`);
    await e.close();
  }
}

/** Net side area of the walls W30 as the binary says, in the words of the page. */
function given_by(args, change) {
  const [command, model] = args, dir = mkdtempSync(join(tmpdir(), "bimowl-web-"));
  writeFileSync(join(dir, "main.bimowl"), (change ?? String)(readFileSync(`${model}/main.bimowl`, "utf8")));
  const out = JSON.parse(execFileSync(process.env.BIMOWL || "target/release/bimowl", [command, dir, "--json"]));
  rmSync(dir, { recursive: true });
  const v = out.rows.find((r) => r.type === "W30").q.net_side_area;
  return v.toLocaleString("en", { minimumFractionDigits: 2, maximumFractionDigits: 2 });
}

const known = JSON.parse(await readFile(`${ROOT}/examples.json`));
const all = Object.keys(known).filter((n) => known[n].entry.startsWith("examples/"));
const names = process.argv.includes("--quick") ? all.slice(0, 1) : all;
const jobs = [written, narrow, own, works, pipes, light, large, gallery, choose, docs].map((f) => [f.name, f]);
for (const name of names) {
  if (!KNOWN[name]) must(false, `${name}: no element in scripts/viewer-check.json`);
  else jobs.push([name, () => wide(name)]);
}
if (given("--only")) jobs.splice(0, Infinity, ...jobs.filter(([name]) => name === given("--only")));
must(jobs.length, `nothing to do for ${given("--only")}`);
// two pages at once, but one alone where time is measured
const work = async () => {
  for (let job; (job = jobs.shift()); ) await job[1]().catch((e) => must(false, `${job[0]}: ${e.message}`));
};
await Promise.all(given("--time") ? [work()] : [work(), work()]);
await browser.close();
server.close();
if (!bad) console.log(given("--only") ? `viewer: ${given("--only")}, ok` : `viewer: ${names.length} of ${all.length} examples, a narrow screen, files of one's own, writing, works, pipes, light, a large model, the gallery, a page of homes and the documents, ok`);
process.exit(bad ? 1 : 0);
