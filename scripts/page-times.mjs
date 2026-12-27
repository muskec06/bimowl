// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// How long the web page takes with a large model: to open it, to answer an edit, to turn it, on a
// wide screen and on one as wide as a phone. One line for each. Needs target/site (scripts/site.sh).
//   NODE_PATH=<where playwright is> node scripts/page-times.mjs [model folder] [--web <folder>] [--wasm <file>]
// --web and --wasm take the place of what is in target/site: an older page or compiler beside it.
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
const TYPES = { html: "text/html", mjs: "text/javascript", wasm: "application/wasm", json: "application/json" };
const given = (name) => (process.argv.includes(name) ? process.argv[process.argv.indexOf(name) + 1] : null);
const model = process.argv[2]?.startsWith("--") ? null : process.argv[2];
const folder = model ?? "tests/fixtures/flats-40";
const main = `${folder}/main.bimowl`;

const server = createServer(async (ask, answer) => {
  const path = decodeURIComponent(new URL(ask.url, "http://x").pathname).replace(/^\/$/, "/index.html").slice(1);
  const places = [
    ...(path === "examples.json" ? [] : [`target/site/${path}`]),
    ...(path.startsWith(folder) ? [path] : []),
  ];
  if (given("--web")) places.unshift(`${given("--web")}/${path}`);
  if (given("--wasm") && path === "bimowl.wasm") places.unshift(given("--wasm"));
  answer.setHeader("content-type", TYPES[path.split(".").pop()] ?? "text/plain");
  if (path === "examples.json") return answer.end(JSON.stringify({ large: { entry: folder, files: [main] } }));
  for (const p of places) {
    const body = await readFile(p).catch(() => null);
    if (body) return answer.end(body);
  }
  answer.writeHead(404).end();
}).listen(0);
await new Promise((done) => server.once("listening", done));
const home = `http://localhost:${server.address().port}/`;
const browser = await playwright.chromium.launch({
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});

async function times(name, options) {
  const page = await browser.newPage(options);
  page.on("pageerror", (e) => console.log(`error: ${name}: ${e.message}`));
  // every command that is asked, and when its answer comes
  await page.addInitScript(() => {
    window.asked = [];
    const { postMessage } = Worker.prototype;
    Worker.prototype.postMessage = function (data) {
      const one = { args: data.args.join(" "), from: performance.now() };
      window.asked.push(one);
      this.addEventListener("message", function answer({ data: back }) {
        if (back.n !== data.n) return;
        one.to = performance.now();
        const glb = Object.entries(back.files ?? {}).find(([k]) => k.endsWith(".glb"));
        if (glb) window.glb = glb[1];
        this.removeEventListener("message", answer);
      });
      postMessage.call(this, data);
    };
  });
  await page.goto(`${home}#model=large`);
  await page.waitForFunction(() => window.bimowl?.view.ids.length, null, { polling: 20, timeout: 60000 });
  const got = await page.evaluate(async () => {
    const { view } = window.bimowl;
    const frame = () => new Promise(requestAnimationFrame);
    await frame();
    await frame();
    view.finish();
    const opened = performance.now();
    const quiet = async () => {
      while (window.asked.some((a) => !a.to)) await new Promise((r) => setTimeout(r, 20));
    };
    await quiet();
    const warned = Math.max(...window.asked.map((a) => a.to));
    await window.ready;
    const size = window.glb.length;
    const start = performance.now();
    view.show(window.glb, true);
    const shown = performance.now() - start;
    // moving about, whole and cut; the first pictures find out how quick the machine is
    const turn = async () => {
      for (let i = 0; i < 12; i++) (view.turn(0.05), await frame(), view.finish());
      const from = performance.now();
      for (let i = 0; i < 20; i++) (view.turn(0.05), await frame(), view.finish());
      return (performance.now() - from) / 20;
    };
    view.from("iso");
    const whole = await turn();
    view.cut("L20");
    const cut = await turn();
    view.cut(null);
    // an edit, as typing does it
    const code = document.getElementById("code"), n = window.asked.length;
    const at = code.value.lastIndexOf("3100");
    code.setRangeText("3110", at, at + 4);
    code.dispatchEvent(new Event("input"));
    while (window.asked.length < n + 2 || window.asked.slice(n).some((a) => !a.to)) await new Promise((r) => setTimeout(r, 10));
    const edit = window.asked.slice(n).map((a) => [a.args, a.to - a.from, a.to - window.asked[n].from]);
    return { opened, warned, shown, whole, cut, edit, size, heap: performance.memory?.usedJSHeapSize ?? 0, machine: view.machine };
  });
  await page.close();
  const s = (v) => `${(v / 1000).toFixed(2)} s`;
  console.log(
    `${name}: first picture ${s(got.opened)}, warnings ${s(got.warned)}; GLB ${(got.size / 1e6).toFixed(1)} MB taken up in ${s(got.shown)}, ` +
      `memory of the page ${(got.heap / 1e6).toFixed(0)} MB; a picture while turning ${got.whole.toFixed(0)} ms, cut ${got.cut.toFixed(0)} ms`,
  );
  console.log(`${name}: after an edit: ${got.edit.map(([a, ms, all]) => `${a.split(" ")[0]} ${s(ms)} (at ${s(all)})`).join(", ")}`);
  return got.machine;
}
await times("screen", { viewport: { width: 1200, height: 760 } });
const machine = await times("phone", { viewport: { width: 390, height: 780 }, hasTouch: true });
console.log(`${folder}; ${machine}; ${cpus()[0].model}, ${cpus().length} cores`);
await browser.close();
server.close();
