// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// The bimowl command line in a web page or in node: bimowl.wasm (target wasm32-wasip1) with its
// files in memory. Nothing is sent anywhere. In a page use it from a worker: a run blocks.
//
//   const bimowl = await load(fetch("bimowl.wasm"));
//   const { code, out, files } = bimowl(["build", "main.bimowl", "--glb", "a.glb"], { "main.bimowl": text });

/** Compiles the program once. `source`: bytes, a Response, or a promise of either. */
export async function load(source) {
  source = await source;
  const bytes = source instanceof Response ? await source.arrayBuffer() : source;
  const module = await WebAssembly.compile(bytes);
  return (args, files = {}) => run(module, args, files);
}

const OK = 0, BADF = 8, EXIST = 20, INVAL = 28, ISDIR = 31, NOENT = 44, NOTDIR = 54, NOTEMPTY = 55;
const SCREEN = 2, FOLDER = 3, FILE = 4;
const CREATE = 1, DIRECTORY = 2, EXCLUSIVE = 4, TRUNCATE = 8, APPEND = 1;
const utf8 = new TextEncoder(), text = new TextDecoder();

class Exit extends Error {
  constructor(code) {
    super(`exit ${code}`);
    this.code = code;
  }
}

/** What is written to a file or to the screen, piece by piece. */
class Bytes {
  constructor(start = new Uint8Array(0)) {
    this.all = start;
    this.size = start.length;
    this.given = true;
  }

  write(at, piece) {
    const end = at + piece.length;
    if (this.given || end > this.all.length) {
      // never into what the caller gave
      const more = new Uint8Array(Math.max(end, 2 * this.size, 1024));
      more.set(this.all.subarray(0, this.size));
      this.all = more;
      this.given = false;
    }
    this.all.set(piece, at);
    this.size = Math.max(this.size, end);
  }

  bytes() {
    return this.all.subarray(0, this.size);
  }
}

/** `a/./b/../c` as `a/c`; null outside the root. */
function clean(path) {
  const parts = [];
  for (const p of path.split("/")) {
    if (p === "" || p === ".") continue;
    if (p !== "..") parts.push(p);
    else if (parts.pop() === undefined) return null;
  }
  return parts.join("/");
}

/** One command. `files`: path → text or bytes. Gives the exit code, both outputs as text, and
 *  the files the command wrote, path → bytes. */
function run(module, args, given) {
  const files = new Map(), folders = new Set([""]);
  const parents = (path) => {
    for (let i = path.indexOf("/"); i > 0; i = path.indexOf("/", i + 1)) folders.add(path.slice(0, i));
  };
  for (const [name, content] of Object.entries(given)) {
    const path = clean(name);
    if (!path) throw new Error(`not a file name: ${name}`);
    files.set(path, new Bytes(typeof content === "string" ? utf8.encode(content) : content));
    parents(path);
  }
  const written = new Set();
  const out = new Bytes(), err = new Bytes();
  // open files: 0 to 2 are the screen, 3 is the folder all paths start from
  const open = [{ screen: new Bytes() }, { screen: out }, { screen: err }, { folder: "" }];
  let memory, view, bytes;
  const look = () => {
    // memory that grew has a new buffer
    if (view?.buffer !== memory.buffer) {
      view = new DataView(memory.buffer);
      bytes = new Uint8Array(memory.buffer);
    }
  };
  const u32 = (at, v) => view.setUint32(at, v, true);
  const u64 = (at, v) => view.setBigUint64(at, BigInt(v), true);
  const path = (fd, at, length) => {
    const base = open[fd]?.folder;
    if (base === undefined) return null;
    return clean(`${base}/${text.decode(bytes.slice(at, at + length))}`);
  };
  const strings = (all, table, buffer) => {
    for (const s of all) {
      u32(table, buffer);
      bytes.set(s, buffer);
      table += 4;
      buffer += s.length;
    }
    return OK;
  };
  const pieces = function* (at, count) {
    for (let i = 0; i < count; i++) {
      const from = view.getUint32(at + 8 * i, true);
      yield bytes.subarray(from, from + view.getUint32(at + 8 * i + 4, true));
    }
  };
  const stat = (at, type, size) => {
    bytes.fill(0, at, at + 64);
    view.setUint8(at + 16, type);
    u64(at + 24, 1);
    u64(at + 32, size);
    return OK;
  };
  const words = ["bimowl", ...args].map((a) => utf8.encode(`${a}\0`));

  const wasi = {
    args_sizes_get: (count, size) => {
      u32(count, words.length);
      u32(size, words.reduce((n, w) => n + w.length, 0));
      return OK;
    },
    args_get: (table, buffer) => strings(words, table, buffer),
    environ_sizes_get: (count, size) => {
      u32(count, 0);
      u32(size, 0);
      return OK;
    },
    environ_get: () => OK,
    random_get: (at, length) => {
      // getRandomValues gives at most 65536 bytes at once
      for (let i = 0; i < length; i += 65536) {
        crypto.getRandomValues(bytes.subarray(at + i, at + Math.min(length, i + 65536)));
      }
      return OK;
    },
    clock_time_get: (id, _, at) => {
      u64(at, Math.round((id === 0 ? Date.now() : performance.now()) * 1e6));
      return OK;
    },
    proc_exit: (code) => {
      throw new Exit(code);
    },
    fd_close: (fd) => {
      if (!open[fd]) return BADF;
      open[fd] = undefined;
      return OK;
    },
    fd_prestat_get: (fd, at) => {
      if (fd !== 3) return BADF;
      u32(at, 0);
      u32(at + 4, 1);
      return OK;
    },
    fd_prestat_dir_name: (fd, at) => {
      if (fd !== 3) return BADF;
      bytes[at] = 0x2e; // "."
      return OK;
    },
    fd_fdstat_get: (fd, at) => {
      const f = open[fd];
      if (!f) return BADF;
      bytes.fill(0, at, at + 24);
      view.setUint8(at, f.screen ? SCREEN : f.file ? FILE : FOLDER);
      view.setUint16(at + 2, f.append ? APPEND : 0, true);
      u64(at + 8, 0xffffffffffffffffn);
      u64(at + 16, 0xffffffffffffffffn);
      return OK;
    },
    fd_filestat_get: (fd, at) => {
      const f = open[fd];
      if (!f) return BADF;
      return f.file ? stat(at, FILE, f.file.size) : stat(at, f.screen ? SCREEN : FOLDER, 0);
    },
    fd_read: (fd, at, count, done) => {
      const f = open[fd];
      const from = f?.file ?? f?.screen;
      if (!from) return f ? ISDIR : BADF;
      let n = 0;
      for (const piece of pieces(at, count)) {
        const next = from.bytes().subarray(f.at ?? 0, (f.at ?? 0) + piece.length);
        piece.set(next);
        f.at = (f.at ?? 0) + next.length;
        n += next.length;
      }
      u32(done, n);
      return OK;
    },
    fd_write: (fd, at, count, done) => {
      const f = open[fd];
      const to = f?.file ?? f?.screen;
      if (!to) return f ? ISDIR : BADF;
      let n = 0;
      for (const piece of pieces(at, count)) {
        const start = f.screen || f.append ? to.size : f.at;
        to.write(start, piece);
        f.at = start + piece.length;
        n += piece.length;
      }
      if (f.path !== undefined) written.add(f.path);
      u32(done, n);
      return OK;
    },
    fd_readdir: (fd, at, length, cookie, used) => {
      const base = open[fd]?.folder;
      if (base === undefined) return open[fd] ? NOTDIR : BADF;
      const start = base === "" ? "" : `${base}/`;
      const inside = (p) => p !== "" && p.startsWith(start) && !p.slice(start.length).includes("/");
      const names = [...folders].filter(inside).map((p) => [p, FOLDER]);
      names.push(...[...files.keys()].filter(inside).map((p) => [p, FILE]));
      names.sort(([a], [b]) => (a < b ? -1 : 1));
      let n = 0;
      for (let i = Number(cookie); i < names.length && n < length; i++) {
        const name = utf8.encode(names[i][0].slice(start.length));
        const entry = new Uint8Array(24 + name.length), v = new DataView(entry.buffer);
        v.setBigUint64(0, BigInt(i + 1), true);
        v.setUint32(16, name.length, true);
        v.setUint8(20, names[i][1]);
        entry.set(name, 24);
        // an entry cut off at the end is asked for again
        const part = entry.subarray(0, length - n);
        bytes.set(part, at + n);
        n += part.length;
      }
      u32(used, n);
      return OK;
    },
    path_filestat_get: (fd, _, at, length, to) => {
      const p = path(fd, at, length);
      if (files.has(p)) return stat(to, FILE, files.get(p).size);
      return folders.has(p) ? stat(to, FOLDER, 0) : NOENT;
    },
    path_open: (fd, _, at, length, how, _rights, _inherited, flags, to) => {
      const p = path(fd, at, length);
      if (p === null) return NOENT;
      const f = { append: (flags & APPEND) !== 0 };
      if (folders.has(p)) {
        if (how & (CREATE | TRUNCATE)) return ISDIR;
        f.folder = p;
      } else {
        if (how & DIRECTORY) return files.has(p) ? NOTDIR : NOENT;
        const there = files.has(p);
        if (there && how & CREATE && how & EXCLUSIVE) return EXIST;
        if (!there && !(how & CREATE)) return NOENT;
        if (!folders.has(p.split("/").slice(0, -1).join("/"))) return NOENT;
        if (!there || how & TRUNCATE) {
          files.set(p, new Bytes());
          written.add(p);
        }
        Object.assign(f, { file: files.get(p), path: p, at: 0 });
      }
      u32(to, open.push(f) - 1);
      return OK;
    },
    path_create_directory: (fd, at, length) => {
      const p = path(fd, at, length);
      if (p === null) return NOENT;
      if (folders.has(p) || files.has(p)) return EXIST;
      if (!folders.has(p.split("/").slice(0, -1).join("/"))) return NOENT;
      folders.add(p);
      return OK;
    },
    path_unlink_file: (fd, at, length) => {
      const p = path(fd, at, length);
      written.delete(p);
      return files.delete(p) ? OK : NOENT;
    },
    path_remove_directory: (fd, at, length) => {
      const p = path(fd, at, length);
      if (!p || !folders.has(p)) return NOENT;
      if ([...files.keys(), ...folders].some((q) => q.startsWith(`${p}/`))) return NOTEMPTY;
      folders.delete(p);
      return OK;
    },
    // there are no links here
    path_readlink: () => INVAL,
  };
  const calls = Object.fromEntries(
    Object.entries(wasi).map(([name, f]) => [name, (...a) => (look(), f(...a))]),
  );
  const program = new WebAssembly.Instance(module, { wasi_snapshot_preview1: calls });
  memory = program.exports.memory;
  let code = 0;
  try {
    program.exports._start();
  } catch (e) {
    if (e instanceof Exit) code = e.code;
    else if (e instanceof WebAssembly.RuntimeError || e instanceof RangeError) {
      // a panic ends here too; what it said is in `err`
      code = 134;
      err.write(err.size, utf8.encode(`${e.message}\n`));
    } else throw e;
  }
  return {
    code,
    out: text.decode(out.bytes()),
    err: text.decode(err.bytes()),
    files: Object.fromEntries([...written].map((p) => [p, files.get(p).bytes()])),
  };
}
