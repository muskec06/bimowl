// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The faces of render shapes as the camera of a shot sees them, for the SVG preview.

use super::Shape;
use super::svg::Face;
use bimowl_core::math::Exact;
use bimowl_core::model::{Joints, Kind, Point2};
use bimowl_geom::shots::{Camera, P3};

/// Nothing nearer to the camera than this is drawn (mm).
const NEAR: f64 = 100.0;
/// How far faces go on beyond the picture, in pixels, so that their edges do not show.
const BLEED: f64 = 4.0;
/// Longest side of the preview in pixels, whatever the size of the shot.
const LONGEST: f64 = 1200.0;

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The part of a ring where `side` is not negative; `mix(p, q, k)` is the point between.
fn clip<T: Copy>(ring: &[T], side: impl Fn(T) -> f64, mix: impl Fn(T, T, f64) -> T) -> Vec<T> {
    let mut out = Vec::with_capacity(ring.len() + 2);
    for i in 0..ring.len() {
        let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
        let (a, b) = (side(p), side(q));
        if a >= 0.0 {
            out.push(p);
        }
        if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
            out.push(mix(p, q, a / (a - b)));
        }
    }
    out
}

/// Picture size of the preview of a shot.
pub fn size(c: &Camera) -> (usize, usize) {
    let (w, h) = (f64::from(c.size.0), f64::from(c.size.1));
    let k = (LONGEST / w.max(h)).min(1.0);
    ((w * k).round() as usize, (h * k).round() as usize)
}

/// How bright the ceiling of a room is, lit by its floor.
const CEILING: f64 = 0.95;

/// How bright a face with normal `n` is: by the sun if there is one, else as in the axonometry.
fn shade(c: &Camera, n: P3) -> f64 {
    let sun = c.sun.filter(|s| s.altitude > 0.0);
    let Some(s) = sun else {
        let top = if n[2] > 0.0 { 1.0 } else { 0.6 };
        return 0.72 * n[0] * n[0] + 0.86 * n[1] * n[1] + top * n[2] * n[2];
    };
    let (alt, az) = (s.altitude.to_radians(), s.azimuth.to_radians());
    let to_sun = [
        alt.cosine() * az.sine(),
        alt.cosine() * az.cosine(),
        alt.sine(),
    ];
    let sky = 0.6 + 0.06 * n[2];
    // two walls in the shade still differ a little
    sky + 0.03 * n[1].abs() + 0.34 * dot(n, to_sun).max(0.0)
}

/// Every face of `shapes` turned to the camera, in pixels of the picture, with its shape.
pub(crate) fn seen(
    shapes: &[Shape],
    c: &Camera,
    joints: &dyn Fn(&str) -> Option<Joints>,
) -> Vec<(usize, Face)> {
    let mut out = Vec::new();
    let mut walls = Walls::new();
    for (i, s) in shapes.iter().enumerate() {
        for (part, (look, solids)) in s.parts.iter().enumerate() {
            // or what a room wears on its walls
            let wall = s.kind == Kind::Wall || s.kind == Kind::Space && s.id.level() != "site";
            let own = joints(look).filter(|_| matches!(s.kind, Kind::Wall | Kind::Slab));
            for so in solids {
                let p3 = |(q, z): (Point2, f64)| -> P3 { [q.x, q.y, z] };
                let flat = |up: bool| -> Vec<Vec<P3>> {
                    let at = |q: &Point2| p3(if up { so.high(*q) } else { so.low(*q) });
                    let rings = std::iter::once(&so.outer).chain(&so.holes);
                    rings.map(|r| r.iter().map(at).collect()).collect()
                };
                let mut add = |rings: Vec<Vec<P3>>, n: P3| {
                    // on a floor the finish tells, not lines
                    let lines = match own.filter(|_| n[2].abs() < 0.999) {
                        Some(j) => divided(&rings[0], n, j, c),
                        None => Vec::new(),
                    };
                    let ceiling = s.kind == Kind::Space && n[2] < -0.5;
                    let plane = (wall && n[2].abs() < 0.01).then(|| {
                        let whole = |v: f64, k: f64| (v * k).round() as i64;
                        let off = whole(dot(rings[0][0], n), 1.0);
                        let at = [whole(n[0], 1e3), whole(n[1], 1e3), off];
                        ((s.id.level(), look.as_str(), at), rings[0].clone())
                    });
                    let before = out.len();
                    out.extend(face(rings, n, part, c).map(|f| {
                        let shade = if ceiling { CEILING } else { f.shade };
                        (i, Face { lines, shade, ..f })
                    }));
                    if let Some((plane, ring)) = plane.filter(|_| out.len() > before) {
                        walls.entry(plane).or_default().push((before, ring));
                    }
                };
                let [down, up] = so.caps();
                add(flat(true), up);
                add(flat(false), down);
                let holes = so.holes.iter().map(|h| (h, -1.0));
                for (ring, sign) in std::iter::once((&so.outer, 1.0)).chain(holes) {
                    for k in 0..ring.len() {
                        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                        let len = (b.x - a.x).hypotenuse(b.y - a.y);
                        if len < 1e-9 {
                            continue;
                        }
                        let n = so.side(a, b).map(|v| sign * v);
                        let quad =
                            vec![p3(so.low(a)), p3(so.low(b)), p3(so.high(b)), p3(so.high(a))];
                        add(vec![quad], n);
                    }
                }
            }
        }
    }
    for faces in walls.into_values() {
        for (k, (i, ring)) in faces.iter().enumerate() {
            let Some((_, f)) = out.get_mut(*i) else {
                continue;
            };
            let others = faces.iter().enumerate().filter(|(j, _)| *j != k);
            let all = others.flat_map(|(_, (_, other))| shared(ring, other));
            f.seams = all
                .filter_map(|[a, b]| line(a, b, c).map(|l| l.0))
                .collect();
        }
    }
    out
}

/// The faces of walls in one plane, by level, look and plane: which of all faces, and its outline.
type Walls<'a> = std::collections::BTreeMap<(&'a str, &'a str, [i64; 3]), Vec<(usize, Vec<P3>)>>;

/// Where two outlines in one plane touch from either side.
fn shared(a: &[P3], b: &[P3]) -> Vec<[P3; 2]> {
    let sides = |r: &[P3]| -> Vec<(P3, P3)> {
        let next = r.iter().cycle().skip(1);
        r.iter().copied().zip(next.copied()).collect()
    };
    let less = |p: P3, q: P3| -> P3 { std::array::from_fn(|k| p[k] - q[k]) };
    let mut out = Vec::new();
    for (p, q) in sides(a) {
        let way = less(q, p);
        let long = dot(way, way).sqrt();
        if long < 1.0 {
            continue;
        }
        let u = way.map(|v| v / long);
        let off = |x: P3| {
            let d = less(x, p);
            let t = dot(d, u);
            (t, (dot(d, d) - t * t).max(0.0).sqrt())
        };
        for (r, s) in sides(b) {
            let ((t0, d0), (t1, d1)) = (off(r), off(s));
            // the other goes the other way round
            if d0.max(d1) > 0.5 || t1 >= t0 {
                continue;
            }
            let (from, to) = (t1.max(0.0), t0.min(long));
            if to - from > 1.0 {
                let at = |t: f64| -> P3 { std::array::from_fn(|k| p[k] + u[k] * t) };
                out.push([at(from), at(to)]);
            }
        }
    }
    out
}

/// Lines nearer to each other than this many pixels run into one grey.
const DENSE: f64 = 4.0;

/// The joints of a face, longer than the face itself: at multiples of their distance along it from the
/// origin, as on elevations. Where they would run together only every second, third … is there.
fn divided(ring: &[P3], n: P3, j: Joints, c: &Camera) -> Vec<[(f64, f64); 2]> {
    let flat = n[0].hypotenuse(n[1]);
    let along = [-n[1] / flat, n[0] / flat, 0.0];
    let up = [-n[0] * n[2] / flat, -n[1] * n[2] / flat, flat];
    let span = |d: P3| {
        let all = ring.iter().map(|q| dot(*q, d));
        all.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
    };
    let (u, v) = (span(along), span(up));
    let base = dot(ring[0], n);
    let at =
        |s: f64, t: f64| -> P3 { std::array::from_fn(|k| along[k] * s + up[k] * t + n[k] * base) };
    let middle = at(f64::midpoint(u.0, u.1), f64::midpoint(v.0, v.1));
    let deep = c.project(middle).2.max(NEAR);
    let pixel = c.focal / 36.0 * size(c).0 as f64 / deep;
    let mut out = Vec::new();
    for (step, (a, b), upright) in [(j.wide, u, true), (j.high, v, false)] {
        if step <= 0.0 {
            continue;
        }
        let every = step * (DENSE / (step * pixel)).ceil().max(1.0);
        for k in ((a + 1.0) / every).ceil() as i64..=((b - 1.0) / every).floor() as i64 {
            let w = every * k as f64;
            let ends = match upright {
                true => (at(w, v.0), at(w, v.1)),
                false => (at(u.0, w), at(u.1, w)),
            };
            out.extend(line(ends.0, ends.1, c).map(|l| l.0));
        }
    }
    out
}

/// The part of a line before the camera, in pixels, and how many of them a millimetre has there.
pub(crate) fn line(a: P3, b: P3, c: &Camera) -> Option<([(f64, f64); 2], f64)> {
    let (w, h) = size(c);
    let (w, h) = (w as f64, h as f64);
    let deep = |p: P3| c.project(p).2 - NEAR;
    let (da, db) = (deep(a), deep(b));
    if da <= 0.0 && db <= 0.0 {
        return None;
    }
    let cut = |k: f64| -> P3 { std::array::from_fn(|j| a[j] + (b[j] - a[j]) * k) };
    let k = da / (da - db);
    let (a, b) = match (da < 0.0, db < 0.0) {
        (true, _) => (cut(k), b),
        (_, true) => (a, cut(k)),
        _ => (a, b),
    };
    let at = |p: P3| {
        let (x, y, _) = c.project(p);
        (w / 2.0 + x * w, h / 2.0 - y * w)
    };
    let mid = (deep(a) + deep(b)) / 2.0 + NEAR;
    Some(([at(a), at(b)], c.focal / 36.0 * w / mid))
}

/// One plane face with normal `n`; `None` if it is turned away or outside the picture.
fn face(rings: Vec<Vec<P3>>, n: P3, part: usize, c: &Camera) -> Option<Face> {
    // distance of the camera from the plane, on the side the face looks to
    let off = dot(n, c.eye) - dot(n, *rings[0].first()?);
    if off <= 1e-6 {
        return None;
    }
    let (w, h) = size(c);
    let (w, h) = (w as f64, h as f64);
    let depth = |p: P3| c.project(p).2;
    let mut flat: Vec<Vec<(f64, f64)>> = Vec::new();
    for ring in &rings {
        let near = clip(
            ring,
            |p| depth(p) - NEAR,
            |p, q, k| std::array::from_fn(|j| p[j] + (q[j] - p[j]) * k),
        );
        let mut r: Vec<(f64, f64)> = near
            .iter()
            .map(|p| {
                let (x, y, _) = c.project(*p);
                (w / 2.0 + x * w, h / 2.0 - y * w)
            })
            .collect();
        let mix =
            |p: (f64, f64), q: (f64, f64), k: f64| (p.0 + (q.0 - p.0) * k, p.1 + (q.1 - p.1) * k);
        r = clip(&r, |q| q.0 + BLEED, mix);
        r = clip(&r, |q| w + BLEED - q.0, mix);
        r = clip(&r, |q| q.1 + BLEED, mix);
        r = clip(&r, |q| h + BLEED - q.1, mix);
        r.dedup();
        if r.len() > 2 {
            flat.push(r);
        } else if flat.is_empty() {
            return None;
        }
    }
    // minus one over depth is linear on the picture: n · (forward + x·right + y·up) / off
    let k = c.focal / 36.0;
    let (f, r, u) = (dot(n, c.forward), dot(n, c.right()) / k, dot(n, c.up) / k);
    let plane = (
        r / w / off,
        -u / w / off,
        (f - r / 2.0 + u * (h / w / 2.0 + c.shift)) / off,
    );
    let k = flat[0].len() as f64;
    let mid = flat[0]
        .iter()
        .fold((0.0, 0.0), |m, q| (m.0 + q.0 / k, m.1 + q.1 / k));
    Some(Face {
        rings: flat,
        depth: plane.0 * mid.0 + plane.1 * mid.1 + plane.2,
        plane,
        inverse: true,
        shade: shade(c, n),
        part,
        lines: Vec::new(),
        cuts: Vec::new(),
        seams: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_pieces_of_a_wall_share_what_lies_between_them() {
        let piece = |x0: f64, x1: f64, z0: f64, z1: f64| -> Vec<P3> {
            vec![[x0, 0.0, z0], [x1, 0.0, z0], [x1, 0.0, z1], [x0, 0.0, z1]]
        };
        // a pier, and the wall under a window beside it
        let (pier, under) = (
            piece(0.0, 500.0, 0.0, 2800.0),
            piece(500.0, 2000.0, 0.0, 900.0),
        );
        let long = |x: &[[P3; 2]]| x.iter().map(|[a, b]| (b[2] - a[2]).abs()).sum::<f64>();
        for s in [shared(&pier, &under), shared(&under, &pier)] {
            assert_eq!((s.len(), long(&s)), (1, 900.0), "{s:?}");
        }
        assert!(shared(&pier, &piece(600.0, 900.0, 0.0, 900.0)).is_empty());
    }
}
