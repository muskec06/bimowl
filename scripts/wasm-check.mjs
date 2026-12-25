// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// Runs models through bimowl.wasm (web/bimowl.mjs, files in memory) and through the binary: exit
// code, output and every written file must be the same, byte for byte.
//   BIMOWL=target/debug/bimowl WASM=target/wasm32-wasip1/debug/bimowl.wasm \
//     node scripts/wasm-check.mjs [--time] examples/house …
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { cpus } from "node:os";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { load } from "../web/bimowl.mjs";

const list = process.argv.slice(2).filter((a) => !a.startsWith("--"));
if (list.length > 1) {
  // a process for each model, as many at a time as there are cores (4 at most)
  const said = [];
  let next = 0, failed = 0;
  const work = async () => {
    while (next < list.length) {
      const i = next++;
      const flags = process.argv.slice(2).filter((a) => a.startsWith("--"));
      const child = spawn(process.execPath, [process.argv[1], ...flags, list[i]], { stdio: ["ignore", "pipe", "inherit"] });
      let text = "";
      child.stdout.on("data", (d) => (text += d));
      if ((await new Promise((end) => child.on("close", end))) !== 0) {
        failed++;
        text ||= `error: ${list[i]}: no answer\n`;
      }
      said[i] = text;
    }
  };
  await Promise.all(Array.from({ length: Math.min(4, cpus().length) }, work));
  process.stdout.write(said.join(""));
  process.exitCode = failed ? 1 : 0;
} else {
  await compare();
}

async function compare() {
  const native = process.env.BIMOWL ?? "target/debug/bimowl";
  const wasm = readFileSync(process.env.WASM ?? "target/wasm32-wasip1/debug/bimowl.wasm");
  const bimowl = await load(wasm);
  const time = process.argv.includes("--time");
  const models = process.argv.slice(2).filter((a) => !a.startsWith("--")).map((m) => m.replace(/\/$/, ""));
  const OUT = `target/wasm-check-${process.pid}`;
  const COMMANDS = [
    ["check"],
    ["test", "--final"],
    ["test", "--final", "--json"],
    ["qto", "--json"],
    ["qto", "--by", "element"],
    ["cost", "--prices", "examples/sample.prices", "--json"],
    ["clash", "--json"],
    ["structure", "--json"],
    ["services", "--json"],
    ["show", "*", "--json"],
    ["shots"],
    ["build", "-o", `${OUT}/a.ifc`, "--glb", `${OUT}/a.glb`, "--analytical", `${OUT}/b.ifc`],
    ["draw", "--all", "-o", OUT],
    ["draw", "--all", "--dxf", "-o", OUT],
    ["draw", "--all", "--lisp", "-o", OUT],
  ];

  function under(dir) {
    return readdirSync(dir, { recursive: true }).map((f) => join(dir, f)).filter((f) => statSync(f).isFile());
  }

  const same = (a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)) === 0;
  let bad = 0;
  const wrong = (what) => {
    console.log(`error: ${what}`);
    bad++;
  };
  if (models.length === 0) wrong("no models given");
  for (const model of models) {
    const files = { "examples/sample.prices": readFileSync("examples/sample.prices") };
    for (const f of under(model)) files[f] = readFileSync(f);
    let ms = 0, compared = 0;
    for (const [command, ...rest] of COMMANDS) {
      if (command === "test" && !existsSync(join(model, "brief.req"))) continue;
      const args = [command, model, ...rest], name = args.join(" ");
      rmSync(OUT, { recursive: true, force: true });
      mkdirSync(OUT, { recursive: true });
      const there = spawnSync(native, args, { maxBuffer: 1 << 30 });
      const start = performance.now();
      const here = bimowl(args, files);
      const took = performance.now() - start;
      ms += took;
      if (time) console.log(`  ${name}: ${took.toFixed(0)} ms`);
      if (there.error) wrong(`${native}: ${there.error.message}`);
      if (here.code !== there.status) wrong(`${name}: exit ${here.code}, not ${there.status} ${here.err.slice(0, 300)}`);
      if (!same(here.out, there.stdout)) wrong(`${name}: other output`);
      if (!same(here.err, there.stderr)) wrong(`${name}: other messages on stderr`);
      const written = under(OUT);
      for (const f of new Set([...written, ...Object.keys(here.files)])) {
        const mine = here.files[f];
        if (!mine || !written.includes(f)) wrong(`${name}: ${f} written by one only`);
        else if (!same(mine, readFileSync(f))) wrong(`${name}: ${f} differs`);
        compared++;
      }
    }
    console.log(`${model}: ${COMMANDS.length} commands, ${compared} files compared, ${ms.toFixed(0)} ms in wasm`);
  }
  rmSync(OUT, { recursive: true, force: true });
  const kb = (n) => `${Math.round(n / 1000)} kB`;
  if (time) console.log(`bimowl.wasm: ${kb(wasm.length)}, ${kb(gzipSync(wasm, { level: 9 }).length)} gzipped`);
  process.exit(bad ? 1 : 0);
}
