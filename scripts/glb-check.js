// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// The GLB of every given model passes the Khronos glTF validator (Apache-2.0, D-062), and read
// back it has the counts and volumes of `bimowl qto` in a tree of levels and kinds, with texture
// coordinates in metres.
// Usage: node scripts/glb-check.js <model>...  (NODE_PATH: where gltf-validator is installed)
"use strict";
const { execFileSync } = require("child_process");
const fs = require("fs");
const os = require("os");
const path = require("path");
const validator = require("gltf-validator");

const bimowl = process.env.BIMOWL || "target/release/bimowl";
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "bimowl-glb-"));

async function issues(bytes) {
  try {
    return (await validator.validateBytes(new Uint8Array(bytes))).issues;
  } catch (e) {
    return { numErrors: 1, numWarnings: 0, messages: [{ code: String(e), pointer: "" }] };
  }
}

/// What a renderer would find that is not what the model says.
function readBack(bytes, model) {
  const length = bytes.readUInt32LE(12);
  const gltf = JSON.parse(bytes.toString("utf8", 20, 20 + length));
  const bin = bytes.subarray(28 + length);
  const said = [];
  const read = (i) => {
    const a = gltf.accessors[i];
    const v = gltf.bufferViews[a.bufferView];
    const wide = { SCALAR: 1, VEC2: 2, VEC3: 3 }[a.type];
    const at = (v.byteOffset || 0) + (a.byteOffset || 0);
    const one = (k) => (a.componentType === 5125 ? bin.readUInt32LE(at + 4 * k) : bin.readFloatLE(at + 4 * k));
    const all = Array.from({ length: a.count * wide }, (_, k) => one(k));
    return Array.from({ length: a.count }, (_, k) => all.slice(k * wide, (k + 1) * wide));
  };
  const minus = (a, b) => a.map((x, k) => x - b[k]);
  const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const dot = (a, b) => a.reduce((s, x, k) => s + x * b[k], 0);
  let stretched = 0;
  const volumes = gltf.meshes.map((m) => {
    let sum = 0;
    for (const p of m.primitives) {
      const [pos, uv] = [read(p.attributes.POSITION), read(p.attributes.TEXCOORD_0)];
      const idx = read(p.indices).flat();
      for (let i = 0; i < idx.length; i += 3) {
        const [a, b, c] = [idx[i], idx[i + 1], idx[i + 2]];
        const n = cross(minus(pos[b], pos[a]), minus(pos[c], pos[a]));
        sum += dot(pos[a], cross(pos[b], pos[c])) / 6;
        const [s, t] = [minus(uv[b], uv[a]), minus(uv[c], uv[a])];
        const [face, image] = [Math.hypot(...n) / 2, Math.abs(s[0] * t[1] - s[1] * t[0]) / 2];
        // an image keeps its size on level and upright faces; on others it is seen from above or
        // from the front, or lies on it in its own size (round runs)
        const off = (want) => Math.abs(image - want) > 1e-3 * face + 1e-4;
        if (off(Math.abs(n[1]) / 2) && off(Math.hypot(n[0], n[2]) / 2) && off(face)) stretched += 1;
      }
    }
    return sum;
  });
  if (stretched) said.push(`${stretched} triangles with a stretched image`);
  const names = gltf.nodes.map((n) => n.name);
  if (new Set(names).size < names.length) said.push("names are there twice");
  // curtain walls and panes are frames and thin glass here, one block in the quantities
  const clear = (m) => m.primitives.some((p) => gltf.materials[p.material].alphaMode === "BLEND");
  if (gltf.materials.some((m) => !m.name)) said.push("a material without a name");
  const have = new Map();
  for (const level of gltf.scenes[0].nodes.map((i) => gltf.nodes[i])) {
    if (level.name === "site") continue;
    for (const group of level.children.map((i) => gltf.nodes[i])) {
      if (!group.name.startsWith(`${level.name}/`)) said.push(`${group.name} is in ${level.name}`);
      for (const e of group.children.map((i) => gltf.nodes[i])) {
        if (!e.name.startsWith(`${group.name}/`)) said.push(`${e.name} is in ${group.name}`);
        have.set(e.name, clear(gltf.meshes[e.mesh]) ? null : volumes[e.mesh]);
      }
    }
  }
  const args = ["qto", model, "--by", "element", "--json"];
  const rows = JSON.parse(execFileSync(bimowl, args, { maxBuffer: 1 << 28 })).rows;
  for (const { id, type, q } of rows) {
    if (["space", "opening", "parking", "cable"].includes(id.split("/")[1])) continue;
    // pipes and ducts that nobody wrote lie in the floor or under the slab: they are in the IFC and the plan (D-225);
    // cables have metres and no body (D-245)
    if (/^(heating|cold|hot|waste|extract|floor)-\d|^(extract)-/.test(type ?? "")) continue;
    // the lamp of a pendant or a floor lamp is that piece; one without a type has no body
    if (id.split("/")[1] === "lamp" && !have.has(id)) {
      const piece = id.replace("/lamp/", "/piece/").replace(/\.light$/, "");
      if (have.has(piece)) continue;
    }
    // a curtain wall without a clear pane, such as a parapet of spandrels
    if (q.glass_area !== undefined) continue;
    const v = have.get(id);
    if (v === undefined) said.push(`${id} is missing`);
    // a round column has 24 sides here
    else if (v !== null && q.volume && Math.abs(v - q.volume) > (id.includes("/column/") ? 0.012 : 0.002) * q.volume + 1e-3)
      said.push(`${id}: ${v.toFixed(3)} m3, qto ${q.volume}`);
  }
  return said;
}

(async () => {
  const models = process.argv.slice(2);
  let bad = models.length === 0 ? 1 : 0;
  for (const model of models) {
    const glb = path.join(tmp, "model.glb");
    execFileSync(bimowl, ["build", model, "-o", path.join(tmp, "model.ifc"), "--glb", glb]);
    const bytes = fs.readFileSync(glb);
    const found = await issues(bytes);
    const wrong = found.numErrors + found.numWarnings;
    console.log(`${model}: ${wrong ? `${found.numErrors} errors, ${found.numWarnings} warnings` : "ok"}`);
    for (const m of wrong ? found.messages.slice(0, 5) : []) console.log(`  error ${m.code} ${m.pointer}`);
    // the same file with vertices read at the wrong distance must not pass
    const broken = Buffer.from(bytes);
    const at = broken.indexOf('"byteStride":12');
    if (at >= 0) broken.write('"byteStride":16', at);
    const caught = at >= 0 && (await issues(broken)).numErrors > 0;
    if (!caught) console.log("  error the validator accepts a broken file");
    const said = readBack(bytes, model);
    for (const s of said.slice(0, 5)) console.log(`  error ${s}`);
    if (wrong || !caught || said.length) bad = 1;
    // works and their pipes are views of their own
    const main = fs.statSync(model).isDirectory() ? path.join(model, "main.bimowl") : model;
    if (!/^works\s*(#.*)?$/m.test(fs.readFileSync(main, "utf8"))) continue;
    for (const more of [["--works"], ["--works", "--services"]]) {
      execFileSync(bimowl, ["build", model, "--no-ifc", "--glb", glb, ...more]);
      const of = await issues(fs.readFileSync(glb));
      if (!(of.numErrors + of.numWarnings)) continue;
      console.log(`  error ${more.join(" ")}: ${of.messages[0]?.code} ${of.messages[0]?.pointer}`);
      bad = 1;
    }
  }
  fs.rmSync(tmp, { recursive: true });
  process.exit(bad);
})();
