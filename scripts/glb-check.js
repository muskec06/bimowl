// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// The GLB of every given model passes the Khronos glTF validator (Apache-2.0, D-062).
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
    if (wrong || !caught) bad = 1;
  }
  fs.rmSync(tmp, { recursive: true });
  process.exit(bad);
})();
