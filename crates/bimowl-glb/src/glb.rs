// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! glTF 2.0 binary (`.glb`) writer: a node per level, in it one per kind, in it one per element
//! (node name = element ID), so that a renderer can pick a storey or all its windows at once. One
//! mesh per different shape (equal elements share it), one material per material word, metres,
//! Y up. Normals are left out, so viewers use flat shading (glTF 2.0 §3.7.2.1). Texture
//! coordinates are metres on the face, upright on sides, so that an image keeps its size.

use super::Shape;
use bimowl_core::math::Exact;
use bimowl_core::model::{Finish, Mm, Point2, Project};
use bimowl_geom::Geometry;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

/// Without the sign of a zero: which of 0 and -0 is the less differs from machine to machine.
fn bytes(v: f32) -> [u8; 4] {
    (v + 0.0).to_le_bytes()
}

/// Ear-clipping triangulation of a counter-clockwise polygon with counter-clockwise holes.
/// Returns triangles as point triples (counter-clockwise).
pub fn triangulate(outer: &[Point2], holes: &[Vec<Point2>]) -> Vec<[Point2; 3]> {
    let mut poly: Vec<Point2> = outer.to_vec();
    let mut hs: Vec<Vec<Point2>> = holes.iter().filter(|h| h.len() >= 3).cloned().collect();
    let maxx = |h: &Vec<Point2>| h.iter().map(|p| p.x).fold(f64::MIN, f64::max);
    hs.sort_by(|a, b| maxx(b).total_cmp(&maxx(a)));
    for (k, h) in hs.iter().enumerate() {
        let mut h = h.clone();
        h.reverse(); // holes run clockwise inside the outer ring
        let mi = (0..h.len())
            .max_by(|&i, &j| h[i].x.total_cmp(&h[j].x))
            .unwrap_or(0);
        let m = h[mi];
        let blocked = |a: Point2, b: Point2, poly: &[Point2]| {
            let edges = |ring: &[Point2]| {
                (0..ring.len())
                    .map(move |i| (ring[i], ring[(i + 1) % ring.len()]))
                    .collect::<Vec<_>>()
            };
            let mut all = edges(poly);
            for other in &hs[k + 1..] {
                all.extend(edges(other));
            }
            all.extend(edges(&h));
            all.iter().any(|&(c, d)| crosses(a, b, c, d))
        };
        let vi = (0..poly.len())
            .filter(|&i| !blocked(m, poly[i], &poly))
            .min_by(|&i, &j| dist2(m, poly[i]).total_cmp(&dist2(m, poly[j])))
            .unwrap_or(0);
        let mut next = poly[..=vi].to_vec();
        next.extend((0..=h.len()).map(|s| h[(mi + s) % h.len()]));
        next.push(poly[vi]);
        next.extend_from_slice(&poly[vi + 1..]);
        poly = next;
    }
    ear_clip(poly)
}

fn dist2(a: Point2, b: Point2) -> f64 {
    (a.x - b.x).powi(2) + (a.y - b.y).powi(2)
}

fn cross(o: Point2, a: Point2, b: Point2) -> f64 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

/// Proper intersection of segments ab and cd (shared end points do not count).
fn crosses(a: Point2, b: Point2, c: Point2, d: Point2) -> bool {
    let same = |p: Point2, q: Point2| dist2(p, q) < 1e-12;
    if same(a, c) || same(a, d) || same(b, c) || same(b, d) {
        return false;
    }
    let (d1, d2) = (cross(c, d, a), cross(c, d, b));
    let (d3, d4) = (cross(a, b, c), cross(a, b, d));
    (d1 > 0.0) != (d2 > 0.0)
        && (d3 > 0.0) != (d4 > 0.0)
        && d1 != 0.0
        && d2 != 0.0
        && d3 != 0.0
        && d4 != 0.0
}

fn ear_clip(mut v: Vec<Point2>) -> Vec<[Point2; 3]> {
    let mut out = Vec::new();
    let mut guard = 0;
    while v.len() > 3 && guard < 100_000 {
        guard += 1;
        let n = v.len();
        let mut clipped = false;
        for i in 0..n {
            let (a, b, c) = (v[(i + n - 1) % n], v[i], v[(i + 1) % n]);
            if cross(a, b, c) <= 1e-9 {
                continue;
            }
            let inside = v.iter().any(|&p| {
                let same = |q: Point2| dist2(p, q) < 1e-12;
                !same(a)
                    && !same(b)
                    && !same(c)
                    && cross(a, b, p) >= 0.0
                    && cross(b, c, p) >= 0.0
                    && cross(c, a, p) >= 0.0
            });
            if !inside {
                out.push([a, b, c]);
                v.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            // degenerate input: fan the rest rather than loop forever
            for i in 1..v.len() - 1 {
                out.push([v[0], v[i], v[i + 1]]);
            }
            return out;
        }
    }
    if v.len() == 3 {
        out.push([v[0], v[1], v[2]]);
    }
    out
}

/// glTF position of a model point: millimetres → metres, z up → y up.
fn gl(p: Point2, z: f64) -> [f32; 3] {
    let r = |v: f64| ((v * 1e3).round() / 1e6) as f32;
    [r(p.x), r(z), r(-p.y)]
}

/// Texture coordinates in metres; glTF counts the second one downwards.
fn metres(u: f64, v: f64) -> [f32; 2] {
    let r = |v: f64| ((v * 1e3).round() / 1e6) as f32;
    [r(u), r(-v)]
}

/// Nodes as a tree: groups by name, in the order in which they appear.
#[derive(Default)]
struct Tree {
    nodes: Vec<Node>,
    top: Vec<usize>,
    known: HashMap<String, usize>,
}

struct Node {
    name: String,
    /// Mesh and place, if it has any.
    rest: String,
    children: Vec<usize>,
}

impl Tree {
    fn add(&mut self, name: &str, rest: String, parent: Option<usize>) {
        let n = self.nodes.len();
        self.nodes.push(Node {
            name: name.replace('"', "'"),
            rest,
            children: Vec::new(),
        });
        match parent {
            Some(p) => self.nodes[p].children.push(n),
            None => self.top.push(n),
        }
    }

    fn group(&mut self, name: &str, parent: Option<usize>) -> usize {
        if let Some(n) = self.known.get(name) {
            return *n;
        }
        self.known.insert(name.into(), self.nodes.len());
        self.add(name, String::new(), parent);
        self.nodes.len() - 1
    }

    fn json(&self) -> String {
        let list = |v: &[usize]| {
            let v: Vec<String> = v.iter().map(usize::to_string).collect();
            v.join(",")
        };
        let one = |n: &Node| {
            let below = match n.children.as_slice() {
                [] => String::new(),
                v => format!(",\"children\":[{}]", list(v)),
            };
            format!("{{\"name\":\"{}\"{}{below}}}", n.name, n.rest)
        };
        let all: Vec<String> = self.nodes.iter().map(one).collect();
        all.join(",")
    }
}

/// Positions from `origin` and triangle indices of one material.
#[derive(Default)]
struct Mesh {
    origin: (Point2, f64),
    pos: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    idx: Vec<u32>,
}

impl Mesh {
    fn add_solid(&mut self, s: &super::Solid) {
        let base = |m: &Mesh| m.pos.len() as u32;
        let (o, z0) = self.origin;
        // the image on a lying prism is measured on it as if it stood
        let stands = super::Solid {
            laid: None,
            ..s.clone()
        };
        let from = s.laid.map_or(self.origin, |_| (Point2::default(), 0.0));
        let at = |p: Point2, up: bool| {
            let (p, z) = if up { s.high(p) } else { s.low(p) };
            gl(Point2::new(p.x - o.x, p.y - o.y), z - z0)
        };
        // caps
        for up in [true, false] {
            // a mitre is longer than the section
            let wide = match (s.laid, s.lean) {
                (Some(_), Some((_, g))) if up => g.x.hypotenuse(1.0),
                _ => 1.0,
            };
            for t in triangulate(&s.outer, &s.holes) {
                let b = base(self);
                let tri = if up {
                    [t[0], t[1], t[2]]
                } else {
                    [t[0], t[2], t[1]]
                };
                for p in tri {
                    self.pos.push(at(p, up));
                    // a head of its own has its own size
                    let p = match s.head {
                        Some(_) if up => s.high(p).0,
                        _ => p,
                    };
                    // seen from above north is up; from below too
                    self.uv
                        .push(metres((p.x - from.0.x) * wide, p.y - from.0.y));
                }
                self.idx.extend([b, b + 1, b + 2]);
            }
        }
        // sides of every ring
        for (ring, outward) in
            std::iter::once((&s.outer, true)).chain(s.holes.iter().map(|h| (h, false)))
        {
            let n = ring.len();
            for i in 0..n {
                let (a, c) = (ring[i], ring[(i + 1) % n]);
                let (a, c) = if outward { (a, c) } else { (c, a) };
                let b = base(self);
                self.pos
                    .extend([at(a, false), at(c, false), at(c, true), at(a, true)]);
                // measured along the way of the side, so that pieces of one wall go on evenly
                let l = dist2(a, c).sqrt().max(1e-9);
                let (dx, dy) = ((c.x - a.x) / l, (c.y - a.y) / l);
                // up the slope of a wall that leans
                let h = (s.high(a).0, s.high(a).1 - s.low(a).1);
                let off = (h.0.x - a.x) * dy - (h.0.y - a.y) * dx;
                let steep = s.head.as_ref().map(|_| (off / h.1).hypotenuse(1.0));
                for (p, up) in [(a, false), (c, false), (c, true), (a, true)] {
                    let z = if up {
                        stands.high(p).1
                    } else {
                        stands.low(p).1
                    };
                    let p = if up && steep.is_some() {
                        s.high(p).0
                    } else {
                        p
                    };
                    let u = (p.x - from.0.x) * dx + (p.y - from.0.y) * dy;
                    self.uv.push(metres(u, (z - from.1) * steep.unwrap_or(1.0)));
                }
                self.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
            }
        }
    }
}

/// An sRGB channel as the linear light glTF wants (IEC 61966-2-1).
pub fn linear(v: u8) -> f64 {
    let c = f64::from(v) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        // to the power of 2.4 = 12/5, by the fifth root: Newton's way from above
        let x = (c + 0.055) / 1.055;
        let root = (0..40).fold(1.0_f64, |r, _| (4.0 * r + x / (r * r * r * r)) / 5.0);
        let cube = root * root * root;
        (cube * cube) * (cube * cube)
    }
}

fn num(v: f32) -> String {
    let v = if v == 0.0 { 0.0 } else { v };
    format!("{v}")
}

/// A shape in the tree of the file: with its level, under its name.
pub(crate) struct Leaf {
    pub level: String,
    pub name: String,
    pub shape: Shape,
}

impl From<Shape> for Leaf {
    fn from(shape: Shape) -> Self {
        Leaf {
            level: shape.id.level().to_string(),
            name: shape.id.as_str().to_string(),
            shape,
        }
    }
}

/// GLB bytes of `p` with its site, or of one level.
pub fn write(p: &Project, level: Option<&str>) -> Vec<u8> {
    write_built(p, &bimowl_geom::build(p), level)
}

/// The same with the geometry that is there already.
pub fn write_built(p: &Project, g: &Geometry, level: Option<&str>) -> Vec<u8> {
    let mut shapes: Vec<Shape> = super::shapes(g, level, true);
    shapes.extend(super::lamps(p, g, level));
    if level.is_none() {
        super::finishes(p, g, &mut shapes);
        shapes.extend(super::site(p, g));
    }
    let heights: Vec<_> = (p.levels.iter())
        .map(|l| (l.name.clone(), l.elevation))
        .collect();
    let leaves: Vec<Leaf> = shapes.into_iter().map(Leaf::from).collect();
    pack(p, &leaves, &heights, &|name| p.types.finish(name))
}

/// GLB bytes of `leaves`; `heights` of the levels in it, `finish` of the materials.
pub(crate) fn pack(
    p: &Project,
    leaves: &[Leaf],
    heights: &[(String, Mm)],
    finish: &dyn Fn(&str) -> Finish,
) -> Vec<u8> {
    let mut materials: BTreeMap<String, usize> = BTreeMap::new();
    for (material, _) in leaves.iter().flat_map(|s| &s.shape.parts) {
        let n = materials.len();
        materials.entry(material.clone()).or_insert(n);
    }
    // material index by first appearance, names sorted for the JSON
    let mut order: Vec<(&String, &usize)> = materials.iter().collect();
    order.sort_by_key(|x| *x.1);
    let mut bin: Vec<u8> = Vec::new();
    let mut idx_bin: Vec<u8> = Vec::new();
    let mut uv_bin: Vec<u8> = Vec::new();
    let mut tree = Tree::default();
    let (mut meshes, mut accessors) = (String::new(), String::new());
    let mut n_acc = 0;
    // (material, positions, indices) of every part → mesh number
    let mut known: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut seen: HashMap<Vec<u64>, usize> = HashMap::new();
    let sep = |s: &String| if s.is_empty() { "" } else { "," };
    let look = |s: &Shape, (o, z): (Point2, Mm)| {
        let mut key = Vec::new();
        for (material, solids) in &s.parts {
            key.extend([materials[material] as u64, solids.len() as u64]);
            solids.iter().for_each(|so| so.look(o, z, &mut key));
        }
        key
    };
    for leaf in leaves {
        let s = &leaf.shape;
        // equal elements have equal meshes when each is measured from its own corner
        let corner = s.parts.iter().flat_map(|p| &p.1).fold(
            (Point2::new(f64::MAX, f64::MAX), f64::MAX),
            |(c, z), so| {
                let (q, low) = so.corner();
                (Point2::new(c.x.min(q.x), c.y.min(q.y)), z.min(low))
            },
        );
        // the same one on another storey need not be cut into triangles again
        let look = look(s, corner);
        let mesh_no = if let Some(n) = seen.get(&look) {
            *n
        } else {
            let mut parts: Vec<(usize, Mesh)> = Vec::new();
            let mut key: Vec<u8> = Vec::new();
            for (material, solids) in &s.parts {
                let mut m = Mesh {
                    origin: corner,
                    ..Mesh::default()
                };
                for so in solids {
                    m.add_solid(so);
                }
                if m.idx.is_empty() {
                    continue;
                }
                let mi = materials[material];
                for v in [mi as u32, m.pos.len() as u32, m.idx.len() as u32] {
                    key.extend_from_slice(&v.to_le_bytes());
                }
                for v in m.pos.iter().flatten() {
                    key.extend_from_slice(&bytes(*v));
                }
                for v in &m.idx {
                    key.extend_from_slice(&v.to_le_bytes());
                }
                parts.push((mi, m));
            }
            if parts.is_empty() {
                continue;
            }
            let next = known.len();
            let mesh_no = *known.entry(key).or_insert(next);
            if mesh_no == next {
                let mut primitives = String::new();
                for (mi, m) in &parts {
                    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
                    let voff = bin.len();
                    for p in &m.pos {
                        for k in 0..3 {
                            lo[k] = lo[k].min(p[k]);
                            hi[k] = hi[k].max(p[k]);
                            bin.extend_from_slice(&bytes(p[k]));
                        }
                    }
                    let toff = uv_bin.len();
                    for v in m.uv.iter().flatten() {
                        uv_bin.extend_from_slice(&bytes(*v));
                    }
                    let ioff = idx_bin.len();
                    for v in &m.idx {
                        idx_bin.extend_from_slice(&v.to_le_bytes());
                    }
                    let _ = write!(
                        accessors,
                        "{}{{\"bufferView\":0,\"byteOffset\":{voff},\"componentType\":5126,\"count\":{},\"type\":\"VEC3\",\"min\":[{},{},{}],\"max\":[{},{},{}]}},{{\"bufferView\":1,\"byteOffset\":{ioff},\"componentType\":5125,\"count\":{},\"type\":\"SCALAR\"}},{{\"bufferView\":2,\"byteOffset\":{toff},\"componentType\":5126,\"count\":{},\"type\":\"VEC2\"}}",
                        sep(&accessors),
                        m.pos.len(),
                        num(lo[0]),
                        num(lo[1]),
                        num(lo[2]),
                        num(hi[0]),
                        num(hi[1]),
                        num(hi[2]),
                        m.idx.len(),
                        m.uv.len()
                    );
                    let _ = write!(
                        primitives,
                        "{}{{\"attributes\":{{\"POSITION\":{n_acc},\"TEXCOORD_0\":{}}},\"indices\":{},\"material\":{mi}}}",
                        sep(&primitives),
                        n_acc + 2,
                        n_acc + 1
                    );
                    n_acc += 3;
                }
                let _ = write!(meshes, "{}{{\"primitives\":[{primitives}]}}", sep(&meshes));
            }
            seen.insert(look, mesh_no);
            mesh_no
        };
        let [x, y, z] = gl(corner.0, corner.1);
        let level = tree.group(&leaf.level, None);
        let parent = match leaf.level.as_str() {
            "site" if s.id.name().starts_with("tree.") => tree.group("site/trees", Some(level)),
            "site" => level,
            l => tree.group(&format!("{l}/{}", s.kind.as_str()), Some(level)),
        };
        let at = [x, y, z].map(num).join(",");
        let rest = format!(",\"mesh\":{mesh_no},\"translation\":[{at}]");
        tree.add(&leaf.name, rest, Some(parent));
    }
    // a level knows its height: a viewer cuts there
    for (name, z) in heights {
        if let Some(n) = tree.known.get(name) {
            tree.nodes[*n].rest =
                format!(",\"extras\":{{\"elevation\":{}}}", num((z / 1000.0) as f32));
        }
    }
    let nodes = tree.json();
    let scene_nodes: Vec<String> = tree.top.iter().map(usize::to_string).collect();
    let mats: Vec<String> = order
        .iter()
        .map(|(name, _)| {
            let f = finish(name);
            // what no type gives a material: stairs and ramps
            let name = if name.is_empty() { "other" } else { name.as_str() };
            let r3 = |v: f64| num(((v * 1000.0).round() / 1000.0) as f32);
            let [r, g, b] = f.colour.map(|v| r3(linear(v)));
            let alpha = if f.opacity < 1.0 { ",\"alphaMode\":\"BLEND\"" } else { "" };
            format!(
                "{{\"name\":\"{name}\",\"doubleSided\":true,\"pbrMetallicRoughness\":{{\"baseColorFactor\":[{r},{g},{b},{}],\"metallicFactor\":{},\"roughnessFactor\":{}}}{alpha}}}",
                r3(f.opacity),
                r3(f.metal),
                r3(f.rough)
            )
        })
        .collect();
    let vlen = bin.len();
    bin.extend_from_slice(&idx_bin);
    let toff = bin.len();
    bin.extend_from_slice(&uv_bin);
    let json = format!(
        "{{\"asset\":{{\"version\":\"2.0\",\"generator\":\"bimowl {}\"}},\"scene\":0,\"scenes\":[{{\"name\":\"{}\",\"nodes\":[{}]}}],\"nodes\":[{nodes}],\"meshes\":[{meshes}],\"materials\":[{}],\"accessors\":[{accessors}],\"bufferViews\":[{{\"buffer\":0,\"byteOffset\":0,\"byteLength\":{vlen},\"byteStride\":12,\"target\":34962}},{{\"buffer\":0,\"byteOffset\":{vlen},\"byteLength\":{},\"target\":34963}},{{\"buffer\":0,\"byteOffset\":{toff},\"byteLength\":{},\"byteStride\":8,\"target\":34962}}],\"buffers\":[{{\"byteLength\":{}}}]}}",
        bimowl_core::VERSION,
        p.name.replace('"', "'"),
        scene_nodes.join(","),
        mats.join(","),
        idx_bin.len(),
        uv_bin.len(),
        bin.len()
    );
    let mut j = json.into_bytes();
    while j.len() % 4 != 0 {
        j.push(b' ');
    }
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let total = 12 + 8 + j.len() + 8 + bin.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(j.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&j);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&bin);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zero_has_no_sign() {
        assert_eq!(bytes(-0.0), bytes(0.0));
    }
    use bimowl_core::resolve::{MemLoader, load};

    fn area(t: &[[Point2; 3]]) -> f64 {
        t.iter().map(|t| cross(t[0], t[1], t[2]) / 2.0).sum()
    }

    #[test]
    fn triangulates_concave_polygon() {
        let l = [
            (0.0, 0.0),
            (4.0, 0.0),
            (4.0, 1.0),
            (1.0, 1.0),
            (1.0, 3.0),
            (0.0, 3.0),
        ]
        .map(|(x, y)| Point2::new(x, y));
        let t = triangulate(&l, &[]);
        assert_eq!(t.len(), 4);
        assert!((area(&t) - 6.0).abs() < 1e-9);
        assert!(t.iter().all(|t| cross(t[0], t[1], t[2]) > 0.0));
    }

    #[test]
    fn triangulates_square_with_two_holes() {
        let sq = |x: f64, y: f64, s: f64| {
            vec![
                Point2::new(x, y),
                Point2::new(x + s, y),
                Point2::new(x + s, y + s),
                Point2::new(x, y + s),
            ]
        };
        let t = triangulate(&sq(0.0, 0.0, 10.0), &[sq(2.0, 2.0, 2.0), sq(6.0, 6.0, 2.0)]);
        assert!((area(&t) - (100.0 - 8.0)).abs() < 1e-9, "area {}", area(&t));
    }

    #[test]
    fn equal_elements_share_a_mesh() {
        let src = "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
                   type column S section 400x400 material concrete\n\
                   type column R section 300x500 material concrete\n\
                   template t\n  column S at A/1, B/1\n  column R at C/1\n";
        let l = MemLoader([("t.bimowl".to_string(), src.to_string())].into());
        let p = load("t.bimowl", &l).0.unwrap();
        let b = write(&p, None);
        let json = String::from_utf8_lossy(&b).into_owned();
        assert_eq!(json.matches("\"primitives\"").count(), 2);
        assert_eq!(json.matches("\"translation\"").count(), 3);
        // storey with its height, kind, elements
        assert!(
            json.contains("\"nodes\":[{\"name\":\"L\",\"extras\":{\"elevation\":0},\"children\":[1]},{\"name\":\"L/column\",\"children\":[2,3,4]}"),
            "{json}"
        );
        // the second column stands 6 m further: its corner is at 6 - 0.2
        assert!(
            json.contains("\"mesh\":0,\"translation\":[5.8,0,0.2]"),
            "{json}"
        );
    }

    /// A pipe of three pieces has the volume of its centre line, whichever way it bends, and its
    /// faces look outwards; it wears what is in it.
    #[test]
    fn a_round_run_is_round_and_mitred() {
        let src = "grid x A..B every 9000\ngrid y 1..2 every 9000\n\
                   level L at 0 use t\nlevel M at 3000 use u\n\
                   type slab S thickness 200 material concrete\n\
                   type pipe P diameter 200 medium drain material plastic\n\
                   template u\n  slab S within A/1 .. B/2\n\
                   template t\n  pipe P from A/1+(1000,1000) to A/1+(5000,1000) to A/1+(5000,4000) \
                   to A/1+(8000,7000) under slab as p\n";
        let l = MemLoader([("t.bimowl".to_string(), src.to_string())].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let all = crate::shapes(&g, Some("L"), true);
        let (look, solids) = &all[0].parts[0];
        assert_eq!((look.as_str(), solids.len()), ("drain", 4));
        let mut m = Mesh::default();
        solids.iter().for_each(|s| m.add_solid(s));
        let v = |i: u32| m.pos[i as usize].map(f64::from);
        let six: f64 = (m.idx.chunks(3).map(|t| [v(t[0]), v(t[1]), v(t[2])]))
            .map(|[a, b, c]| {
                a[0] * (b[1] * c[2] - b[2] * c[1])
                    + a[1] * (b[2] * c[0] - b[0] * c[2])
                    + a[2] * (b[0] * c[1] - b[1] * c[0])
            })
            .sum();
        // 24 sides, 0.1 m to the corners
        let area = 12.0 * 0.01 * (std::f64::consts::TAU / 24.0).sine();
        let length = 7.0 + 3.0 * std::f64::consts::SQRT_2;
        assert!((six / 6.0 / area / length - 1.0).abs() < 1e-3, "{six}");
        let height = m.pos.iter().map(|q| q[1]);
        let (lo, hi) = height.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
        assert!(
            (lo - 2.55).abs() < 1e-3 && (hi - 2.75).abs() < 1e-3,
            "{lo} {hi}"
        );
    }

    #[test]
    fn looks_become_materials_and_walls_have_two_sides() {
        let src = "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
                   look red colour \"ff0000\" rough 0.5 metal 0.25 opacity 0.5\n\
                   type wall W thickness 200 material masonry outside red inside plaster\n\
                   type slab S thickness 200 material concrete\n\
                   template t\n  slab S within A/1 .. B/2\n  wall W along 1\n  wall W along 2\n";
        let l = MemLoader([("t.bimowl".to_string(), src.to_string())].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let b = write(&p, None);
        let json = String::from_utf8_lossy(&b).into_owned();
        assert!(json.contains(
            "{\"name\":\"red\",\"doubleSided\":true,\"pbrMetallicRoughness\":{\"baseColorFactor\":[1,0,0,0.5],\"metallicFactor\":0.25,\"roughnessFactor\":0.5},\"alphaMode\":\"BLEND\"}"
        ), "{json}");
        // red is on the far side from the floor on both walls: south of 1, north of 2
        let g = bimowl_geom::build(&p);
        let reds: Vec<(f64, f64)> = crate::shapes(&g, None, false)
            .iter()
            .flat_map(|s| s.parts.iter().filter(|x| x.0 == "red"))
            .map(|(_, solids)| {
                let ys = solids.iter().flat_map(|s| s.outer.iter().map(|q| q.y));
                ys.fold((f64::MAX, f64::MIN), |(a, b), y| (a.min(y), b.max(y)))
            })
            .collect();
        assert_eq!(reds, [(-100.0, 0.0), (5000.0, 5100.0)]);
    }

    #[test]
    fn plaster_does_not_show_at_outer_corners() {
        let src = "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
                   type wall W thickness 200 material masonry outside brick inside plaster\n\
                   type slab S thickness 200 material concrete\n\
                   template t\n  slab S within A/1 .. B/2\n  wall W along 1..2\n  wall W along A..B\n";
        let l = MemLoader([("t.bimowl".to_string(), src.to_string())].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let area = |v: &[bimowl_geom::Prism]| {
            let one = |x: &bimowl_geom::Prism| match &x.profile {
                bimowl_geom::Profile::Polygon { outer, .. } => {
                    let q = |i: usize| outer[i % outer.len()];
                    let n = 0..outer.len();
                    n.map(|i| q(i).x * q(i + 1).y - q(i + 1).x * q(i).y)
                        .sum::<f64>()
                        .abs()
                        / 2.0
                }
                bimowl_geom::Profile::Circle { .. } => 0.0,
            };
            v.iter().map(one).sum::<f64>()
        };
        let mut walls = 0;
        for (i, sides) in g.items.iter().filter_map(|i| Some((i, i.sides.as_ref()?))) {
            walls += 1;
            let both = area(&sides.outside) + area(&sides.inside);
            assert!((both - area(&i.solids)).abs() < 1.0, "{}", i.id);
        }
        assert_eq!(walls, 4);
        let shapes = crate::shapes(&g, None, false);
        let parts = shapes.iter().flat_map(|s| &s.parts);
        for (_, solids) in parts.filter(|x| x.0 == "plaster") {
            for q in solids.iter().flat_map(|s| &s.outer) {
                assert!(
                    (0.0..=6000.0).contains(&q.x) && (0.0..=5000.0).contains(&q.y),
                    "{q:?}"
                );
            }
        }
    }

    #[test]
    fn a_bath_is_open_at_the_top() {
        let src = include_str!("../../../tests/fixtures/flat/main.bimowl");
        let (p, d) = load(
            "t.bimowl",
            &MemLoader([("t.bimowl".into(), src.into())].into()),
        );
        let g = bimowl_geom::build(&p.unwrap_or_else(|| panic!("{d:?}")));
        let size = |r: &[Point2]| {
            let next = r.iter().cycle().skip(1);
            r.iter()
                .zip(next)
                .map(|(a, b)| a.x * b.y - b.x * a.y)
                .sum::<f64>()
                / 2.0
        };
        let parts = g.items.iter().flat_map(|i| &i.parts);
        let mut open = 0;
        for s in parts.flat_map(|x| &x.solids) {
            if let bimowl_geom::Profile::Polygon { outer, holes } = &s.profile {
                let left = size(outer) - holes.iter().map(|h| size(h)).sum::<f64>();
                let made: f64 = triangulate(outer, holes).iter().map(|t| size(t)).sum();
                assert!((left - made).abs() < 1.0, "{outer:?} {holes:?}");
                open += holes.len();
            }
        }
        assert!(open > 0);
    }
}
