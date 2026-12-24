// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// Runs bimowl off the page, so that the page stays quick: { n, args, files } → { n, code, … }.
import { load } from "./bimowl.mjs";

const bimowl = load(fetch(new URL("bimowl.wasm", import.meta.url)));

onmessage = async ({ data: { n, args, files } }) => {
  try {
    postMessage({ n, ...(await bimowl).call(null, args, files) });
  } catch (e) {
    postMessage({ n, code: 134, out: "", err: String(e?.message ?? e), files: {} });
  }
};
