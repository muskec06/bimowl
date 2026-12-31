// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The same pieces as flat faces with their corners, for programs that want a building made of surfaces.

use crate::{STEP, Side, laid, rooms, standing};
use bimowl_core::math::Exact;
use bimowl_core::model::{Mm, Project};
use bimowl_geom::Geometry;
use std::collections::BTreeMap;

/// An arc is shown by chords of at most this.
const CHORD: Mm = 1000.0;
/// A hole keeps so far from the edges of the wall it is in.
const EDGE: Mm = 10.0;

/// A flat piece of a wall or slab with one thing on each side, or a door or window in one.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub element: usize,
    /// Of a wall left and right of its line, of a slab below and above.
    pub sides: [Side; 2],
    /// Millimetres, counter-clockwise as seen from the first side; of what stands from its upper left.
    pub corners: Vec<[Mm; 3]>,
    /// The face a door or window is in, as a place in this list.
    pub host: Option<usize>,
}

impl Face {
    /// m².
    pub fn area(&self) -> f64 {
        let v = &self.corners;
        let to = |i: usize| [0, 1, 2].map(|k| v[i][k] - v[0][k]);
        let mut n = [0.0; 3];
        for i in 1..v.len().saturating_sub(1) {
            let (a, b) = (to(i), to(i + 1));
            n[0] += a[1] * b[2] - a[2] * b[1];
            n[1] += a[2] * b[0] - a[0] * b[2];
            n[2] += a[0] * b[1] - a[1] * b[0];
        }
        n[0].hypotenuse(n[1]).hypotenuse(n[2]) / 2e6
    }

    /// Its shortest edge, in mm.
    pub fn narrowest(&self) -> Mm {
        let v = &self.corners;
        let edge = |i: usize| {
            let (a, b) = (v[i], v[(i + 1) % v.len()]);
            (a[0] - b[0])
                .hypotenuse(a[1] - b[1])
                .hypotenuse(a[2] - b[2])
        };
        (0..v.len()).map(edge).fold(Mm::MAX, Mm::min)
    }

    /// Its corners moved inward along the edges, of a face with four.
    pub fn within(&self, by: Mm) -> Vec<[Mm; 3]> {
        let v = &self.corners;
        let n = v.len();
        let step = |a: [Mm; 3], b: [Mm; 3]| {
            let d = [0, 1, 2].map(|k| b[k] - a[k]);
            let l = d[0].hypotenuse(d[1]).hypotenuse(d[2]).max(1e-9);
            d.map(|x| x / l * by)
        };
        let one = |i: usize| {
            let (p, q) = (step(v[i], v[(i + 1) % n]), step(v[i], v[(i + n - 1) % n]));
            [0, 1, 2].map(|k| v[i][k] + p[k] + q[k])
        };
        (0..n).map(one).collect()
    }
}

/// Faces in the order of the model, each wall followed by what is in it. Skylights are left out.
pub fn faces(p: &Project, g: &Geometry) -> Vec<Face> {
    let rooms = rooms(p, g);
    let mut out: Vec<Face> = Vec::new();
    standing(p, g, &rooms, |w| {
        let first = out.len();
        let mut spans: Vec<[Mm; 4]> = Vec::new();
        let l = w.line.length();
        let step = l / w.n as f64;
        // an arc in chords, a straight wall as long as its sides stay the same
        let most = match w.line.arc {
            Some(_) => (CHORD / STEP) as usize,
            None => usize::MAX,
        };
        for (a, b, pairs) in &w.rows {
            let mut from = 0;
            for k in 1..=pairs.len() {
                if k < pairs.len() && pairs[k] == pairs[from] && k - from < most {
                    continue;
                }
                let (u0, u1) = (from as f64 * step, k as f64 * step);
                out.push(Face {
                    element: w.at,
                    sides: pairs[from],
                    corners: upright(&w.line, [u0, u1, *a, *b]),
                    host: None,
                });
                spans.push([u0, u1, *a, *b]);
                from = k;
            }
        }
        for (h, [u0, u1, z0, z1]) in &w.holes {
            let (u, z) = (f64::midpoint(*u0, *u1), f64::midpoint(*z0, *z1));
            let here = |s: &[Mm; 4]| s[0] <= u && u <= s[1] && s[2] <= z && z <= s[3];
            let Some(i) = spans.iter().position(here) else {
                continue;
            };
            let s = spans[i];
            let cut = [
                u0.max(s[0] + EDGE),
                u1.min(s[1] - EDGE),
                z0.max(s[2] + EDGE),
                z1.min(s[3] - EDGE),
            ];
            if cut[1] - cut[0] < EDGE || cut[3] - cut[2] < EDGE {
                continue;
            }
            // on an arc in the plane of its chord
            let on = |t: Mm| (t - s[0]) / (s[1] - s[0]);
            let (a, b) = (w.line.at(s[0], 0.0).0, w.line.at(s[1], 0.0).0);
            let q = |t: Mm| (a.x + (b.x - a.x) * on(t), a.y + (b.y - a.y) * on(t));
            let ((x0, y0), (x1, y1)) = (q(cut[0]), q(cut[1]));
            out.push(Face {
                element: *h,
                sides: out[first + i].sides,
                corners: vec![
                    [x1, y1, cut[3]],
                    [x1, y1, cut[2]],
                    [x0, y0, cut[2]],
                    [x0, y0, cut[3]],
                ],
                host: Some(first + i),
            });
        }
    });
    laid(p, g, &rooms, |s| {
        // cells side by side with the same rooms become one: first across a strip, then strip by strip
        let mut open: BTreeMap<([Side; 2], i64, i64), [Mm; 4]> = BTreeMap::new();
        let mut done: Vec<([Side; 2], [Mm; 4])> = Vec::new();
        for (x, cells) in &s.strips {
            let mut runs: Vec<([Side; 2], [Mm; 4])> = Vec::new();
            for (sides, y0, y1) in cells {
                match runs.last_mut() {
                    Some((was, r)) if was == sides && (r[3] - y0).abs() < 0.01 => r[3] = *y1,
                    _ => runs.push((*sides, [x.0, x.1, *y0, *y1])),
                }
            }
            let mut next = BTreeMap::new();
            for (sides, r) in runs {
                let key = (sides, r[2].round() as i64, r[3].round() as i64);
                let r = match open.remove(&key) {
                    Some(was) if (was[1] - r[0]).abs() < 0.01 => [was[0], r[1], r[2], r[3]],
                    Some(was) => {
                        done.push((sides, was));
                        r
                    }
                    None => r,
                };
                next.insert(key, r);
            }
            done.extend(open.into_iter().map(|((sides, ..), r)| (sides, r)));
            open = next;
        }
        done.extend(open.into_iter().map(|((sides, ..), r)| (sides, r)));
        done.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then(a.1[0].total_cmp(&b.1[0]))
                .then(a.1[2].total_cmp(&b.1[2]))
        });
        for (sides, [x0, x1, y0, y1]) in done {
            // the room below sees its underside, the room above its top; one height for both
            let z = if matches!(sides[0], Side::Room(_)) {
                s.z0
            } else {
                s.z1
            };
            out.push(Face {
                element: s.at,
                sides,
                corners: vec![[x0, y0, z], [x0, y1, z], [x1, y1, z], [x1, y0, z]],
                host: None,
            });
        }
    });
    out
}

fn upright(line: &bimowl_core::model::Track, [u0, u1, z0, z1]: [Mm; 4]) -> Vec<[Mm; 3]> {
    let (a, b) = (line.at(u0, 0.0).0, line.at(u1, 0.0).0);
    vec![
        [b.x, b.y, z1],
        [b.x, b.y, z0],
        [a.x, a.y, z0],
        [a.x, a.y, z1],
    ]
}
