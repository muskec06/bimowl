// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// Several files as one: a ZIP to download, and a model as a piece of a web address.

const TABLE = Uint32Array.from({ length: 256 }, (_, n) => {
  for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1;
  return n;
});
const crc = (b) => ~b.reduce((c, v) => TABLE[(c ^ v) & 255] ^ (c >>> 8), -1) >>> 0;

/** `files`: name → bytes. Stored as they are, all dated 1980-01-01: same files, same ZIP. */
export function zip(files) {
  const parts = [], list = [];
  let at = 0;
  for (const [name, bytes] of Object.entries(files)) {
    const n = new TextEncoder().encode(name);
    // version 2.0, names in UTF-8, stored
    const fields = [20, 0x800, 0, 0, 0x21];
    const head = new DataView(new ArrayBuffer(30)), entry = new DataView(new ArrayBuffer(46));
    head.setUint32(0, 0x04034b50, true);
    entry.setUint32(0, 0x02014b50, true);
    entry.setUint16(4, 20, true);
    for (const [v, o] of [[head, 4], [entry, 6]]) {
      fields.forEach((f, i) => v.setUint16(o + 2 * i, f, true));
      [crc(bytes), bytes.length, bytes.length].forEach((f, i) => v.setUint32(o + 10 + 4 * i, f, true));
      v.setUint16(o + 22, n.length, true);
    }
    entry.setUint32(42, at, true);
    parts.push(head, n, bytes);
    list.push(entry, n);
    at += 30 + n.length + bytes.length;
  }
  const size = list.reduce((s, v) => s + v.byteLength, 0), count = list.length / 2;
  const end = new DataView(new ArrayBuffer(22));
  end.setUint32(0, 0x06054b50, true);
  end.setUint16(8, count, true);
  end.setUint16(10, count, true);
  end.setUint32(12, size, true);
  end.setUint32(16, at, true);
  return new Blob([...parts, ...list, end], { type: "application/zip" });
}

const MOST = 2e6; // characters of a model in a link; more is no model but a trick

/** A value as letters that an address may hold. */
export async function fold(value) {
  const body = new Blob([JSON.stringify(value)]).stream().pipeThrough(new CompressionStream("deflate-raw"));
  const bytes = new Uint8Array(await new Response(body).arrayBuffer());
  let s = "";
  for (const b of bytes) s += String.fromCharCode(b);
  return btoa(s).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
}

export async function unfold(letters) {
  const bytes = Uint8Array.from(atob(letters.replaceAll("-", "+").replaceAll("_", "/")), (c) => c.charCodeAt(0));
  const from = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("deflate-raw")).pipeThrough(new TextDecoderStream()).getReader();
  let text = "";
  for (;;) {
    const { done, value } = await from.read();
    if (done) return JSON.parse(text);
    text += value;
    if (text.length > MOST) {
      from.cancel();
      throw new Error("the model in this link is too large");
    }
  }
}
