// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// Opens every example of target/site (scripts/site.sh) in a browser, clicks a known element and
// finds its id, type and source line; cuts, hides, taps on a narrow screen. Nothing may be asked
// of another server.
//   NODE_PATH=<where playwright or playwright-core is> node scripts/viewer-check.mjs [--quick] [--time] [--shots <dir>]
// --quick: one example instead of all
// BROWSER_CHANNEL=chrome takes the installed Chrome instead of playwright's own browser.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { cpus } from "node:os";

const need = createRequire(import.meta.url);
let playwright;
try {
  playwright = need("playwright");
} catch {
  playwright = need("playwright-core");
}
const ROOT = "target/site";
const TYPES = { html: "text/html", mjs: "text/javascript", wasm: "application/wasm", json: "application/json" };
// something in an outer wall, the side it is seen from, its type and source line
const KNOWN = JSON.parse(await readFile(new URL("viewer-check.json", import.meta.url)));
const given = (name) => (process.argv.includes(name) ? (process.argv[process.argv.indexOf(name) + 1] ?? true) : null);
const shots = given("--shots");

const server = createServer(async (ask, answer) => {
  const path = decodeURIComponent(new URL(ask.url, "http://x").pathname);
  try {
    const body = await readFile(ROOT + (path === "/" ? "/index.html" : path));
    answer.writeHead(200, { "content-type": TYPES[path.split(".").pop()] ?? (path === "/" ? "text/html" : "text/plain") });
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

async function visit(hash, options) {
  const page = await browser.newPage(options);
  page.on("pageerror", (e) => must(false, `${hash}: ${e.message}`));
  page.on("request", (r) => must(r.url().startsWith(home) || /^(data|blob):/.test(r.url()), `${hash}: asks ${r.url()}`));
  page.on("response", (r) => must(r.ok(), `${hash}: ${r.status()} ${r.url()}`));
  await page.goto(`${home}#${hash}`);
  await page.evaluate(() => window.ready);
  must(!(await page.locator("#said").isVisible()), `${hash}: says ${await page.textContent("#said")}`);
  return page;
}
/** Turns to a side and gives the place on the screen of the middle of an element. */
const place = (page, side, id) =>
  page.evaluate(([side, id]) => {
    const { view } = window.bimowl;
    view.from(side);
    const [a, b] = view.box(id);
    return view.project(a.map((v, k) => (v + b[k]) / 2));
  }, [side, id]);
const shot = async (page, name) => {
  if (!shots) return;
  await page.evaluate(() => window.bimowl.view.settled());
  await page.screenshot({ path: `${shots}/${name}.png` });
};

async function wide(name) {
  const { id, side, type, line } = KNOWN[name];
  const page = await visit(`model=${name}`, { viewport: shots ? { width: 1280, height: 800 } : { width: 900, height: 560 } });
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
  const other = await page.evaluate(([x, y]) => window.bimowl.view.hit(x, y).id, [x, y]);
  must(!other?.startsWith(`${level}/`), `${name}: hidden ${level} still gives ${other}`);
  await page.getByRole("checkbox", { name: `Show ${level}`, exact: true }).check();

  // from above a cut shows that level or what lies below it, and never what is above
  await page.getByRole("button", { name: level }).click();
  const seen = await page.evaluate(() => {
    const { view } = window.bimowl;
    view.from("top");
    const all = new Set();
    for (let i = 1; i < 12; i++) for (let k = 1; k < 12; k++) all.add(view.hit((innerWidth * i) / 12, (innerHeight * k) / 12).id);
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
  await page.close();
}

/** Files of one's own: a model that is wrong says where, and the last picture stays. */
async function own() {
  const page = await visit("model=house", { viewport: { width: 1000, height: 700 } });
  const text = String(await readFile("examples/house/main.bimowl"));
  const give = (t) => page.setInputFiles("#files", { name: "mine.bimowl", mimeType: "text/plain", buffer: Buffer.from(t) });
  await give(text.replace(/^grid x/m, "gridd x"));
  await page.locator("#said.wrong").waitFor({ timeout: 20000 });
  must(/mine\.bimowl:\d+:\d+ error/.test(await page.textContent("#said")), `own: ${await page.textContent("#said")}`);
  must((await page.textContent("#name")) === "house", "own: the last good model is gone");
  await give(text);
  await page.waitForFunction(() => document.getElementById("name").textContent === "mine.bimowl", null, { timeout: 20000 }).catch(() => must(false, "own: a good file does not open"));
  await page.close();
}

const all = Object.keys(JSON.parse(await readFile(`${ROOT}/examples.json`)));
const names = process.argv.includes("--quick") ? all.slice(0, 1) : all;
for (const name of names) {
  if (!KNOWN[name]) must(false, `${name}: no element in scripts/viewer-check.json`);
  else await wide(name).catch((e) => must(false, `${name}: ${e.message}`));
}
for (const f of [narrow, own]) await f().catch((e) => must(false, `${f.name}: ${e.message}`));
await browser.close();
server.close();
if (!bad) console.log(`viewer: ${names.length} of ${all.length} examples, a narrow screen and files of one's own, ok`);
process.exit(bad ? 1 : 0);
