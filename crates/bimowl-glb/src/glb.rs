// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! glTF 2.0 binary (`.glb`) writer: one node per element (node name = element ID), one
//! mesh per different shape (equal elements share it), one material per material word, metres, Y up. Normals are left out, so viewers use flat
//! shading (glTF 2.0 §3.7.2.1).

use super::Shape;
use bimowl_core::model::{Point2, Project};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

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

/// Positions from `origin` and triangle indices of one material.
#[derive(Default)]
struct Mesh {
    origin: (Point2, f64),
    pos: Vec<[f32; 3]>,
    idx: Vec<u32>,
}

impl Mesh {
    fn add_solid(&mut self, s: &super::Solid) {
        let base = |m: &Mesh| m.pos.len() as u32;
        let (o, z0) = self.origin;
        let at = |p: Point2, up: bool| {
            let (p, z) = if up { s.high(p) } else { s.low(p) };
            gl(Point2::new(p.x - o.x, p.y - o.y), z - z0)
        };
        // caps
        for up in [true, false] {
            for t in triangulate(&s.outer, &s.holes) {
                let b = base(self);
                let tri = if up {
                    [t[0], t[1], t[2]]
                } else {
                    [t[0], t[2], t[1]]
                };
                for p in tri {
                    self.pos.push(at(p, up));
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
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn num(v: f32) -> String {
    let v = if v == 0.0 { 0.0 } else { v };
    format!("{v}")
}

/// GLB bytes of `p` with its site, or of one level.
pub fn write(p: &Project, level: Option<&str>) -> Vec<u8> {
    let g = bimowl_geom::build(p);
    let mut shapes: Vec<Shape> = super::shapes(&g, level, true);
    if level.is_none() {
        shapes.extend(super::site(p, &g));
    }
    let mut materials: BTreeMap<String, usize> = BTreeMap::new();
    for (material, _) in shapes.iter().flat_map(|s| &s.parts) {
        let n = materials.len();
        materials.entry(material.clone()).or_insert(n);
    }
    // material index by first appearance, names sorted for the JSON
    let mut order: Vec<(&String, &usize)> = materials.iter().collect();
    order.sort_by_key(|x| *x.1);
    let mut bin: Vec<u8> = Vec::new();
    let mut idx_bin: Vec<u8> = Vec::new();
    let (mut nodes, mut meshes, mut accessors) = (String::new(), String::new(), String::new());
    let (mut n_acc, mut n_nodes) = (0, 0);
    // (material, positions, indices) of every part → mesh number
    let mut known: HashMap<Vec<u8>, usize> = HashMap::new();
    let sep = |s: &String| if s.is_empty() { "" } else { "," };
    for s in &shapes {
        // equal elements have equal meshes when each is measured from its own corner
        let corner = s.parts.iter().flat_map(|p| &p.1).fold(
            (Point2::new(f64::MAX, f64::MAX), f64::MAX),
            |(c, z), so| {
                let c = so
                    .outer
                    .iter()
                    .fold(c, |c, q| Point2::new(c.x.min(q.x), c.y.min(q.y)));
                (c, z.min(so.z0))
            },
        );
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
                key.extend_from_slice(&v.to_le_bytes());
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
                        bin.extend_from_slice(&p[k].to_le_bytes());
                    }
                }
                let ioff = idx_bin.len();
                for v in &m.idx {
                    idx_bin.extend_from_slice(&v.to_le_bytes());
                }
                let _ = write!(
                    accessors,
                    "{}{{\"bufferView\":0,\"byteOffset\":{voff},\"componentType\":5126,\"count\":{},\"type\":\"VEC3\",\"min\":[{},{},{}],\"max\":[{},{},{}]}},{{\"bufferView\":1,\"byteOffset\":{ioff},\"componentType\":5125,\"count\":{},\"type\":\"SCALAR\"}}",
                    sep(&accessors),
                    m.pos.len(),
                    num(lo[0]),
                    num(lo[1]),
                    num(lo[2]),
                    num(hi[0]),
                    num(hi[1]),
                    num(hi[2]),
                    m.idx.len()
                );
                let _ = write!(
                    primitives,
                    "{}{{\"attributes\":{{\"POSITION\":{n_acc}}},\"indices\":{},\"material\":{mi}}}",
                    sep(&primitives),
                    n_acc + 1
                );
                n_acc += 2;
            }
            let _ = write!(meshes, "{}{{\"primitives\":[{primitives}]}}", sep(&meshes));
        }
        let [x, y, z] = gl(corner.0, corner.1);
        let _ = write!(
            nodes,
            "{}{{\"name\":\"{}\",\"mesh\":{mesh_no},\"translation\":[{},{},{}]}}",
            sep(&nodes),
            s.id.as_str().replace('"', "'"),
            num(x),
            num(y),
            num(z)
        );
        n_nodes += 1;
    }
    let scene_nodes: Vec<String> = (0..n_nodes).map(|i| i.to_string()).collect();
    let mats: Vec<String> = order
        .iter()
        .map(|(name, _)| {
            let f = p.types.finish(name);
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
    let json = format!(
        "{{\"asset\":{{\"version\":\"2.0\",\"generator\":\"bimowl {}\"}},\"scene\":0,\"scenes\":[{{\"name\":\"{}\",\"nodes\":[{}]}}],\"nodes\":[{nodes}],\"meshes\":[{meshes}],\"materials\":[{}],\"accessors\":[{accessors}],\"bufferViews\":[{{\"buffer\":0,\"byteOffset\":0,\"byteLength\":{vlen},\"byteStride\":12,\"target\":34962}},{{\"buffer\":0,\"byteOffset\":{vlen},\"byteLength\":{},\"target\":34963}}],\"buffers\":[{{\"byteLength\":{}}}]}}",
        bimowl_core::VERSION,
        p.name.replace('"', "'"),
        scene_nodes.join(","),
        mats.join(","),
        idx_bin.len(),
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
        // the second column stands 6 m further: its corner is at 6 - 0.2
        assert!(
            json.contains("\"mesh\":0,\"translation\":[5.8,0,0.2]"),
            "{json}"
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
}
