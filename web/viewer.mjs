// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
// Shows the GLB of `bimowl build --glb` with WebGL2, without other packages. While the camera
// moves a picture is quick; when it rests, pictures with slightly other light and place are
// added up: edges get smooth, shadows soft and corners dark, as under a real sky.
//
//   const v = viewer(canvas);  v.show(bytes);  v.cut("L03");  v.select("L03/wall/1.A-B");

const FOV = 0.62; // from the bottom to the top of the picture
const RESTS = 48; // pictures added up when the camera rests
const SHADOW = 2048;
const WORKS = ["stands", "comes down", "is new"];
const PIPE = /^(pipe |radiator$|lux )/;
const HEAVY = 300000; // triangles; more than these do not all move
const SHELL = ["wall", "window", "door"]; // what one does not see through from afar
const HIDDEN = 90; // points: behind walls a large model leaves out what looks smaller, while it moves
const PLAN = 0.25; // metres to a cell of a plan
const THIN = 0.3; // of a point: what is thinner is left out while a large model moves
const CUT = 1.2; // a cut runs this far above its level, as in our plans

const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a) => {
  const l = Math.hypot(...a) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};
const times = (a, b) => {
  const out = new Float32Array(16);
  for (let c = 0; c < 4; c++) {
    for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) out[4 * c + r] += a[4 * k + r] * b[4 * c + k];
  }
  return out;
};
/** Looks from `eye` along `ahead`; `up` need not stand square on it. */
function looking(eye, ahead, up) {
  const z = ahead.map((v) => -v), x = unit(cross(up, z)), y = cross(z, x);
  const m = [x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -dot(x, eye), -dot(y, eye), -dot(z, eye), 1];
  return new Float32Array(m);
}

/** What a GLB of ours holds: levels, elements, and triangles by mesh and material. */
export function read(bytes) {
  const data = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (bytes.length < 28 || data.getUint32(0, true) !== 0x46546c67) throw new Error("not a GLB file");
  const n = data.getUint32(12, true);
  const g = JSON.parse(new TextDecoder().decode(bytes.subarray(20, 20 + n)));
  const bin = bytes.byteOffset + 28 + n;
  const values = (i, Kind, size) => {
    const a = g.accessors[i], from = (g.bufferViews[a.bufferView].byteOffset ?? 0) + (a.byteOffset ?? 0);
    // copied: the place in the file need not suit the type
    return new Kind(bytes.buffer.slice(bin + from, bin + from + a.count * size * 4));
  };
  const parts = g.meshes.map((m) =>
    m.primitives.map((p) => {
      const at = values(p.attributes.POSITION, Float32Array, 3), order = values(p.indices, Uint32Array, 1);
      return { material: p.material, corners: corners(at, order) };
    }),
  );
  const elements = [], levels = [];
  const walk = (i, level) => {
    const node = g.nodes[i];
    if (node.mesh !== undefined) {
      const t = node.translation ?? [0, 0, 0];
      // the site is its own thing, and its far land has no part in the size of the model
      elements.push({ id: node.name, level, mesh: node.mesh, at: t });
    }
    for (const c of node.children ?? []) walk(c, level);
  };
  for (const i of g.scenes[0].nodes) {
    const name = g.nodes[i].name;
    levels.push({ name, elevation: g.nodes[i].extras?.elevation ?? null, on: true });
    walk(i, levels.length - 1);
  }
  // among pipes and colours of light the building is only faint, and has no ghosts
  const piped = (g.materials ?? []).some((m) => PIPE.test(m.name));
  const materials = (g.materials ?? []).map((m) => ({
    name: m.name,
    colour: m.pbrMetallicRoughness?.baseColorFactor ?? [0.6, 0.6, 0.6, 1],
    metal: m.pbrMetallicRoughness?.metallicFactor ?? 0,
    // `build --works`: a cut through them has their colour, and what goes is a ghost of itself
    works: !piped && WORKS.includes(m.name),
    // `build --services`: seen through all that is faint
    pipe: PIPE.test(m.name),
    lux: m.name.startsWith("lux "),
  }));
  return { elements, levels, materials, parts };
}

/** Six numbers for each corner of each triangle: place and normal, smooth across flat angles. */
function corners(at, order) {
  const n = order.length, out = new Float32Array(6 * n), faces = new Float32Array(n), meet = new Map(), keys = new Array(n);
  const p = (i) => [at[3 * order[i]], at[3 * order[i] + 1], at[3 * order[i] + 2]];
  for (let i = 0; i < n; i += 3) {
    const [a, b, c] = [p(i), p(i + 1), p(i + 2)];
    faces.set(cross(add(b, a, -1), add(c, a, -1)), i);
    [a, b, c].forEach((q, k) => {
      const key = q.map((v) => Math.round(v * 2000)).join();
      keys[i + k] = key;
      if (!meet.has(key)) meet.set(key, []);
      meet.get(key).push(i);
      out.set(q, 6 * (i + k));
    });
  }
  const face = (i) => [faces[i], faces[i + 1], faces[i + 2]];
  for (let i = 0; i < n; i++) {
    const own = unit(face(i - (i % 3)));
    let sum = [0, 0, 0];
    for (const f of meet.get(keys[i])) {
      const other = face(f);
      if (dot(own, unit(other)) > 0.86) sum = add(sum, other);
    }
    out.set(unit(sum), 6 * i + 3);
  }
  return out;
}

/** Triangles that hang together one after the other, the broadest first, and the breadth down to each
 *  corner: `[breadth, corners]`. The breadth of a bar is how thick it is, that of a pane how wide. */
function broad(all) {
  const n = all.length / 18, up = Int32Array.from({ length: n }, (_, i) => i), at = new Map();
  const top = (i) => {
    while (up[i] !== i) i = up[i] = up[up[i]];
    return i;
  };
  const place = (i) => [all[i], all[i + 1], all[i + 2]];
  for (let c = 0; c < 3 * n; c++) {
    const key = place(6 * c).map((v) => Math.round(v * 2000)).join(), t = Math.floor(c / 3);
    if (at.has(key)) up[top(t)] = top(at.get(key));
    else at.set(key, t);
  }
  const bodies = new Map();
  for (let t = 0; t < n; t++) {
    const k = top(t);
    if (!bodies.has(k)) bodies.set(k, { low: [1e9, 1e9, 1e9], high: [-1e9, -1e9, -1e9], all: [] });
    const b = bodies.get(k);
    b.all.push(t);
    for (let c = 0; c < 3; c++) {
      place(18 * t + 6 * c).forEach((v, a) => {
        b.low[a] = Math.min(b.low[a], v);
        b.high[a] = Math.max(b.high[a], v);
      });
    }
  }
  const list = [...bodies.values()];
  for (const b of list) b.breadth = add(b.high, b.low, -1).sort((x, y) => x - y)[1];
  list.sort((a, b) => b.breadth - a.breadth);
  const corners = new Float32Array(all.length), steps = [];
  let to = 0;
  for (const b of list) {
    for (const t of b.all) corners.set(all.subarray(18 * t, 18 * t + 18), 18 * to++);
    steps.push([b.breadth, 3 * to]);
  }
  return { corners, steps };
}

/** Marks the elements of one level that its walls hide from everywhere outside, their `inner`, and to
 *  which side a wall, window or door is seen: `out`. */
function hide(all) {
  let [x0, z0, x1, z1] = [1e9, 1e9, -1e9, -1e9];
  for (const { box: [low, high] } of all) [x0, z0, x1, z1] = [Math.min(x0, low[0]), Math.min(z0, low[2]), Math.max(x1, high[0]), Math.max(z1, high[2])];
  const cell = Math.max(PLAN, Math.sqrt(((x1 - x0) * (z1 - z0)) / 1e5));
  const nx = Math.ceil((x1 - x0) / cell) + 3, nz = Math.ceil((z1 - z0) / cell) + 3;
  // 0 not reached, 1 a wall, 2 seen from outside; there is a free edge all round
  const plan = new Uint8Array(nx * nz);
  // stops where `f` says so
  const cells = ({ box: [low, high] }, f) => {
    const at = (v, from) => Math.floor((v - from) / cell) + 1;
    for (let j = at(low[2], z0); j <= at(high[2], z0); j++) {
      for (let i = at(low[0], x0); i <= at(high[0], x0); i++) if (f(j * nx + i)) return true;
    }
    return false;
  };
  for (const e of all) {
    const [low, high] = e.box, thick = Math.min(high[0] - low[0], high[2] - low[2]);
    // the box of a wall at an angle says little about it
    if (SHELL.includes(e.id.split("/")[1]) && thick < 1) cells(e, (c) => void (plan[c] = 1));
  }
  const todo = [0];
  plan[0] = 2;
  while (todo.length) {
    const c = todo.pop(), i = c % nx;
    for (const t of [i > 0 ? c - 1 : -1, i < nx - 1 ? c + 1 : -1, c - nx, c + nx]) {
      if (t < 0 || t >= plan.length || plan[t]) continue;
      plan[t] = 2;
      todo.push(t);
    }
  }
  for (const e of all) {
    // where outside is, as seen from it
    let n = 0, x = 0, z = 0;
    const seen = new Set();
    cells(e, (c) => {
      for (const t of [c - 1, c, c + 1, c - nx, c + nx]) {
        if (plan[t] !== 2 || seen.has(t)) continue;
        seen.add(t);
        n++;
        x += x0 + ((t % nx) - 0.5) * cell - e.middle[0];
        z += z0 + (Math.floor(t / nx) - 0.5) * cell - e.middle[2];
      }
    });
    e.inner = n === 0;
    const l = Math.hypot(x, z);
    e.out = SHELL.includes(e.id.split("/")[1]) && l > 0.1 * n ? [x / l, z / l] : null;
  }
}

const HEAD = "#version 300 es\nprecision highp float; precision highp int;\n";
const PLACE = `${HEAD}
layout(location=0) in vec3 at; layout(location=1) in vec3 normal; layout(location=2) in vec4 put;
uniform mat4 view; uniform vec2 shake; uniform vec4 spot;
out vec3 world; out vec3 side; flat out float id;
void main() {
  world = at + put.xyz; side = normal; id = put.w;
  gl_Position = view * vec4(world, 1.0);
  gl_Position.xy = (gl_Position.xy + shake * gl_Position.w) * spot.xy + spot.zw * gl_Position.w;
}`;
const CLIP = "uniform float top; in vec3 world; in vec3 side; flat in float id;\n";
const DARK = `${HEAD}${CLIP}void main() { if (world.y > top) discard; }`;
const GHOST = `${HEAD}${CLIP}uniform vec4 ink; out vec4 light; void main() { if (world.y > top) discard; light = ink; }`;
const BLUE = [0.15, 0.45, 0.95, 0.4];
const PACK = "vec3 pack(float v) { vec3 p = fract(v * vec3(1.0, 255.0, 65025.0)); return p - p.yzz * vec3(1.0/255.0, 1.0/255.0, 0.0); }\n";
const NUMBER = "vec3 number(float i) { return vec3(mod(i, 256.0), mod(floor(i / 256.0), 256.0), floor(i / 65536.0)) / 255.0; }\n";
const TOUCH = `${HEAD}${CLIP}${PACK}${NUMBER}uniform vec3 eye; uniform float far;
layout(location=0) out vec4 who; layout(location=1) out vec4 where;
void main() { if (world.y > top) discard; who = vec4(number(id), 1.0); where = vec4(pack(distance(world, eye) / far), 1.0); }`;
const SKY = `vec3 sky(vec3 d) {
  vec3 low = vec3(0.98, 1.10, 1.22), high = vec3(0.24, 0.42, 0.74);
  return d.y > 0.0 ? mix(low, high, pow(d.y, 0.55)) : mix(low, vec3(0.78, 0.80, 0.80), min(1.0, -4.0 * d.y));
}\n`;
const LIT = `${HEAD}${CLIP}${NUMBER}${SKY}
uniform vec4 colour; uniform float metal; uniform vec3 eye, sun, above; uniform bool sliced, resting, works;
uniform mat4 sunView, aboveView; uniform highp sampler2DShadow sunMap, aboveMap; uniform float texel, pixel;
uniform vec2 fog; uniform vec3 middle;
layout(location=0) out vec4 light; layout(location=1) out vec4 who; layout(location=2) out vec4 way;
float seen(highp sampler2DShadow map, mat4 view, vec3 n, vec3 to) {
  // a step off the wall, the longer the flatter the light falls on it
  vec4 p = view * vec4(world + n * texel * (1.0 + 1.5 * sqrt(1.0 - pow(max(dot(n, to), 0.0), 2.0))), 1.0);
  vec3 q = p.xyz * 0.5 + 0.5;
  if (any(lessThan(q, vec3(0.0))) || any(greaterThan(q, vec3(1.0)))) return 1.0;
  return texture(map, vec3(q.xy, q.z - 0.0002));
}
void main() {
  if (world.y > top) discard;
  vec3 n = normalize(side), look = normalize(world - eye);
  bool cap = sliced && !gl_FrontFacing;
  if (!gl_FrontFacing) n = -n;
  float far = distance(world, eye);
  float mist = smoothstep(fog.x, fog.y, distance(world.xz, middle.xz));
  float vis = max(dot(n, sun), 0.0);
  if (vis > 0.0) vis *= seen(sunMap, sunView, n, sun);
  // under an even sky; resting pictures ask one place of it after the other
  float open = 0.5 + 0.5 * n.y;
  float amb = open;
  if (resting) {
    amb = 2.0 * max(dot(n, above), 0.0);
    if (amb > 0.0) amb *= seen(aboveMap, aboveView, n, above);
    // light also comes back from what stands there
    amb = mix(amb, open, 0.25);
  }
  vec3 all = vec3(1.0, 0.93, 0.82) * vis * 1.45 + vec3(0.62, 0.70, 0.80) * amb * 0.72 + vec3(0.24, 0.22, 0.19) * (1.0 - open);
  vec3 c = colour.rgb * all;
  float a = 1.0;
  if (metal > 0.5) c = mix(c, colour.rgb * sky(reflect(look, n)), 0.45);
  if (works) a = colour.a;
  // a colour that stands for a number has no light on it
  if (metal < -0.5) c = colour.rgb;
  else if (colour.a < 0.99) {
    if (cap) discard;
    float edge = 0.06 + 0.94 * pow(1.0 - abs(dot(n, look)), 5.0);
    c = mix(colour.rgb * 0.35 * (0.4 + vis), sky(reflect(look, n)), 0.35 + 0.65 * edge);
    a = clamp(0.42 + edge, 0.0, 1.0);
  }
  if (cap) { c = works ? colour.rgb * 0.8 : vec3(0.045, 0.05, 0.06); a = works ? 1.0 : a; n = vec3(0.0, 1.0, 0.0); }
  light = vec4(sqrt(clamp(c * 0.62, 0.0, 1.0)), a);
  who = vec4(number(id), 1.0 - mist);
  // lines get weaker where a pixel is wide: far away there are too many
  way = vec4(n * 0.5 + 0.5, clamp(0.09 / (far * pixel), 0.12, 1.0));
  // blended by its own alpha: what goes has lines of its own, not half of those behind it
  if (works && colour.a < 0.99) way.a = 1.0;
}`;
const FLAT = `${HEAD}out vec2 uv; void main() { uv = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0; gl_Position = vec4(uv * 2.0 - 1.0, 0.0, 1.0); }`;
const JOIN = `${HEAD}${SKY}${NUMBER}in vec2 uv; uniform sampler2D light, who, way; uniform vec3 ahead, right, up; uniform float chosen, reach; uniform bool plain;
out vec4 colour;
vec3 tone(vec3 c) { return 1.0 - exp(-1.35 * c); }
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy), end = textureSize(who, 0) - 1; int step = int(reach);
  vec4 me = texelFetch(who, p, 0), at = texelFetch(way, p, 0);
  vec2 s = uv * 2.0 - 1.0;
  vec3 back = sky(normalize(ahead + right * s.x + up * s.y));
  // what goes stands before the sky too, which is not in the picture yet
  vec4 l = texelFetch(light, p, 0);
  vec3 c = l.rgb + sqrt(clamp(back * 0.62, 0.0, 1.0)) * (1.0 - l.a); c = c * c / 0.62;
  float line = 0.0, ring = 0.0;
  bool mine = chosen > 0.0 && distance(me.rgb, number(chosen)) < 0.001;
  for (int i = 0; i < 4; i++) {
    ivec2 q = clamp(p + step * (i == 0 ? ivec2(1, 0) : i == 1 ? ivec2(0, 1) : i == 2 ? ivec2(-1, 0) : ivec2(0, -1)), ivec2(0), end);
    vec4 o = texelFetch(who, q, 0);
    bool yours = chosen > 0.0 && distance(o.rgb, number(chosen)) < 0.001;
    if (mine != yours) ring = 1.0;
    if (i > 1) continue;
    vec4 w = texelFetch(way, q, 0);
    if (distance(o.rgb, me.rgb) > 0.001) line = max(line, 0.62);
    else if (dot(w.rgb * 2.0 - 1.0, at.rgb * 2.0 - 1.0) < 0.85) line = max(line, 0.45);
  }
  if (me.a > 0.0) c *= 1.0 - line * at.a * me.a;
  if (mine) c = mix(c, vec3(0.05, 0.32, 0.95), 0.45);
  c = tone(mix(back, c, me.a));
  if (ring > 0.0) c = vec3(0.02, 0.20, 0.85);
  colour = vec4(plain ? pow(c, vec3(1.0 / 2.2)) : c, 1.0);
}`;
const GIVE = `${HEAD}in vec2 uv; uniform sampler2D sum; uniform float count; out vec4 colour;
void main() { colour = vec4(pow(texelFetch(sum, ivec2(gl_FragCoord.xy), 0).rgb / count, vec3(1.0 / 2.2)), 1.0); }`;

/** A number from 0 to 1 that fills the range evenly (van der Corput). */
function spread(i, base) {
  let out = 0, f = 1;
  for (; i > 0; i = Math.floor(i / base)) out += (f /= base) * (i % base);
  return out;
}

/** `onpick(id | null, [x, y, z] | null)` when somebody clicks, with the place; `onlost()` when the graphics card gives up. */
export function viewer(canvas, { onpick = () => {}, onlost = () => {} } = {}) {
  const gl = canvas.getContext("webgl2", { antialias: false, alpha: false, powerPreference: "high-performance" });
  if (!gl) throw new Error("this browser has no WebGL2");
  const sums = gl.getExtension("EXT_color_buffer_float") || gl.getExtension("EXT_color_buffer_half_float");

  function program(vertex, fragment) {
    const made = gl.createProgram();
    for (const [kind, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
      const s = gl.createShader(kind);
      gl.shaderSource(s, source);
      gl.compileShader(s);
      gl.attachShader(made, s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS) && !gl.isContextLost()) throw new Error(gl.getShaderInfoLog(s));
    }
    gl.linkProgram(made);
    if (!gl.getProgramParameter(made, gl.LINK_STATUS) && !gl.isContextLost()) throw new Error(gl.getProgramInfoLog(made));
    const at = {};
    for (let i = gl.getProgramParameter(made, gl.ACTIVE_UNIFORMS) - 1; i >= 0; i--) {
      const { name, type } = gl.getActiveUniform(made, i), place = gl.getUniformLocation(made, name);
      at[name] = (v) => {
        if (type === gl.FLOAT) gl.uniform1f(place, v);
        else if (type === gl.FLOAT_VEC2) gl.uniform2fv(place, v);
        else if (type === gl.FLOAT_VEC3) gl.uniform3fv(place, v);
        else if (type === gl.FLOAT_VEC4) gl.uniform4fv(place, v);
        else if (type === gl.FLOAT_MAT4) gl.uniformMatrix4fv(place, false, v);
        else gl.uniform1i(place, v);
      };
    }
    // values of the shaders that some program does without
    const set = (values) => {
      gl.useProgram(made);
      for (const [name, v] of Object.entries(values)) at[name]?.(v);
    };
    return { set };
  }
  const dark = program(PLACE, DARK), lit = program(PLACE, LIT), touch = program(PLACE, TOUCH), ghost = program(PLACE, GHOST);
  const join = program(FLAT, JOIN), give = program(FLAT, GIVE);

  function picture(w, h, inner, from, type) {
    const t = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, inner, w, h, 0, from, type, null);
    for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.NEAREST);
    for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE);
    return t;
  }
  function target(colours, depth) {
    const f = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, f);
    colours.forEach((t, i) => gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, t, 0));
    if (depth) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, depth, 0);
    gl.drawBuffers(colours.length ? colours.map((_, i) => gl.COLOR_ATTACHMENT0 + i) : [gl.NONE]);
    return f;
  }
  const colours = (w, h) => picture(w, h, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE);
  const depths = (w, h) => picture(w, h, gl.DEPTH_COMPONENT24, gl.DEPTH_COMPONENT, gl.UNSIGNED_INT);
  function shadow() {
    const map = depths(SHADOW, SHADOW);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
    for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.LINEAR);
    return { map, to: target([], map) };
  }
  const sunMap = shadow(), aboveMap = shadow();
  const point = { to: target([colours(1, 1), colours(1, 1)], depths(1, 1)) };
  const empty = gl.createVertexArray();

  let sized = null; // the pictures as large as the canvas
  function size(w, h) {
    if (sized?.w === w && sized.h === h) return;
    if (sized) {
      sized.all.forEach((t) => gl.deleteTexture(t));
      gl.deleteFramebuffer(sized.to);
      gl.deleteFramebuffer(sized.sum);
    }
    const all = [colours(w, h), colours(w, h), colours(w, h), depths(w, h)];
    const to = target(all.slice(0, 3), all[3]);
    let sum = null;
    if (sums) {
      all.push(picture(w, h, gl.RGBA16F, gl.RGBA, gl.HALF_FLOAT));
      sum = target([all[4]]);
    }
    sized = { w, h, all, to, sum };
  }

  let model = null, draws = [], bounds = null, heavy = false, open = new Set();
  let chosen = 0, top = 1e9, level = null;
  let marks = [], over = true;
  let wanted_too = () => true; // which elements are shown, besides their levels
  let buried = false; // the cut runs below the ground, which would hide it
  const camera = { yaw: 0.7, pitch: 0.42, away: 50, target: [0, 0, 0] };
  let rest = 0, wanted = false, last = 0, slow = 0, coarse = false, sunFresh = false;

  /** Every mesh and material once, with the places where it stands. */
  function upload() {
    for (const d of draws) {
      gl.deleteVertexArray(d.array);
      gl.deleteBuffer(d.corners);
      gl.deleteBuffer(d.places);
    }
    draws = [];
    const by = model.parts.map(() => []);
    model.elements.forEach((e, i) => by[e.mesh].push([e, i + 1]));
    const triangles = model.elements.reduce((n, e) => n + model.parts[e.mesh].reduce((m, p) => m + p.corners.length / 18, 0), 0);
    heavy = triangles > HEAVY;
    if (heavy) {
      const by = model.levels.map(() => []);
      for (const e of model.elements) if (e.box) by[e.level].push(e);
      by.filter((all) => all.length).forEach(hide);
    }
    const one = (own, material, all, site) => {
      // a large model can leave out what is too thin to see while it moves
      const { corners: part, steps } = heavy && !site ? broad(own) : { corners: own, steps: null };
      const array = gl.createVertexArray(), corners = gl.createBuffer(), places = gl.createBuffer();
      gl.bindVertexArray(array);
      gl.bindBuffer(gl.ARRAY_BUFFER, corners);
      gl.bufferData(gl.ARRAY_BUFFER, part, gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 24, 0);
      gl.enableVertexAttribArray(1);
      gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 24, 12);
      gl.bindBuffer(gl.ARRAY_BUFFER, places);
      gl.enableVertexAttribArray(2);
      gl.vertexAttribPointer(2, 4, gl.FLOAT, false, 0, 0);
      gl.vertexAttribDivisor(2, 1);
      draws.push({ array, corners, places, material, all, site, size: part.length / 6, steps, now: 0, count: 0, full: null, few: null });
    };
    model.parts.forEach((parts, m) => {
      const site = ([e]) => model.levels[e.level].name === "site";
      for (const p of parts) {
        for (const w of [true, false]) {
          const all = by[m].filter((e) => site(e) === w);
          if (all.length) one(p.corners, model.materials[p.material], all, w);
        }
      }
    });
    if (!model.levels.some((l) => l.name === "site")) {
      // something to stand on, which takes the shadow and is no thing
      const [r, y] = [bounds.size * 6, bounds.low[1] - 0.02], [x, , z] = bounds.middle;
      const quad = [[-r, -r], [-r, r], [r, r], [-r, -r], [r, r], [r, -r]].flatMap(([a, b]) => [x + a, y, z + b, 0, 1, 0]);
      const plain = { name: "", colour: [0.78, 0.78, 0.76, 1], metal: 0 };
      one(new Float32Array(quad), plain, [[{ level: -1, at: [0, 0, 0] }, 0]], true);
    }
    // what lets light through comes last
    draws.sort((a, b) => b.material.colour[3] - a.material.colour[3]);
    shown();
  }

  function shown() {
    for (const d of draws) {
      const on = d.all.filter(([e]) => e.level < 0 || (model.levels[e.level].on && wanted_too(e.id) && !(!d.site && e.box[0][1] > top)));
      d.full = new Float32Array(on.flatMap(([e, id]) => [...e.at, id]));
      d.on = on.map(([e]) => e);
      whole(d);
    }
    // where one looks into a storey: at the cut, and where the one above is hidden
    const by = model.levels.map((l, i) => [l, i]).filter(([l]) => l.elevation !== null).sort((a, b) => a[0].elevation - b[0].elevation);
    open = new Set(by.filter(([l], k) => l.name === level || (by[k + 1] && !by[k + 1][0].on)).map(([, i]) => i));
    fresh();
  }

  /** All that is shown, to its last corner. */
  function whole(d) {
    gl.bindBuffer(gl.ARRAY_BUFFER, d.places);
    gl.bufferData(gl.ARRAY_BUFFER, d.full, gl.STATIC_DRAW);
    d.count = d.full.length / 4;
    d.now = d.size;
    d.lean = false;
  }
  const all_of_it = () => draws.forEach((d) => d.lean && whole(d));

  /** Only what makes a difference to a picture: seen by `s` with `scale` points to a metre at a metre, or
   *  by a lamp, which is as near to everything. Without `inner` what stands inside may go too. */
  function lean(s, scale, inner) {
    for (const d of draws) {
      if (d.site) continue;
      d.few ??= new Float32Array(d.full.length);
      if (d.few.length < d.full.length) d.few = new Float32Array(d.full.length);
      let n = 0, near = 1e9;
      d.on.forEach((e, i) => {
        const x = e.middle[0], y = e.middle[1], z = e.middle[2], r = e.reach;
        let far = 1;
        if (s) {
          const a = x - s.eye[0], b = y - s.eye[1], c = z - s.eye[2];
          const ahead = a * s.ahead[0] + b * s.ahead[1] + c * s.ahead[2];
          if (ahead < -r) return;
          const side = Math.abs(a * s.right[0] + b * s.right[1] + c * s.right[2]), over = Math.abs(a * s.up[0] + b * s.up[1] + c * s.up[2]);
          // the edges of the picture, a little wide
          if (side > s.tan * s.wide * ahead + 2 * r + 0.5 || over > s.tan * ahead + 1.5 * r + 0.5) return;
          far = Math.max(0.1, Math.hypot(a, b, c) - r);
        }
        const size = (2 * r * scale) / far;
        // the back of the far side is seen only through the building
        const hidden = () => e.inner || (e.out && (s.eye[0] - x) * e.out[0] + (s.eye[2] - z) * e.out[1] < -0.1 * far);
        if (size < 1 || (!inner && size < HIDDEN && !open.has(e.level) && hidden())) return;
        near = Math.min(near, far);
        for (let k = 0; k < 4; k++) d.few[4 * n + k] = d.full[4 * i + k];
        n++;
      });
      d.count = n;
      d.now = 0;
      if (n) {
        const least = (THIN * near) / scale;
        for (const [breadth, to] of d.steps) if (breadth >= least) d.now = to;
        gl.bindBuffer(gl.ARRAY_BUFFER, d.places);
        gl.bufferData(gl.ARRAY_BUFFER, d.few.subarray(0, 4 * n), gl.STREAM_DRAW);
      }
      d.lean = true;
    }
  }

  /** The box of the building; of the site only if there is nothing else. */
  function measure() {
    const boxes = model.parts.map((parts) => {
      const low = [1e9, 1e9, 1e9], high = [-1e9, -1e9, -1e9];
      for (const { corners: c } of parts) {
        for (let i = 0; i < c.length; i += 6) {
          for (let k = 0; k < 3; k++) {
            low[k] = Math.min(low[k], c[i + k]);
            high[k] = Math.max(high[k], c[i + k]);
          }
        }
      }
      return [low, high];
    });
    const own = model.elements.filter((e) => model.levels[e.level].name !== "site");
    const low = [1e9, 1e9, 1e9], high = [-1e9, -1e9, -1e9];
    for (const e of own.length ? own : model.elements) {
      e.box = boxes[e.mesh].map((q) => add(q, e.at));
      e.middle = add(e.box[0], e.box[1]).map((v) => v / 2);
      e.reach = Math.hypot(...add(e.box[1], e.box[0], -1)) / 2;
      for (let k = 0; k < 3; k++) {
        low[k] = Math.min(low[k], e.box[0][k]);
        high[k] = Math.max(high[k], e.box[1][k]);
      }
    }
    if (!model.elements.length) return { low: [0, 0, 0], high: [1, 1, 1], middle: [0, 0, 0], size: 1 };
    const middle = add(low, high).map((v) => v / 2);
    return { low, high, middle, size: Math.hypot(...add(high, low, -1)) / 2 };
  }

  const direction = () => {
    const { yaw, pitch } = camera;
    return [-Math.sin(yaw) * Math.cos(pitch), -Math.sin(pitch), -Math.cos(yaw) * Math.cos(pitch)];
  };
  function sight() {
    const ahead = direction(), eye = add(camera.target, ahead, -camera.away);
    const near = Math.max(0.05, camera.away * 0.01), far = camera.away + bounds.size * 14 + 100;
    const f = 1 / Math.tan(FOV / 2), wide = canvas.width / canvas.height;
    const view = looking(eye, ahead, [0, 1, 0]);
    const lens = [f / wide, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) / (near - far), -1, 0, 0, (2 * far * near) / (near - far), 0];
    const right = unit(cross(ahead, [0, 1, 0])), up = cross(right, ahead);
    return { ahead, eye, far, wide, right, up, tan: Math.tan(FOV / 2), view: times(new Float32Array(lens), view) };
  }

  /** From `to` onto the building, square and without perspective. */
  function lamp(to) {
    const r = bounds.size * 1.25, reach = bounds.size * 6;
    const view = looking(add(bounds.middle, to, reach / 2), to.map((v) => -v), Math.abs(to[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0]);
    const lens = [1 / r, 0, 0, 0, 0, 1 / r, 0, 0, 0, 0, -2 / reach, 0, 0, 0, -1, 1];
    return times(new Float32Array(lens), view);
  }
  function cast(into, view) {
    if (heavy) lean(null, SHADOW / (2.5 * bounds.size), true);
    gl.bindFramebuffer(gl.FRAMEBUFFER, into.to);
    gl.viewport(0, 0, SHADOW, SHADOW);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    dark.set({ view, shake: [0, 0], spot: [1, 1, 0, 0] });
    for (const d of draws) if (d.material.colour[3] >= 0.99) paint(d, dark);
  }
  const paint = (d, program) => {
    if (!d.count || !d.now || (d.site && buried)) return;
    program.set(d.site ? { top: 1e9, sliced: false } : { top, sliced: level !== null });
    // a column flush with its wall: of two faces in one place always the same one is seen
    if (d.lean && level === null) gl.enable(gl.CULL_FACE);
    gl.enable(gl.POLYGON_OFFSET_FILL);
    gl.polygonOffset(0, 2 * Math.max(0, model.materials.indexOf(d.material)));
    gl.bindVertexArray(d.array);
    gl.drawArraysInstanced(gl.TRIANGLES, 0, d.now, d.count);
    gl.disable(gl.POLYGON_OFFSET_FILL);
    gl.disable(gl.CULL_FACE);
  };
  const ghost_of = (d) => d.material.works === true && d.material.colour[3] < 0.99;
  const bind = (all) =>
    all.forEach((t, i) => {
      gl.activeTexture(gl.TEXTURE0 + i);
      gl.bindTexture(gl.TEXTURE_2D, t);
    });

  const SUN = unit([-0.55, 0.78, 0.62]);
  let sunView = null;

  function draw(now) {
    wanted = false;
    if (!model || gl.isContextLost()) return;
    const moving = rest === 0;
    // how long pictures take while they follow each other; a slow machine moves a coarse one
    if (moving && now - last < 1000) {
      slow = slow ? slow * 0.8 + (now - last) * 0.2 : now - last;
      if (slow > 45) coarse = true;
    }
    last = now;
    const fine = Math.min(devicePixelRatio || 1, 2) * (coarse && moving ? 0.5 : 1);
    const w = Math.max(1, Math.round(canvas.clientWidth * fine)), h = Math.max(1, Math.round(canvas.clientHeight * fine));
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }
    size(w, h);
    const s = sight();
    // a rested picture: another part of the pixel, of the sun and of the sky each time
    const resting = rest > 0, i = rest;
    const shake = resting ? [(spread(i, 2) - 0.5) * (2 / w), (spread(i, 3) - 0.5) * (2 / h)] : [0, 0];
    const soft = resting ? [spread(i, 5) - 0.5, spread(i, 7) - 0.5, spread(i, 11) - 0.5] : [0, 0, 0];
    const sun = unit(add(SUN, soft, 0.035));
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    if (resting || !sunFresh) {
      sunView = lamp(sun);
      cast(sunMap, sunView);
      sunFresh = !resting;
    }
    let above = [0, 1, 0], aboveView = sunView;
    if (resting) {
      const y = 0.02 + 0.98 * spread(i, 2), a = 2 * Math.PI * spread(i, 3), r = Math.sqrt(1 - y * y);
      above = [r * Math.cos(a), y, r * Math.sin(a)];
      aboveView = lamp(above);
      cast(aboveMap, aboveView);
    }
    if (heavy && moving) lean(s, h / (2 * s.tan), false);
    else all_of_it();
    gl.bindFramebuffer(gl.FRAMEBUFFER, sized.to);
    gl.drawBuffers([0, 1, 2].map((k) => gl.COLOR_ATTACHMENT0 + k));
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    bind([sunMap.map, aboveMap.map]);
    lit.set({
      view: s.view, shake, spot: [1, 1, 0, 0], resting, eye: s.eye, sun, above,
      sunView, aboveView, sunMap: 0, aboveMap: 1, texel: (2.5 * bounds.size) / SHADOW, pixel: (2 * Math.tan(FOV / 2)) / h,
      fog: [bounds.size * 2.2, bounds.size * 6], middle: bounds.middle,
    });
    let clear = false, skins = false;
    for (const d of draws) {
      if (d.material.pipe) continue;
      if (d.material.colour[3] < 0.99 && !clear) {
        // glass lets what is behind it keep its lines
        clear = true;
        gl.enable(gl.BLEND);
        gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
        gl.depthMask(false);
      }
      if (ghost_of(d) && !skins) {
        // only the nearest skin of all that goes: no walls behind walls
        skins = true;
        gl.colorMask(false, false, false, false);
        gl.depthMask(true);
        lit.set({ colour: d.material.colour, works: true });
        for (const o of draws) if (ghost_of(o)) paint(o, lit);
        gl.colorMask(true, true, true, true);
        gl.depthMask(false);
      }
      if (clear) gl.drawBuffers([gl.COLOR_ATTACHMENT0, ...[1, 2].map((k) => (ghost_of(d) ? gl.COLOR_ATTACHMENT0 + k : gl.NONE))]);
      gl.depthFunc(ghost_of(d) ? gl.LEQUAL : gl.LESS);
      lit.set({ colour: d.material.colour, metal: d.material.metal, works: d.material.works === true });
      paint(d, lit);
    }
    gl.depthFunc(gl.LESS);
    const pipes = draws.filter((d) => d.material.pipe);
    if (pipes.length) {
      // over all else, and without lines around them, which are as wide as a pipe
      gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.NONE, gl.NONE]);
      gl.disable(gl.BLEND);
      gl.depthMask(true);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      for (const d of pipes) {
        lit.set({ colour: d.material.colour, metal: d.material.lux ? -1 : 0, works: false });
        paint(d, lit);
      }
    }
    gl.disable(gl.DEPTH_TEST);
    if (marks.length) marked(s.view, shake);
    if (chosen) through(s.view, shake);
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    gl.bindVertexArray(empty);
    const add_up = resting && sized.sum;
    gl.bindFramebuffer(gl.FRAMEBUFFER, add_up ? sized.sum : null);
    if (add_up && i === 1) gl.clear(gl.COLOR_BUFFER_BIT);
    if (add_up) {
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
    }
    bind(sized.all.slice(0, 3));
    const t = Math.tan(FOV / 2);
    join.set({
      light: 0, who: 1, way: 2, ahead: s.ahead, right: s.right.map((v) => v * t * s.wide), up: s.up.map((v) => v * t),
      chosen, reach: Math.max(1, Math.round(fine * 0.75)), plain: !add_up,
    });
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.disable(gl.BLEND);
    if (add_up) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      bind([sized.all[4]]);
      give.set({ sum: 0, count: i });
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    rest++;
    // a machine that is slow at one picture makes fewer
    if (sized.sum && rest <= (coarse ? RESTS / 1.5 : RESTS)) ask();
    else if (coarse && rest === 1) ask();
    else settled.splice(0).forEach((f) => f());
  }
  const settled = [];
  const ask = () => {
    if (!wanted) requestAnimationFrame(draw);
    wanted = true;
  };
  const again = () => {
    rest = 0;
    ask();
  };
  const fresh = () => {
    sunFresh = false;
    again();
  };

  /** Bodies that are not of the model, one skin of them over the picture. */
  function marked(view, shake) {
    gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.NONE, gl.NONE]);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    if (over) gl.clear(gl.DEPTH_BUFFER_BIT);
    for (const m of marks) {
      ghost.set({ view, shake, spot: [1, 1, 0, 0], top, ink: m.colour });
      gl.bindVertexArray(m.array);
      gl.vertexAttrib4f(2, 0, 0, 0, 0);
      gl.drawArrays(gl.TRIANGLES, 0, m.size);
    }
    gl.disable(gl.DEPTH_TEST);
  }

  /** The chosen element once more, seen through everything. */
  function through(view, shake) {
    const e = model.elements[chosen - 1];
    if (!model.levels[e.level].on || !wanted_too(e.id)) return;
    gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.NONE, gl.NONE]);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.enable(gl.CULL_FACE);
    ghost.set({ view, shake, spot: [1, 1, 0, 0], top, ink: BLUE });
    for (const d of draws) {
      if (!d.all.some(([other]) => other === e)) continue;
      gl.bindVertexArray(d.array);
      gl.disableVertexAttribArray(2);
      gl.vertexAttrib4f(2, ...e.at, chosen);
      gl.drawArrays(gl.TRIANGLES, 0, d.size);
      gl.enableVertexAttribArray(2);
    }
    gl.disable(gl.CULL_FACE);
  }

  /** What is at a point of the canvas: its id, or null, and where it was hit. */
  function hit(x, y) {
    if (!model) return { id: null, at: null };
    all_of_it();
    const s = sight(), w = canvas.clientWidth, h = canvas.clientHeight;
    gl.bindFramebuffer(gl.FRAMEBUFFER, point.to);
    gl.viewport(0, 0, 1, 1);
    gl.clearColor(0, 0, 0, 0);
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    // the one point blown up to the whole of a picture of one pixel
    const a = (2 * x) / w - 1, b = 1 - (2 * y) / h;
    touch.set({ view: s.view, shake: [0, 0], spot: [w, h, -a * w, -b * h], eye: s.eye, far: s.far });
    draws.forEach((d) => d.material.pipe || paint(d, touch));
    if (draws.some((d) => d.material.pipe && d.now)) {
      gl.clear(gl.DEPTH_BUFFER_BIT);
      draws.forEach((d) => d.material.pipe && paint(d, touch));
    }
    const read = (k) => {
      const out = new Uint8Array(4);
      gl.readBuffer(gl.COLOR_ATTACHMENT0 + k);
      gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, out);
      return out;
    };
    const who = read(0), where = read(1);
    if (!who[3]) return { id: null, at: null };
    const n = who[0] + 256 * who[1] + 65536 * who[2];
    const far = ((where[0] + where[1] / 255 + where[2] / 65025) / 255) * s.far, t = Math.tan(FOV / 2);
    const way = unit(add(add(s.ahead, s.right, a * t * s.wide), s.up, b * t));
    return { id: model.elements[n - 1]?.id ?? null, at: add(s.eye, way, far) };
  }

  function fit(box = null) {
    const { middle, size: r } = box ?? bounds;
    const f = Math.min(1, canvas.clientWidth / Math.max(1, canvas.clientHeight));
    camera.target = [...middle];
    // round the corners of the box there is air enough
    camera.away = (r * 0.92) / Math.sin(FOV / 2) / Math.max(f, 0.35);
    again();
  }

  // ---- hands ----
  const fingers = new Map();
  let far = 0, twice = 0;
  const slide = (dx, dy) => {
    const s = sight(), k = (2 * camera.away * Math.tan(FOV / 2)) / canvas.clientHeight;
    camera.target = add(add(camera.target, s.right, -dx * k), s.up, dy * k);
  };
  const nearer = (k, x, y) => {
    // what is under the hand stays there
    const away = Math.min(bounds.size * 12, Math.max(0.5, camera.away * k)), s = sight(), t = Math.tan(FOV / 2);
    const a = (2 * x) / canvas.clientWidth - 1, b = 1 - (2 * y) / canvas.clientHeight, d = camera.away - away;
    camera.target = add(add(camera.target, s.right, a * t * s.wide * d), s.up, b * t * d);
    camera.away = away;
  };
  const place = (e) => {
    const r = canvas.getBoundingClientRect();
    return [e.clientX - r.left, e.clientY - r.top];
  };
  const hands = {
    pointerdown(e) {
      canvas.setPointerCapture(e.pointerId);
      const [x, y] = place(e);
      if (!fingers.size) far = 0;
      else far = 1e9; // two fingers pick nothing
      fingers.set(e.pointerId, { x, y, slides: e.button === 1 || e.button === 2 || e.shiftKey });
    },
    pointermove(e) {
      const f = fingers.get(e.pointerId);
      if (!f || !model) return;
      const [x, y] = place(e), dx = x - f.x, dy = y - f.y;
      far += Math.hypot(dx, dy);
      if (far < 4) return;
      const other = [...fingers].find(([id]) => id !== e.pointerId)?.[1];
      if (other) {
        const before = Math.hypot(f.x - other.x, f.y - other.y), after = Math.hypot(x - other.x, y - other.y);
        slide(dx / 2, dy / 2);
        if (before > 10 && after > 10) nearer(before / after, (x + other.x) / 2, (y + other.y) / 2);
      } else if (f.slides) slide(dx, dy);
      else {
        camera.yaw -= dx * 0.006;
        camera.pitch = Math.min(1.55, Math.max(-0.3, camera.pitch + dy * 0.006));
      }
      Object.assign(f, { x, y });
      again();
    },
    pointerup(e) {
      const f = fingers.get(e.pointerId);
      fingers.delete(e.pointerId);
      if (!f || far >= 4 || e.button > 0) return;
      const { id, at } = hit(f.x, f.y);
      // a second click soon after turns the model round that point
      if (e.timeStamp - twice < 350 && at) {
        camera.away = Math.max(1, camera.away * 0.6);
        camera.target = at;
      }
      twice = e.timeStamp;
      api.select(id);
      onpick(id, at);
    },
    pointercancel: (e) => fingers.delete(e.pointerId),
    contextmenu: (e) => e.preventDefault(),
    wheel(e) {
      e.preventDefault();
      if (!model) return;
      const step = e.deltaY * (e.deltaMode === 1 ? 30 : 1);
      nearer(Math.exp(Math.max(-0.5, Math.min(0.5, step * 0.0014))), ...place(e));
      again();
    },
  };
  for (const [name, f] of Object.entries(hands)) canvas.addEventListener(name, f, { passive: false });
  canvas.addEventListener("webglcontextlost", (e) => {
    e.preventDefault();
    onlost();
  });
  new ResizeObserver(again).observe(canvas);

  const api = {
    /** Shows a GLB. With `keep` the camera, hidden levels, the cut and the choice stay. */
    show(bytes, keep = false) {
      const before = keep && model;
      const hidden = before ? new Set(model.levels.filter((l) => !l.on).map((l) => l.name)) : new Set();
      const name = before && chosen ? model.elements[chosen - 1].id : null;
      model = read(bytes);
      for (const l of model.levels) l.on = !hidden.has(l.name);
      bounds = measure();
      slow = 0;
      coarse = false;
      upload();
      api.select(name);
      api.cut(before ? level : null);
      if (!before) {
        Object.assign(camera, { yaw: 0.7, pitch: 0.42 });
        fit();
      }
      return model.levels;
    },
    get levels() {
      return model?.levels ?? [];
    },
    /** Triangles in the last picture. */
    get drawn() {
      return draws.reduce((n, d) => n + (d.now * d.count) / 3, 0);
    },
    /** Whether it has colours of light. */
    get lit() {
      return model?.materials.some((m) => m.lux) ?? false;
    },
    get ids() {
      return model?.elements.map((e) => e.id) ?? [];
    },
    /** A level (or `site`) seen or not. */
    level(name, on) {
      const l = model.levels.find((v) => v.name === name);
      if (l) l.on = on;
      shown();
    },
    /** Shows only the elements whose id is `wanted`, till this is asked again. */
    only(wanted = () => true) {
      wanted_too = wanted;
      if (model) shown();
    },
    /** Takes away what is above `name` and a man's height; null for the whole. */
    cut(name) {
      const l = model?.levels.find((v) => v.name === name && v.elevation !== null);
      level = l ? name : null;
      top = l ? l.elevation + CUT : 1e9;
      buried = l !== undefined && l.elevation < -1;
      if (model) shown();
      return level;
    },
    select(id) {
      chosen = id === null ? 0 : (model?.elements.findIndex((e) => e.id === id) ?? -1) + 1;
      again();
      return chosen > 0;
    },
    /** Bodies to show in a colour, `{ at: [x, y, z, …] corners of triangles in metres, colour: [r, g, b, a] }`;
     *  seen through the building, or only where nothing stands before them. */
    mark(list, through = true) {
      for (const m of marks) {
        gl.deleteVertexArray(m.array);
        gl.deleteBuffer(m.buffer);
      }
      over = through;
      marks = list.map(({ at, colour }) => {
        const array = gl.createVertexArray(), buffer = gl.createBuffer();
        gl.bindVertexArray(array);
        gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
        gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(at), gl.STATIC_DRAW);
        gl.enableVertexAttribArray(0);
        gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 12, 0);
        return { array, buffer, colour, size: at.length / 3 };
      });
      again();
    },
    /** From one of `iso`, `top`, `south`, `east`, `north`, `west`, all of it. */
    from(where) {
      const at = { iso: [0.7, 0.42], top: [0, 1.55], south: [0, 0.05], east: [Math.PI / 2, 0.05], north: [Math.PI, 0.05], west: [-Math.PI / 2, 0.05] };
      [camera.yaw, camera.pitch] = at[where] ?? at.iso;
      fit();
    },
    fit: () => fit(),
    hit,
    /** Turns by some radians, as a hand does. */
    turn(yaw, pitch = 0) {
      camera.yaw += yaw;
      camera.pitch += pitch;
      again();
    },
    /** Where a point of the model is on the canvas. */
    project(at) {
      const v = sight().view, p = [0, 1, 3].map((r) => v[r] * at[0] + v[4 + r] * at[1] + v[8 + r] * at[2] + v[12 + r]);
      return [((p[0] / p[2] + 1) / 2) * canvas.clientWidth, ((1 - p[1] / p[2]) / 2) * canvas.clientHeight];
    },
    box: (id) => model?.elements.find((e) => e.id === id)?.box ?? null,
    /** When the picture has come to rest. */
    settled: () => new Promise((done) => (settled.push(done), ask())),
    get machine() {
      const names = gl.getExtension("WEBGL_debug_renderer_info");
      return gl.getParameter(names ? names.UNMASKED_RENDERER_WEBGL : gl.RENDERER);
    },
    finish: () => gl.finish(),
  };
  return api;
}
