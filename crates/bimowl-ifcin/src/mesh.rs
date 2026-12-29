// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Closed meshes of flat faces, cut into vertical prisms (D-051).
//!
//! Between two neighbouring vertex heights the section of a mesh keeps its shape: with
//! vertical sides one prism is exact; otherwise thin layers stand for it, each with the
//! section at half its height.

use bimowl_core::math::Exact;
use bimowl_core::model::Point2;
use bimowl_geom::{Prism, Profile};
use std::collections::{BTreeMap, HashMap};

pub(crate) type V3 = [f64; 3];

/// Vertices closer than this are one (mm).
const WELD: f64 = 0.01;
/// Layers standing for a sloped side are at most this high (mm).
const LAYER: f64 = 100.0;
/// A solid is cut into at most this many layers per height range, and in all when curved
/// parts give it a vertex at nearly every height.
const MAX_LAYERS: usize = 100;
/// Sections smaller than this are slivers (mm²).
const SLIVER: f64 = 1.0;

/// Flat faces, each an outline followed by its holes, as vertex numbers.
#[derive(Debug, Default)]
pub(crate) struct Mesh {
    points: Vec<V3>,
    known: HashMap<[i64; 3], usize>,
    faces: Vec<Vec<Vec<usize>>>,
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn signed_area(p: &[Point2]) -> f64 {
    (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum::<f64>()
        / 2.0
}

/// Height ranges between `stops`; those that are `sloped` are split into thin layers.
pub(crate) fn layers(mut stops: Vec<f64>, sloped: impl Fn(f64, f64) -> bool) -> Vec<(f64, f64)> {
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < WELD);
    if stops.len() > MAX_LAYERS + 1 {
        let (a, b) = (stops[0], stops[stops.len() - 1]);
        let n = MAX_LAYERS as f64;
        stops = (0..=MAX_LAYERS)
            .map(|i| a + (b - a) * i as f64 / n)
            .collect();
    }
    let mut out = Vec::new();
    for w in stops.windows(2) {
        let (a, b) = (w[0], w[1]);
        let n = if sloped(a, b) {
            ((b - a) / LAYER).ceil().clamp(1.0, MAX_LAYERS as f64)
        } else {
            1.0
        };
        let at = |i: f64| a + (b - a) * i / n;
        out.extend((0..n as usize).map(|i| (at(i as f64), at(i as f64 + 1.0))));
    }
    out
}

/// Whether `p` lies inside `ring`.
fn within(p: Point2, ring: &[Point2]) -> bool {
    let mut c = false;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            c = !c;
        }
    }
    c
}

/// Rings as polygons: one inside an odd number of others is a hole of the smallest of them.
fn nest(mut rings: Vec<Vec<Point2>>) -> Vec<Profile> {
    rings.retain(|r| r.len() > 2 && signed_area(r).abs() > SLIVER);
    for r in &mut rings {
        if signed_area(r) < 0.0 {
            r.reverse();
        }
    }
    let size: Vec<f64> = rings.iter().map(|r| signed_area(r)).collect();
    let around: Vec<Vec<usize>> = (0..rings.len())
        .map(|i| {
            let m = |k: usize| {
                let (a, b) = (rings[i][k], rings[i][(k + 1) % rings[i].len()]);
                Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0)
            };
            (0..rings.len())
                .filter(|&j| j != i && size[j] > size[i] && within(m(0), &rings[j]))
                .collect()
        })
        .collect();
    let mut holes: BTreeMap<usize, Vec<Vec<Point2>>> = BTreeMap::new();
    for (i, a) in around.iter().enumerate() {
        if a.len() % 2 == 1
            && let Some(&j) = a.iter().min_by(|x, y| size[**x].total_cmp(&size[**y]))
        {
            holes.entry(j).or_default().push(rings[i].clone());
        }
    }
    (0..rings.len())
        .filter(|&i| around[i].len().is_multiple_of(2))
        .map(|i| Profile::Polygon {
            outer: rings[i].clone(),
            holes: holes.remove(&i).unwrap_or_default(),
        })
        .collect()
}

impl Mesh {
    /// What the faces enclose, if they turn outwards or all inwards.
    pub(crate) fn volume(&self) -> f64 {
        let Some(o) = self.points.first() else {
            return 0.0;
        };
        let from = |i: usize| -> V3 { std::array::from_fn(|k| self.points[i][k] - o[k]) };
        let six = self.faces.iter().flatten().map(|ring| {
            let fan = (1..ring.len().saturating_sub(1)).map(|i| {
                let [a, b, c] = [ring[0], ring[i], ring[i + 1]].map(from);
                let n = [
                    b[1] * c[2] - b[2] * c[1],
                    b[2] * c[0] - b[0] * c[2],
                    b[0] * c[1] - b[1] * c[0],
                ];
                dot(a, n)
            });
            fan.sum::<f64>()
        });
        six.sum::<f64>().abs() / 6.0
    }

    pub(crate) fn corners(&self) -> &[V3] {
        &self.points
    }

    fn vertex(&mut self, p: V3) -> usize {
        let key = p.map(|c| (c / WELD).round() as i64);
        *self.known.entry(key).or_insert_with(|| {
            self.points.push(p);
            self.points.len() - 1
        })
    }

    /// Adds a flat face: its outline, then its holes.
    pub fn face<'a>(&mut self, rings: impl IntoIterator<Item = &'a [V3]>) {
        let mut face = Vec::new();
        for r in rings {
            let mut v: Vec<usize> = r.iter().map(|p| self.vertex(*p)).collect();
            v.dedup();
            while v.len() > 1 && v[0] == v[v.len() - 1] {
                v.pop();
            }
            if v.len() > 2 {
                face.push(v);
            }
        }
        if !face.is_empty() {
            self.faces.push(face);
        }
    }

    /// The flat face `rings` pushed along `d`.
    pub fn pushed(rings: &[Vec<V3>], d: V3) -> Mesh {
        let mut m = Mesh::default();
        let far = |p: &V3| [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
        let top: Vec<Vec<V3>> = rings.iter().map(|r| r.iter().map(far).collect()).collect();
        m.face(rings.iter().map(Vec::as_slice));
        m.face(top.iter().map(Vec::as_slice));
        for (r, t) in rings.iter().zip(&top) {
            for i in 0..r.len() {
                let j = (i + 1) % r.len();
                m.face([[r[i], r[j], t[j], t[i]].as_slice()]);
            }
        }
        m
    }

    /// Area of the largest flat side; faces in one plane count together.
    pub fn largest_side(&self) -> f64 {
        let mut planes: BTreeMap<[i64; 4], f64> = BTreeMap::new();
        for f in &self.faces {
            // Newell: the normal, twice as long as the area
            let normal = |r: &Vec<usize>| {
                let mut n = [0.0; 3];
                for i in 0..r.len() {
                    let (a, b) = (self.points[r[i]], self.points[r[(i + 1) % r.len()]]);
                    for (k, c) in n.iter_mut().enumerate() {
                        let (u, v) = ((k + 1) % 3, (k + 2) % 3);
                        *c += (a[u] - b[u]) * (a[v] + b[v]);
                    }
                }
                n
            };
            let len = |n: V3| dot(n, n).sqrt();
            let n = normal(&f[0]);
            let l = len(n);
            if l < SLIVER {
                continue;
            }
            let area = (l - f[1..].iter().map(|h| len(normal(h))).sum::<f64>()) / 2.0;
            // unit normal up to its sign, and the distance from the origin
            let mut u = n.map(|c| c / l);
            let first = u.iter().copied().find(|c| c.abs() > 1e-3).unwrap_or(1.0);
            if first < 0.0 {
                u = u.map(|c| -c);
            }
            let k = |v: f64, step: f64| (v / step).round() as i64;
            let key = [
                k(u[0], 1e-3),
                k(u[1], 1e-3),
                k(u[2], 1e-3),
                k(dot(u, self.points[f[0][0]]), 5.0),
            ];
            *planes.entry(key).or_default() += area;
        }
        planes.into_values().fold(0.0, f64::max)
    }

    /// Closed rings of the section at height `z`; `None` if the mesh is open there.
    fn section(&self, z: f64) -> Option<Vec<Vec<Point2>>> {
        type Edge = (usize, usize);
        let mut at: BTreeMap<Edge, Point2> = BTreeMap::new();
        let mut links: BTreeMap<Edge, Vec<Edge>> = BTreeMap::new();
        for f in &self.faces {
            let mut hits: Vec<(Edge, Point2)> = Vec::new();
            for r in f {
                for i in 0..r.len() {
                    let (a, b) = (r[i], r[(i + 1) % r.len()]);
                    let key = (a.min(b), a.max(b));
                    let (p, q) = (self.points[key.0], self.points[key.1]);
                    if (p[2] > z) != (q[2] > z) {
                        let t = (z - p[2]) / (q[2] - p[2]);
                        let c = |k: usize| p[k] + (q[k] - p[k]) * t;
                        hits.push((key, Point2::new(c(0), c(1))));
                    }
                }
            }
            // on one line: inside the face between the 1st and 2nd, 3rd and 4th, …
            let span = |k: fn(&Point2) -> f64| {
                let v = hits.iter().map(|h| k(&h.1));
                v.clone().fold(f64::MIN, f64::max) - v.fold(f64::MAX, f64::min)
            };
            if span(|p| p.x) >= span(|p| p.y) {
                hits.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
            } else {
                hits.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
            }
            for h in hits.chunks(2) {
                let [(a, p), (b, q)] = h else { return None };
                at.insert(*a, *p);
                at.insert(*b, *q);
                links.entry(*a).or_default().push(*b);
                links.entry(*b).or_default().push(*a);
            }
        }
        if links.values().any(|l| l.len() != 2) {
            return None;
        }
        let mut rings = Vec::new();
        while let Some((&start, _)) = links.first_key_value() {
            let (mut ring, mut here) = (Vec::new(), start);
            let mut from = None;
            while let Some(next) = links.remove(&here) {
                ring.push(at[&here]);
                let on = if Some(next[0]) == from {
                    next[1]
                } else {
                    next[0]
                };
                from = Some(here);
                here = on;
            }
            rings.push(ring);
        }
        Some(rings)
    }

    /// The solid as vertical prisms; `Err` if the faces do not close it.
    pub fn prisms(&self) -> Result<Vec<Prism>, String> {
        let edges: Vec<(V3, V3)> = self
            .faces
            .iter()
            .flatten()
            .flat_map(|r| (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])))
            .map(|(a, b)| (self.points[a], self.points[b]))
            .collect();
        let slanted = |a: f64, b: f64| {
            let m = (a + b) / 2.0;
            edges.iter().any(|(p, q)| {
                let run = (q[0] - p[0]).hypotenuse(q[1] - p[1]);
                (p[2] > m) != (q[2] > m) && run * (b - a) > WELD * (q[2] - p[2]).abs()
            })
        };
        let stops = edges.iter().map(|(p, _)| p[2]).collect();
        let mut out = Vec::new();
        for (z0, z1) in layers(stops, slanted) {
            let rings = self.section((z0 + z1) / 2.0).ok_or("faces do not close")?;
            let part = nest(rings);
            out.extend(part.into_iter().map(|profile| Prism { profile, z0, z1 }));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volume(m: &Mesh) -> f64 {
        m.prisms().unwrap().iter().map(Prism::volume).sum()
    }

    /// A 2 × 1 frame, 0.5 wide around a hole, pushed up by 3 and sideways by 1.
    fn frame() -> Mesh {
        let ring = |a: f64, b: f64, c: f64, d: f64| {
            vec![[a, b, 0.0], [c, b, 0.0], [c, d, 0.0], [a, d, 0.0]]
        };
        let rings = [
            ring(0.0, 0.0, 2000.0, 1000.0),
            ring(500.0, 250.0, 1500.0, 750.0),
        ];
        Mesh::pushed(&rings, [1000.0, 0.0, 3000.0])
    }

    #[test]
    fn leaning_frame_keeps_its_volume_and_hole() {
        let m = frame();
        assert!((volume(&m) - 1.5e6 * 3000.0).abs() < 1.0);
        let p = m.prisms().unwrap();
        assert_eq!(p.len(), 30, "layers of 100 mm");
        let Profile::Polygon { holes, .. } = &p[0].profile else {
            panic!("polygon");
        };
        assert_eq!(holes.len(), 1);
        // the long leaning side: 2000 × 3000 seen from the front
        assert!((m.largest_side() - 6e6).abs() < 1.0);
    }

    #[test]
    fn open_mesh_is_refused() {
        let mut m = frame();
        m.faces.pop();
        assert!(m.prisms().is_err());
    }

    #[test]
    fn box_is_one_prism() {
        let r = vec![
            [0.0, 0.0, 0.0],
            [0.0, 400.0, 0.0],
            [0.0, 400.0, 300.0],
            [0.0, 0.0, 300.0],
        ];
        let m = Mesh::pushed(&[r], [5000.0, 0.0, 0.0]);
        let p = m.prisms().unwrap();
        assert_eq!(p.len(), 1);
        assert_eq!((p[0].z0, p[0].z1), (0.0, 300.0));
        assert!((volume(&m) - 6e8).abs() < 1.0);
    }
}
