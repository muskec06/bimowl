// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Axonometric SVG preview: an isometric view from the south-west. A depth buffer
//! tells which face is in front at every pixel; faces nobody sees are dropped, and every face
//! is painted before those that hide it.
//! Consecutive faces of one element share a `<g data-id="<element id>">` (an element can
//! appear in several groups, so `data-id`, not `id`). Coordinates are whole pixels.

use super::Shape;
use bimowl_core::model::{Point2, Project};
use std::fmt::Write;

/// Width of the drawing in pixels (height follows the model).
pub const WIDTH: f64 = 1200.0;
const MARGIN: f64 = 20.0;
/// Fewest pixels a face must show to be drawn.
const MIN_PIXELS: usize = 10;
/// A face that shows this share of itself is drawn however small it is: a row of small panes
/// makes a facade.
const MOST: f64 = 0.5;
/// How often dropping small faces may bring up others.
const PASSES: usize = 4;
/// Frames of windows and doors are drawn when this many millimetres make two pixels.
const FRAME: f64 = 60.0;
/// Faces closer than this in depth (mm) lie in one plane.
const SAME: f64 = 1.0;

/// Result of [`write`].
pub struct Preview {
    pub svg: String,
    pub elements: usize,
    pub faces: usize,
}

struct Face {
    /// Rings in screen units before scaling (outer first).
    rings: Vec<Vec<(f64, f64)>>,
    /// Depth of its middle.
    depth: f64,
    /// Depth over the screen: `a·x + b·y + c`.
    plane: (f64, f64, f64),
    shade: f64,
    /// Index of its material among the parts of the shape.
    part: usize,
}

impl Face {
    fn at(&self, x: f64, y: f64) -> f64 {
        self.plane.0 * x + self.plane.1 * y + self.plane.2
    }
}

const S2: f64 = std::f64::consts::SQRT_2;
const S6: f64 = 2.449_489_742_783_178;

fn screen(p: Point2, z: f64) -> (f64, f64) {
    ((p.x - p.y) / S2, -(p.x + p.y + 2.0 * z) / S6)
}

fn depth(p: Point2, z: f64) -> f64 {
    p.x + p.y - z
}

fn faces(s: &Shape) -> Vec<Face> {
    let mut out = Vec::new();
    let parts = s.parts.iter().enumerate();
    for (part, so) in parts.flat_map(|(i, p)| p.1.iter().map(move |so| (i, so))) {
        let cap: Vec<Vec<(f64, f64)>> = std::iter::once(&so.outer)
            .chain(&so.holes)
            .map(|r| r.iter().map(|&p| screen(p, so.z1)).collect())
            .collect();
        let n = so.outer.len().max(1) as f64;
        let c = so.outer.iter().fold(Point2::default(), |a, p| {
            Point2::new(a.x + p.x / n, a.y + p.y / n)
        });
        out.push(Face {
            rings: cap,
            depth: depth(c, so.z1),
            plane: (0.0, -S6, -3.0 * so.z1),
            shade: 1.0,
            part,
        });
        for (ring, outward) in
            std::iter::once((&so.outer, true)).chain(so.holes.iter().map(|h| (h, false)))
        {
            let k = ring.len();
            for i in 0..k {
                let (a, b) = (ring[i], ring[(i + 1) % k]);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let len = (dx * dx + dy * dy).sqrt();
                if len < 1e-9 {
                    continue;
                }
                let (nx, ny) = if outward {
                    (dy / len, -dx / len)
                } else {
                    (-dy / len, dx / len)
                };
                if nx + ny >= -1e-9 {
                    continue; // faces away from the viewer
                }
                let quad = vec![
                    screen(a, so.z0),
                    screen(b, so.z0),
                    screen(b, so.z1),
                    screen(a, so.z1),
                ];
                let m = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                out.push(Face {
                    rings: vec![quad],
                    depth: depth(m, (so.z0 + so.z1) / 2.0),
                    plane: (
                        -1.5 * S2 * (nx - ny) / (nx + ny),
                        S6 / 2.0,
                        3.0 * (nx * a.x + ny * a.y) / (nx + ny),
                    ),
                    shade: 0.72 * nx * nx + 0.86 * ny * ny,
                    part,
                });
            }
        }
    }
    out
}

/// Calls `f(pixel, x, y)` for every pixel centre the rings cover.
fn cover(rings: &[Vec<(f64, f64)>], (w, h): (usize, usize), f: &mut impl FnMut(usize, f64, f64)) {
    let ys = rings.iter().flatten().map(|p| p.1);
    let (y0, y1) = ys.fold((f64::MAX, f64::MIN), |(a, b), y| (a.min(y), b.max(y)));
    let (r0, r1) = (
        (y0 - 0.5).ceil().max(0.0) as usize,
        ((y1 - 0.5).floor().max(-1.0) + 1.0).min(h as f64) as usize,
    );
    let mut xs = Vec::new();
    for row in r0..r1 {
        let y = row as f64 + 0.5;
        xs.clear();
        for r in rings {
            for i in 0..r.len() {
                let (a, b) = (r[i], r[(i + 1) % r.len()]);
                if (a.1 <= y) != (b.1 <= y) {
                    xs.push(a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
                }
            }
        }
        xs.sort_by(f64::total_cmp);
        for pair in xs.chunks(2) {
            if let [xa, xb] = pair {
                let c0 = (xa - 0.5).ceil().max(0.0) as usize;
                let c1 = (((xb - 0.5).floor() + 1.0).max(0.0) as usize).min(w);
                for col in c0..c1 {
                    f(row * w + col, col as f64 + 0.5, y);
                }
            }
        }
    }
}

/// Twice the area of a face on the screen (outer ring).
fn area(f: &Face) -> f64 {
    let r = &f.rings[0];
    let k = r.len();
    let cross = |i: usize| r[i].0 * r[(i + 1) % k].1 - r[(i + 1) % k].0 * r[i].1;
    (0..k).map(cross).sum::<f64>().abs()
}

/// Index of the face in front at every pixel; `NONE` where there is none. Of faces in one
/// plane the largest is in front: a floor hides the tops of the walls that end in it.
fn front(faces: &[(usize, Face)], size: (usize, usize)) -> Vec<u32> {
    let mut best = vec![(f64::MAX, NONE); size.0 * size.1];
    let mut large: Vec<usize> = (0..faces.len()).collect();
    large.sort_by(|a, b| area(&faces[*b].1).total_cmp(&area(&faces[*a].1)));
    for i in large {
        let f = &faces[i].1;
        cover(&f.rings, size, &mut |px, x, y| {
            let d = f.at(x, y);
            if d < best[px].0 - SAME {
                best[px] = (d, i as u32);
            }
        });
    }
    best.into_iter().map(|b| b.1).collect()
}

const NONE: u32 = u32::MAX;

/// For every face the faces in front of it somewhere, and on how many pixels.
fn hidden(faces: &[(usize, Face)], front: &[u32], size: (usize, usize)) -> Vec<Vec<(u32, usize)>> {
    let n = faces.len();
    let mut hides: Vec<Vec<(u32, usize)>> = Vec::with_capacity(n);
    let mut seen = vec![0usize; n];
    for (i, (_, f)) in faces.iter().enumerate() {
        let mut found = Vec::new();
        cover(&f.rings, size, &mut |px, _, _| {
            let t = front[px];
            if t != NONE && t != i as u32 {
                if seen[t as usize] == 0 {
                    found.push(t);
                }
                seen[t as usize] += 1;
            }
        });
        let count = |t: u32| (t, std::mem::take(&mut seen[t as usize]));
        hides.push(found.into_iter().map(count).collect());
    }
    hides
}

/// Pixels of `i` that `t` hides.
fn part(hides: &[Vec<(u32, usize)>], i: usize, t: usize) -> usize {
    let mut v = hides[i].iter();
    v.find(|h| h.0 as usize == t).map_or(0, |h| h.1)
}

/// Cuts faces that run into each other: where two hide parts of each other, the smaller one is
/// cut along the line in which they meet, so that each piece is wholly in front or behind.
fn cut(faces: &mut Vec<(usize, Face)>, size: (usize, usize)) {
    let hides = hidden(faces, &front(faces, size), size);
    let mut lines: Vec<Vec<(f64, f64, f64)>> = vec![Vec::new(); faces.len()];
    for (i, v) in hides.iter().enumerate() {
        for &(t, k) in v {
            let t = t as usize;
            if t < i || k.min(part(&hides, t, i)) == 0 {
                continue;
            }
            let (a, b) = (&faces[i].1, &faces[t].1);
            let line = (
                a.plane.0 - b.plane.0,
                a.plane.1 - b.plane.1,
                a.plane.2 - b.plane.2,
            );
            let small = if area(a) <= area(b) { i } else { t };
            // rings with holes stay whole
            if faces[small].1.rings.len() == 1 {
                lines[small].push(line);
            }
        }
    }
    let whole = std::mem::take(faces);
    for ((shape, f), lines) in whole.into_iter().zip(lines) {
        let mut rings = vec![f.rings[0].clone()];
        for l in lines {
            rings = rings.iter().flat_map(|r| sides(r, l)).collect();
        }
        if rings.len() == 1 {
            faces.push((shape, f));
            continue;
        }
        for ring in rings {
            faces.push((
                shape,
                Face {
                    rings: vec![ring],
                    ..f
                },
            ));
        }
    }
}

/// The parts of a ring on either side of the line `a·x + b·y + c = 0`.
fn sides(ring: &[(f64, f64)], (a, b, c): (f64, f64, f64)) -> Vec<Vec<(f64, f64)>> {
    let at = |q: (f64, f64)| a * q.0 + b * q.1 + c;
    let half = |sign: f64| {
        let mut out = Vec::new();
        for i in 0..ring.len() {
            let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
            let (dp, dq) = (at(p) * sign, at(q) * sign);
            if dp >= 0.0 {
                out.push(p);
            }
            if (dp > 0.0 && dq < 0.0) || (dp < 0.0 && dq > 0.0) {
                let k = dp / (dp - dq);
                out.push((p.0 + (q.0 - p.0) * k, p.1 + (q.1 - p.1) * k));
            }
        }
        out
    };
    let mut out = vec![half(1.0), half(-1.0)];
    out.retain(|r| r.len() > 2);
    out
}

/// Painting order: a face comes before every face that hides a part of it, the farther one
/// first where that leaves a choice. Should this still go round in a circle, the face that
/// spoils the fewest pixels goes first.
fn paint_order(faces: &[(usize, Face)], front: &[u32], size: (usize, usize)) -> Vec<usize> {
    let n = faces.len();
    let hides = hidden(faces, front, size);
    // of two faces that hide parts of each other only the larger part counts
    let kept: Vec<Vec<(usize, usize)>> = (0..n)
        .map(|i| {
            let v = hides[i].iter().map(|h| (h.0 as usize, h.1));
            v.filter_map(|(t, k)| {
                let back = part(&hides, t, i);
                (k > back || (k == back && i < t)).then(|| (t, k - back))
            })
            .collect()
        })
        .collect();
    // pixels each face would spoil if it were painted now
    let mut cost = vec![0usize; n];
    for (t, k) in kept.iter().flatten() {
        cost[*t] += k.max(&1);
    }
    let mut far: Vec<usize> = (0..n).collect();
    far.sort_by(|a, b| {
        let (x, y) = (&faces[*a], &faces[*b]);
        y.1.depth.total_cmp(&x.1.depth).then(y.0.cmp(&x.0))
    });
    let mut rank = vec![0; n];
    for (r, i) in far.iter().enumerate() {
        rank[*i] = r;
    }
    let mut next: std::collections::BTreeSet<(usize, usize)> =
        (0..n).map(|i| (cost[i], rank[i])).collect();
    let mut out = Vec::with_capacity(n);
    while let Some((_, r)) = next.pop_first() {
        let i = far[r];
        out.push(i);
        for &(t, k) in &kept[i] {
            if next.remove(&(cost[t], rank[t])) {
                cost[t] -= k.max(1);
                next.insert((cost[t], rank[t]));
            }
        }
    }
    out
}

fn hex(c: [u8; 3], f: f64) -> String {
    let k = |v: u8| ((f64::from(v) * f).round().clamp(0.0, 255.0)) as u8;
    format!("#{:02x}{:02x}{:02x}", k(c[0]), k(c[1]), k(c[2]))
}

/// The faces that show, in pixels.
struct Scene {
    /// (shape index, face)
    all: Vec<(usize, Face)>,
    /// Painting order: indices into `all`.
    order: Vec<usize>,
    size: (usize, usize),
}

/// Left, top, right and bottom of the faces in screen units.
fn bounds<'a>(faces: impl Iterator<Item = &'a Face>) -> [f64; 4] {
    let none = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    let b = faces
        .flat_map(|f| f.rings.iter().flatten())
        .fold(none, |b, q| {
            [b[0].min(q.0), b[1].min(q.1), b[2].max(q.0), b[3].max(q.1)]
        });
    if b[0] > b[2] { [0.0, 0.0, 1.0, 1.0] } else { b }
}

/// Pixels per millimetre.
fn scale(b: &[f64; 4]) -> f64 {
    (WIDTH - 2.0 * MARGIN) / (b[2] - b[0]).max(1e-9)
}

/// Every face turned to the viewer, in pixels, and the size of the picture.
fn projected(shapes: &[Shape]) -> (Vec<(usize, Face)>, (usize, usize)) {
    // (shape index, face)
    let mut all: Vec<(usize, Face)> = shapes
        .iter()
        .enumerate()
        .flat_map(|(i, s)| faces(s).into_iter().map(move |f| (i, f)))
        .collect();
    let [x0, y0, x1, y1] = bounds(all.iter().map(|a| &a.1));
    let scale = scale(&[x0, y0, x1, y1]);
    let height = ((y1 - y0) * scale + 2.0 * MARGIN).ceil();
    let to_px = |q: (f64, f64)| ((q.0 - x0) * scale + MARGIN, (q.1 - y0) * scale + MARGIN);
    for (_, f) in &mut all {
        for r in &mut f.rings {
            for q in r.iter_mut() {
                *q = to_px(*q);
            }
            r.dedup();
        }
        let (a, b, c) = f.plane;
        let (a, b) = (a / scale, b / scale);
        f.plane = (
            a,
            b,
            c + a * (x0 * scale - MARGIN) + b * (y0 * scale - MARGIN),
        );
    }
    let size = (WIDTH as usize, height as usize);
    (all, size)
}

fn scene(shapes: &[Shape]) -> Scene {
    let (mut all, size) = projected(shapes);
    let count = |all: &[(usize, Face)]| {
        let mut shown = vec![0; all.len()];
        for t in front(all, size).iter().filter(|t| **t != NONE) {
            shown[*t as usize] += 1;
        }
        shown
    };
    cut(&mut all, size);
    // a face that shows fewer than MIN_PIXELS pixels, and little of itself, is noise at this
    // size; without it others show, so look again before dropping what is hidden
    for _ in 0..PASSES {
        let shown = count(&all);
        let noise = |i: usize| {
            let n = shown[i];
            n > 0 && n < MIN_PIXELS && (n as f64) < area(&all[i].1) / 2.0 * MOST
        };
        let keep: Vec<bool> = (0..all.len()).map(|i| !noise(i)).collect();
        if keep.iter().all(|k| *k) {
            break;
        }
        let mut k = keep.iter();
        all.retain(|_| k.next().is_some_and(|k| *k));
    }
    let shown = count(&all);
    let mut k = shown.iter();
    all.retain(|_| k.next().is_some_and(|n| *n > 0));
    let order = paint_order(&all, &front(&all, size), size);
    Scene { all, order, size }
}

/// The shapes as they are drawn: with frames if those are wide enough on paper.
fn drawn(g: &bimowl_geom::Geometry, level: Option<&str>, site: Vec<Shape>) -> Vec<Shape> {
    let mut shapes = super::shapes(g, level, false);
    shapes.extend(site.iter().cloned());
    if FRAME
        * scale(&bounds(
            shapes.iter().flat_map(faces).collect::<Vec<_>>().iter(),
        ))
        >= 2.0
    {
        shapes = super::shapes(g, level, true);
        shapes.extend(site);
    }
    shapes
}

/// Preview of `p` (or one level of it).
pub fn write(p: &Project, level: Option<&str>) -> Preview {
    write_geometry(p, &bimowl_geom::build(p), level, false)
}

/// Like [`write`], with the geometry given (an imported file brings its own); `site` adds
/// ground, streets and neighbours.
pub fn write_geometry(
    p: &Project,
    g: &bimowl_geom::Geometry,
    level: Option<&str>,
    site: bool,
) -> Preview {
    let around = if site { super::site(p, g) } else { Vec::new() };
    let shapes = drawn(g, level, around);
    let Scene { all, order, size } = scene(&shapes);
    let height = size.1;
    let mut fills: Vec<String> = Vec::new();
    let mut body = String::new();
    let mut drawn = std::collections::BTreeSet::new();
    let mut open: Option<usize> = None;
    for (i, f) in order.iter().map(|k| &all[*k]) {
        let s = &shapes[*i];
        if open != Some(*i) {
            if open.is_some() {
                body += "</g>\n";
            }
            let _ = write!(body, "<g data-id=\"{}\">", s.id.as_str());
            open = Some(*i);
            drawn.insert(*i);
        }
        let fill = hex(p.types.finish(&s.parts[f.part].0).colour, f.shade);
        let c = fills.iter().position(|x| *x == fill).unwrap_or_else(|| {
            fills.push(fill);
            fills.len() - 1
        });
        let _ = write!(body, "<path class=\"f{c}\" d=\"");
        for r in &f.rings {
            let mut last = (i64::MIN, i64::MIN);
            let mut k = 0;
            for q in r {
                let q = (q.0.round() as i64, q.1.round() as i64);
                if q == last {
                    continue;
                }
                if k == 0 {
                    let _ = write!(body, "M{} {}l", q.0, q.1);
                } else {
                    // relative steps: short numbers, sign doubles as separator
                    let (dx, dy) = (q.0 - last.0, q.1 - last.1);
                    let sep = if k > 1 && dx >= 0 { " " } else { "" };
                    let _ = write!(body, "{sep}{dx}{}{dy}", if dy >= 0 { " " } else { "" });
                }
                last = q;
                k += 1;
            }
            body.push('z');
        }
        body += "\"/>";
    }
    if open.is_some() {
        body += "</g>\n";
    }
    let (n_el, n_f) = (drawn.len(), all.len());
    let mut style = String::new();
    for (k, f) in fills.iter().enumerate() {
        let _ = write!(style, ".f{k}{{fill:{f}}}");
    }
    let title = p.name.replace(['<', '>', '&'], "");
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {height}\" width=\"{w}\" height=\"{height}\">\n<title>{title}{}</title>\n<style>{style}</style>\n<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n<g stroke=\"#3a3a3a\" stroke-width=\"0.4\" stroke-linejoin=\"round\" fill-rule=\"evenodd\">\n{body}</g>\n</svg>\n",
        level.map_or(String::new(), |l| format!(" {l}")),
        w = WIDTH,
    );
    Preview {
        svg,
        elements: n_el,
        faces: n_f,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{FsLoader, load};

    /// Pixels whose painted face is not the one in front; those of them with no right pixel
    /// `STRIP` or less to the left or right; and all painted pixels.
    fn wrong(example: &str, around: bool) -> [usize; 3] {
        let path = format!(
            "{}/../../examples/{example}/main.bimowl",
            env!("CARGO_MANIFEST_DIR")
        );
        let p = load(&path, &FsLoader).0.unwrap();
        let g = bimowl_geom::build(&p);
        let site = if around {
            crate::site(&p, &g)
        } else {
            Vec::new()
        };
        let Scene { all, order, size } = scene(&drawn(&g, None, site));
        let mut painted = vec![NONE; size.0 * size.1];
        for i in order {
            cover(&all[i].1.rings, size, &mut |px, _, _| {
                painted[px] = i as u32
            });
        }
        let want = front(&all, size);
        let bad: Vec<usize> = (0..want.len())
            .filter(|k| want[*k] != painted[*k])
            .collect();
        let right = |k: usize| want.get(k).is_some_and(|w| *w == painted[k]);
        let wide = |k: &&usize| !(1..=STRIP).any(|d| right(**k + d) || right(k.wrapping_sub(d)));
        [
            bad.len(),
            bad.iter().filter(wide).count(),
            want.iter().filter(|t| **t != NONE).count(),
        ]
    }

    /// Pixels whose colour is not that of the full picture, without anything left out, and all
    /// pixels of it.
    fn lost(example: &str) -> [usize; 2] {
        let dir = format!("{}/../../examples/{example}", env!("CARGO_MANIFEST_DIR"));
        let p = load(&format!("{dir}/main.bimowl"), &FsLoader).0.unwrap();
        let g = bimowl_geom::build(&p);
        let shapes = drawn(&g, None, crate::site(&p, &g));
        let colours = |all: &[(usize, Face)], front: Vec<u32>| -> Vec<Option<String>> {
            let look = |f: &(usize, Face)| {
                let finish = p.types.finish(&shapes[f.0].parts[f.1.part].0);
                hex(finish.colour, f.1.shade)
            };
            let looks: Vec<String> = all.iter().map(look).collect();
            let at = |t: &u32| looks.get(*t as usize).cloned();
            front.iter().map(at).collect()
        };
        let (every, size) = projected(&shapes);
        let want = colours(&every, front(&every, size));
        let kept = scene(&shapes).all;
        let got = colours(&kept, front(&kept, size));
        let differ = want.iter().zip(&got).filter(|(a, b)| a != b).count();
        [differ, want.iter().flatten().count()]
    }

    const STRIP: usize = 4;

    /// Small faces are left out, but never a piece of the building.
    #[test]
    fn leaving_out_small_faces_does_not_show() {
        let seen = ["house", "residential-6", "tower-30"].map(lost);
        assert!(
            seen.iter().all(|[bad, all]| bad * 1000 <= *all),
            "differ, all: {seen:?}"
        );
    }

    /// What is left are edges, where a pixel can belong to either face.
    #[test]
    fn the_painted_picture_is_what_the_viewer_sees() {
        let seen =
            [false, true].map(|s| ["house", "residential-6", "tower-30"].map(|m| wrong(m, s)));
        let fine = |[bad, wide, all]: &[usize; 3]| bad * 1000 <= *all && *wide == 0;
        assert!(
            seen.iter().flatten().all(fine),
            "wrong, wide, all: {seen:?}"
        );
    }
}
