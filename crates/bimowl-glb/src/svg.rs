// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Axonometric SVG preview: an isometric view from the south-west. A depth buffer
//! tells which face is in front at every pixel; faces nobody sees are dropped, and every face
//! is painted before those that hide it.
//! Consecutive faces of one element share a `<g data-id="<element id>">` (an element can
//! appear in several groups, so `data-id`, not `id`). Coordinates are whole pixels.

use super::{Shape, Solid, view};
use bimowl_core::math::Exact;
use bimowl_core::model::{Kind, Mood, Point2, Project};
use bimowl_geom::shots::{Camera, P3};
use bimowl_geom::site::AROUND;
use std::fmt::Write;

/// Width of the drawing in pixels (height follows the model).
pub const WIDTH: f64 = 1200.0;
const MARGIN: f64 = 20.0;
/// Fewest pixels a face must show to be drawn.
const MIN_PIXELS: usize = 10;
/// A face that shows this share of itself is drawn however small it is: a row of small panes
/// makes a facade.
const MOST: f64 = 0.5;
/// How often to look again after dropping small faces, and after cutting.
const PASSES: usize = 2;
/// Frames of windows and doors are drawn when this many millimetres make two pixels.
const FRAME: f64 = 60.0;
/// One wrong pixel in this many is not worth another look.
const FEW: usize = 10_000;
/// Faces closer than this in depth (mm) lie in one plane.
const SAME: f64 = 1.0;
/// Behind the building in a shot.
const SKY: &str = "#dfe9f2";

/// Result of [`write`].
pub struct Preview {
    pub svg: String,
    pub elements: usize,
    pub faces: usize,
}

pub(crate) struct Face {
    /// Rings in screen units before scaling (outer first).
    pub rings: Vec<Vec<(f64, f64)>>,
    /// Depth of its middle.
    pub depth: f64,
    /// Depth over the screen: `a·x + b·y + c`.
    pub plane: (f64, f64, f64),
    /// `plane` gives minus one over the depth, as in a perspective.
    pub inverse: bool,
    pub shade: f64,
    /// Index of its material among the parts of the shape.
    pub part: usize,
    /// Joints of its boards or panels, which may reach beyond it.
    pub lines: Vec<[(f64, f64); 2]>,
    /// Along these it was cut to be painted in order; no edge of it shows there.
    pub cuts: Vec<Line>,
    /// Parts of its edges beyond which a face of the same wall goes on in one plane with it.
    pub seams: Vec<[(f64, f64); 2]>,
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

/// Depth over the screen of the upper face, which may lean.
fn top(so: &Solid) -> (f64, f64, f64) {
    let Some((_, g)) = so.lean else {
        return (0.0, -S6, -3.0 * so.z1);
    };
    // its height is z + s (x + y) + d (x - y)
    let z = so.z1 + so.lift(Point2::default());
    let (s, d) = ((g.x + g.y) / 2.0, (g.x - g.y) / 2.0);
    let k = (1.0 - s) / (1.0 + 2.0 * s);
    (-S2 * d * (2.0 * k + 1.0), -S6 * k, -z * (2.0 * k + 1.0))
}

type Corners = Vec<(Point2, f64)>;

/// The faces of a prism on its side that are turned to the viewer.
fn lying(so: &Solid, part: usize, out: &mut Vec<Face>) {
    let ring = &so.outer;
    let [down, up] = so.caps();
    let mut all: Vec<([f64; 3], Corners)> = vec![
        (down, ring.iter().map(|q| so.low(*q)).collect()),
        (up, ring.iter().map(|q| so.high(*q)).collect()),
    ];
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        all.push((
            so.side(a, b),
            vec![so.low(a), so.low(b), so.high(b), so.high(a)],
        ));
    }
    for ([nx, ny, nz], corners) in all {
        let m = nx + ny - nz;
        if m >= -1e-9 {
            continue;
        }
        let k = corners.len() as f64;
        let mid = corners.iter().fold((Point2::default(), 0.0), |c, q| {
            let at = Point2::new(c.0.x + q.0.x / k, c.0.y + q.0.y / k);
            (at, c.1 + q.1 / k)
        });
        let (a, z) = corners[0];
        out.push(Face {
            rings: vec![corners.iter().map(|q| screen(q.0, q.1)).collect()],
            depth: depth(mid.0, mid.1),
            plane: (
                -1.5 * S2 * (nx - ny) / m,
                S6 * (((nx + ny) / 2.0 + nz) / m),
                3.0 * (nx * a.x + ny * a.y + nz * z) / m,
            ),
            inverse: false,
            shade: 0.72 * nx * nx + 0.86 * ny * ny + if nz > 0.0 { 1.0 } else { 0.6 } * nz * nz,
            part,
            lines: Vec::new(),
            cuts: Vec::new(),
            seams: Vec::new(),
        });
    }
}

fn faces(s: &Shape) -> Vec<Face> {
    let mut out = Vec::new();
    let parts = s.parts.iter().enumerate();
    for (part, so) in parts.flat_map(|(i, p)| p.1.iter().map(move |so| (i, so))) {
        if so.laid.is_some() {
            lying(so, part, &mut out);
            continue;
        }
        let cap: Vec<Vec<(f64, f64)>> = std::iter::once(&so.outer)
            .chain(&so.holes)
            .map(|r| {
                let up = r.iter().map(|&p| so.high(p));
                up.map(|(p, z)| screen(p, z)).collect()
            })
            .collect();
        let n = so.outer.len().max(1) as f64;
        let c = so.outer.iter().fold(Point2::default(), |a, p| {
            Point2::new(a.x + p.x / n, a.y + p.y / n)
        });
        out.push(Face {
            rings: cap,
            depth: depth(so.high(c).0, so.high(c).1),
            plane: top(so),
            inverse: false,
            shade: 1.0,
            part,
            lines: Vec::new(),
            cuts: Vec::new(),
            seams: Vec::new(),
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
                let n = so.side(a, b);
                let [nx, ny, nz] = if outward { n } else { n.map(|v| -v) };
                let m = nx + ny - nz;
                if m >= -1e-9 {
                    continue; // faces away from the viewer
                }
                let quad = [so.low(a), so.low(b), so.high(b), so.high(a)]
                    .map(|(q, z)| screen(q, z))
                    .to_vec();
                let mid = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                let half = {
                    let (a, b) = (so.over(a), so.over(b));
                    let up = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                    Point2::new((mid.x + up.x) / 2.0, (mid.y + up.y) / 2.0)
                };
                out.push(Face {
                    rings: vec![quad],
                    depth: depth(
                        half,
                        (so.z0 + so.z1) / 2.0
                            + so.lift(mid) * if so.level_foot { 0.5 } else { 1.0 },
                    ),
                    plane: (
                        -1.5 * S2 * (nx - ny) / m,
                        S6 * (((nx + ny) / 2.0 + nz) / m),
                        3.0 * (nx * a.x + ny * a.y + nz * so.low(a).1) / m,
                    ),
                    inverse: false,
                    shade: 0.72 * nx * nx
                        + 0.86 * ny * ny
                        + if nz > 0.0 { 1.0 } else { 0.6 } * nz * nz,
                    part,
                    lines: Vec::new(),
                    cuts: Vec::new(),
                    seams: Vec::new(),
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
            let same = if f.inverse { SAME * d * d } else { SAME };
            if d < best[px].0 - same {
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
    let mut lines: Vec<Vec<Line>> = vec![Vec::new(); faces.len()];
    for (i, v) in hides.iter().enumerate() {
        for &(t, k) in v {
            let t = t as usize;
            if t < i || k.min(part(&hides, t, i)) == 0 {
                continue;
            }
            let (a, b) = (&faces[i].1, &faces[t].1);
            let line = meet(a, b);
            let small = if area(a) <= area(b) { i } else { t };
            lines[small].push(line);
        }
    }
    split(faces, lines);
}

/// A line `a·x + b·y + c = 0` on the picture.
pub(crate) type Line = (f64, f64, f64);

/// Cuts every face along its lines.
fn split(faces: &mut Vec<(usize, Face)>, lines: Vec<Vec<Line>>) {
    let whole = std::mem::take(faces);
    for ((shape, f), lines) in whole.into_iter().zip(lines) {
        let mut pieces = vec![f.rings.clone()];
        let cuts: Vec<Line> = f.cuts.iter().chain(&lines).copied().collect();
        for l in lines {
            pieces = pieces.iter().flat_map(|r| halves(r, l)).collect();
        }
        if pieces.len() == 1 {
            faces.push((shape, f));
            continue;
        }
        faces.extend(pieces.into_iter().map(|rings| {
            let (lines, cuts, seams) = (f.lines.clone(), cuts.clone(), f.seams.clone());
            (
                shape,
                Face {
                    rings,
                    lines,
                    cuts,
                    seams,
                    ..f
                },
            )
        }));
    }
}

/// Where the picture is still wrong the painted face goes through the one that should be seen,
/// or is part of a circle of faces: cuts it there. Whether there was anything to cut.
fn repair(all: &mut Vec<(usize, Face)>, order: &[usize], size: (usize, usize)) -> bool {
    let mut painted = vec![NONE; size.0 * size.1];
    for i in order {
        cover(&all[*i].1.rings, size, &mut |px, _, _| {
            painted[px] = *i as u32
        });
    }
    let mut wrong: std::collections::BTreeMap<(u32, u32), usize> = Default::default();
    for (want, got) in front(all, size).into_iter().zip(painted) {
        if want != got && want != NONE && got != NONE {
            *wrong.entry((got, want)).or_default() += 1;
        }
    }
    wrong.retain(|_, n| *n >= MIN_PIXELS);
    if wrong.values().sum::<usize>() * FEW < size.0 * size.1 {
        return false;
    }
    let mut lines: Vec<Vec<Line>> = vec![Vec::new(); all.len()];
    for (got, want) in wrong.into_keys() {
        let line = meet(&all[got as usize].1, &all[want as usize].1);
        // cut whichever the line goes through
        for i in [got as usize, want as usize] {
            if halves(&all[i].1.rings, line).len() > 1 {
                lines[i].push(line);
                break;
            }
        }
    }
    let any = lines.iter().any(|l| !l.is_empty());
    split(all, lines);
    any
}

/// Where the planes of two faces meet.
fn meet(a: &Face, b: &Face) -> Line {
    (
        a.plane.0 - b.plane.0,
        a.plane.1 - b.plane.1,
        a.plane.2 - b.plane.2,
    )
}

/// The parts of a face on either side of a line, holes included; slivers are left out.
fn halves(rings: &[Vec<(f64, f64)>], line: Line) -> Vec<Vec<Vec<(f64, f64)>>> {
    let mut out: Vec<Vec<Vec<(f64, f64)>>> = vec![Vec::new(), Vec::new()];
    for (k, r) in rings.iter().enumerate() {
        for (half, part) in out.iter_mut().zip(sides(r, line)) {
            // the outer ring comes first; without it there is no half
            if part.len() > 2 && (k == 0 || !half.is_empty()) {
                half.push(part);
            }
        }
    }
    let far = |half: &Vec<Vec<(f64, f64)>>| {
        let l = line.0.hypotenuse(line.1).max(1e-300);
        let off = |q: &(f64, f64)| (line.0 * q.0 + line.1 * q.1 + line.2).abs() / l;
        half.first()
            .is_some_and(|r| r.iter().any(|q| off(q) > 0.25))
    };
    out.retain(far);
    if out.len() == 2 {
        out
    } else {
        vec![rings.to_vec()]
    }
}

/// The parts of a ring on either side of the line, either of which may be empty.
fn sides(ring: &[(f64, f64)], (a, b, c): Line) -> [Vec<(f64, f64)>; 2] {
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
    [half(1.0), half(-1.0)]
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
    /// From this one on the faces of `all` are of glass one looks through.
    clear: usize,
    light: Light,
}

/// In what light a picture is painted.
#[derive(Clone, Copy, Default)]
struct Light {
    mood: Mood,
    /// Seen from a room.
    inside: bool,
}

impl Light {
    /// What is behind everything.
    fn sky(self) -> &'static str {
        match self.mood {
            Mood::Day => SKY,
            Mood::Dusk => "#3d4a66",
            Mood::Overcast => "#d3d7da",
        }
    }

    /// The colour of a face of `s`; `pane`: of glass.
    fn colour(self, s: &Shape, look: &str, colour: [u8; 3], shade: f64, pane: bool) -> String {
        if look == "light" {
            // it gives the light
            return hex([255, 245, 228], 1.0);
        }
        let toned = |t: [f64; 3], f: f64| {
            let k = |i: usize| (f64::from(colour[i]) * t[i]).round().clamp(0.0, 255.0) as u8;
            hex([k(0), k(1), k(2)], f)
        };
        let out = s.id.level() == "site";
        match self.mood {
            Mood::Day => hex(colour, shade),
            Mood::Overcast => toned([0.94, 0.96, 0.98], 0.25 + 0.75 * shade),
            // lamps are on: warm in the rooms, and the windows shine
            Mood::Dusk if look == "shade" => hex(colour, 0.5 + 0.5 * shade),
            Mood::Dusk if pane && !self.inside && !out => hex([255, 210, 140], 0.6 + 0.4 * shade),
            Mood::Dusk if self.inside && pane => toned([0.35, 0.4, 0.55], shade),
            Mood::Dusk if self.inside && !out => toned([0.97, 0.89, 0.77], shade),
            Mood::Dusk => toned([0.42, 0.46, 0.6], shade),
        }
    }
}

impl Scene {
    /// With faces of glass, each painted after as much as possible of what is behind it and before what stands
    /// in front.
    fn glazed(mut self, mut glass: Vec<(usize, Face)>) -> Scene {
        glass.sort_by(|a, b| b.1.depth.total_cmp(&a.1.depth).then(a.0.cmp(&b.0)));
        let front = front(&self.all, self.size);
        let mut place = vec![0; self.all.len()];
        for (k, i) in self.order.iter().enumerate() {
            place[*i] = k;
        }
        let n = self.order.len();
        let mut after: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        for (i, f) in glass {
            // pixels that are wrong if it is painted before the k-th face of the order
            let mut wrong = vec![0i64; n + 2];
            let mut seen = 0;
            cover(&f.rings, self.size, &mut |px, x, y| {
                let Some((_, t)) = self.all.get(front[px] as usize) else {
                    seen += 1;
                    return;
                };
                let k = place[front[px] as usize];
                if f.at(x, y) < t.at(x, y) {
                    seen += 1;
                    wrong[0] += 1;
                    wrong[k + 1] -= 1;
                } else {
                    wrong[k + 1] += 1;
                }
            });
            if seen < MIN_PIXELS {
                continue;
            }
            let mut sum = 0;
            let all = (0..=n).map(|k| {
                sum += wrong[k];
                (sum, k)
            });
            let at = all.min_by_key(|x| (x.0, n - x.1)).map_or(n, |x| x.1);
            self.all.push((i, f));
            after[at].push(self.all.len() - 1);
        }
        let old = std::mem::take(&mut self.order);
        for (k, more) in after.into_iter().enumerate() {
            self.order.extend(more);
            self.order.extend(old.get(k));
        }
        self
    }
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
    arrange(projected(shapes))
}

/// Leaves out what does not show, cuts what runs into each other and finds the painting order.
fn arrange((mut all, size): (Vec<(usize, Face)>, (usize, usize))) -> Scene {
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
    let mut order = paint_order(&all, &front(&all, size), size);
    for _ in 0..PASSES {
        if !repair(&mut all, &order, size) {
            break;
        }
        order = paint_order(&all, &front(&all, size), size);
    }
    let clear = all.len();
    Scene {
        all,
        order,
        size,
        clear,
        light: Light::default(),
    }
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
    let mut around = if site { super::site(p, g) } else { Vec::new() };
    around.retain(|s| s.id.name() != AROUND);
    let shapes = drawn(g, level, around);
    let part = level.map_or(String::new(), |l| format!(" {l}"));
    paint(p, &shapes, scene(&shapes), &part, "#ffffff")
}

/// What a camera sees, in the order in which it is painted.
struct Sight {
    shapes: Vec<Shape>,
    solid: Vec<(usize, Face)>,
    /// Glass one looks through.
    clear: Vec<(usize, Face)>,
    inside: bool,
}

/// What is in the picture of a shot: shapes with the share of it that each takes, panes one looks through
/// left out. Lamps of a ceiling and what rooms wear have the names of their rooms.
pub fn shares(
    p: &Project,
    g: &bimowl_geom::Geometry,
    c: &Camera,
) -> Vec<(bimowl_core::model::ElementId, Kind, f64)> {
    let s = sight(p, g, c);
    let size = view::size(c);
    let mut pixels = vec![0usize; s.shapes.len()];
    for px in front(&s.solid, size) {
        if let Some((i, _)) = s.solid.get(px as usize) {
            pixels[*i] += 1;
        }
    }
    let all = (size.0 * size.1) as f64;
    let seen = s.shapes.into_iter().zip(pixels).filter(|x| x.1 > 0);
    seen.map(|(s, n)| (s.id, s.kind, n as f64 / all)).collect()
}

/// Preview of a shot: the building on its site as its camera sees it, without shadows.
pub fn write_shot(p: &Project, g: &bimowl_geom::Geometry, c: &Camera) -> Preview {
    let s = sight(p, g, c);
    let mut scene = arrange((s.solid, view::size(c))).glazed(s.clear);
    scene.light = Light {
        mood: c.mood,
        inside: s.inside,
    };
    let sky = scene.light.sky();
    paint(p, &s.shapes, scene, &format!(" {}", c.name), sky)
}

fn sight(p: &Project, g: &bimowl_geom::Geometry, c: &Camera) -> Sight {
    let mut shapes = super::shapes(g, None, true);
    shapes.extend(super::lamps(p, g, None));
    // an imported file says itself what is round it
    shapes.extend(match g.land.is_empty() && g.site.is_empty() {
        true => super::site(&p.on_ground(), g),
        false => super::site(p, g),
    });
    // from inside the floors and walls as the rooms wear them
    let inside = indoors(g, c);
    if let Some(level) = inside {
        let mut worn = Vec::new();
        super::finishes(p, g, &mut worn);
        shapes.extend(worn.into_iter().filter(|s| s.id.level() == level));
    }
    // one looks through the glass of a guard, and from a room out of its windows
    let glass = |x: &(usize, Face)| {
        let s: &Shape = &shapes[x.0];
        let pane = match s.kind {
            Kind::Railing => true,
            Kind::Window | Kind::Door | Kind::Wall => inside.is_some(),
            _ => false,
        };
        pane && p.types.finish(&s.parts[x.1.part].0).opacity < 1.0
    };
    let joints = |look: &str| p.types.finish(look).joints;
    // the sun does not shine through walls, and the floor lights the ceiling
    let c = &Camera {
        sun: c.sun.filter(|_| inside.is_none()),
        ..c.clone()
    };
    let (clear, solid) = view::seen(&shapes, c, &joints).into_iter().partition(glass);
    Sight {
        inside: inside.is_some(),
        shapes,
        solid,
        clear,
    }
}

/// The level of the room a camera stands in.
fn indoors<'a>(g: &'a bimowl_geom::Geometry, c: &Camera) -> Option<&'a str> {
    let rooms = g.items.iter().filter(|i| i.kind == Kind::Space);
    let on = rooms.filter(|i| {
        i.solids.iter().any(|s| {
            let bimowl_geom::Profile::Polygon { outer, .. } = &s.profile else {
                return false;
            };
            let at = Point2::new(c.eye[0], c.eye[1]);
            (s.z0..s.z1).contains(&c.eye[2]) && bimowl_geom::poly::inside(at, outer)
        })
    });
    on.map(|i| i.id.level()).next()
}

/// One side of the building straight on, on paper of a colour, and what it shows in mm: width, height.
pub fn write_side(
    p: &Project,
    g: &bimowl_geom::Geometry,
    from: bimowl_core::model::Look,
    paper: &str,
) -> Option<(Preview, (f64, f64))> {
    let (c, wide, high) = bimowl_geom::shots::straight(p, g, from)?;
    let shapes = super::shapes(g, None, true);
    let scene = arrange((view::seen(&shapes, &c, &|_| None), view::size(&c)));
    let seen = paint(p, &shapes, scene, &format!(" {}", c.name), paper);
    Some((seen, (wide, high)))
}

/// The building faint and the pipes that nobody wrote over it, whatever stands before them: all of it
/// or one level from its corner, or as the camera of a shot sees it.
pub fn write_services(
    p: &Project,
    g: &bimowl_geom::Geometry,
    level: Option<&str>,
    c: Option<&Camera>,
) -> Preview {
    let warm = super::services::radiators(p);
    let (shapes, scene, part) = match c {
        Some(c) => {
            let mut shapes = super::shapes(g, None, true);
            warm(&mut shapes);
            let scene = arrange((view::seen(&shapes, c, &|_| None), view::size(c)));
            (shapes, scene, format!(" {}", c.name))
        }
        None => {
            let mut shapes = drawn(g, level, Vec::new());
            warm(&mut shapes);
            let scene = scene(&shapes);
            (
                shapes,
                scene,
                level.map_or(String::new(), |l| format!(" {l}")),
            )
        }
    };
    let [x0, y0, x1, y1] = bounds(shapes.iter().flat_map(faces).collect::<Vec<_>>().iter());
    let k = scale(&[x0, y0, x1, y1]);
    // two ends in pixels and how many of them a millimetre has there
    let ends = |a: P3, b: P3| -> Option<([(f64, f64); 2], f64)> {
        match c {
            Some(c) => view::line(a, b, c),
            None => {
                let at = |q: P3| {
                    let q = screen(Point2::new(q[0], q[1]), q[2]);
                    ((q.0 - x0) * k + MARGIN, (q.1 - y0) * k + MARGIN)
                };
                Some(([at(a), at(b)], k))
            }
        }
    };
    let mut over = String::from("<g fill=\"none\" stroke-linecap=\"round\">\n");
    let mut all = bimowl_pipes::parts(p, g);
    all.retain(|x| level.is_none_or(|l| x.level == l));
    // the thick ones below
    all.sort_by(|a, b| b.diameter.total_cmp(&a.diameter));
    for x in &all {
        let up = super::services::floor(p, x);
        let lines = x.lines.iter();
        let lines =
            lines.filter_map(|[(a, za), (b, zb)]| ends([a.x, a.y, up + za], [b.x, b.y, up + zb]));
        let (mut d, mut wide) = (String::new(), 0.0f64);
        for ([a, b], mm) in lines {
            let _ = write!(d, "M{:.1} {:.1}L{:.1} {:.1}", a.0, a.1, b.0, b.1);
            wide = wide.max(mm * x.diameter);
        }
        if !d.is_empty() {
            let (id, colour) = (x.id.as_str(), hex(super::services::colour(x), 1.0));
            let wide = wide.clamp(1.6, 14.0);
            let _ = writeln!(
                over,
                "<path data-id=\"{id}\" stroke=\"{colour}\" stroke-width=\"{wide:.1}\" d=\"{d}\"/>"
            );
        }
    }
    over += "</g>\n";
    let mut seen = painted(p, &shapes, scene, &part, "#ffffff", Some(&over));
    seen.elements += all.len();
    seen
}

fn paint(p: &Project, shapes: &[Shape], scene: Scene, part: &str, paper: &str) -> Preview {
    painted(p, shapes, scene, part, paper, None)
}

/// The edges of a face, without those where it was cut and where its wall goes on.
fn edges(f: &Face) -> Vec<[(f64, f64); 2]> {
    let cut = |q: (f64, f64), l: &Line| {
        let long = l.0.hypotenuse(l.1).max(1e-300);
        (l.0 * q.0 + l.1 * q.1 + l.2).abs() / long < 0.1
    };
    let all = f.rings.iter().flat_map(|r| {
        let next = r.iter().cycle().skip(1);
        r.iter().copied().zip(next.copied())
    });
    let own = all.filter(|(a, b)| !f.cuts.iter().any(|l| cut(*a, l) && cut(*b, l)));
    own.flat_map(|(a, b)| left([a, b], &f.seams)).collect()
}

/// What is left of an edge without the seams that lie on it.
fn left([a, b]: [(f64, f64); 2], seams: &[[(f64, f64); 2]]) -> Vec<[(f64, f64); 2]> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = dx.hypotenuse(dy);
    if long < 1e-9 {
        return Vec::new();
    }
    let (ux, uy) = (dx / long, dy / long);
    let off = |q: (f64, f64)| ((q.0 - a.0) * uy - (q.1 - a.1) * ux).abs();
    let along = |q: (f64, f64)| (q.0 - a.0) * ux + (q.1 - a.1) * uy;
    let mut parts: Vec<(f64, f64)> = vec![(0.0, long)];
    for [s, e] in seams.iter().filter(|x| x.iter().all(|q| off(*q) < 0.2)) {
        let (s, e) = (along(*s), along(*e));
        let (s, e) = (s.min(e) - 0.2, s.max(e) + 0.2);
        parts = parts
            .into_iter()
            .flat_map(|(a, b)| [(a, b.min(s)), (a.max(e), b)])
            .filter(|(a, b)| b - a > 0.3)
            .collect();
    }
    let at = |t: f64| (a.0 + ux * t, a.1 + uy * t);
    parts.into_iter().map(|(s, e)| [at(s), at(e)]).collect()
}

/// The parts of a line in a face, its holes left out.
fn within([a, b]: [(f64, f64); 2], rings: &[Vec<(f64, f64)>]) -> Vec<[(f64, f64); 2]> {
    let way = (b.0 - a.0, b.1 - a.1);
    let side = |q: (f64, f64)| way.0 * (q.1 - a.1) - way.1 * (q.0 - a.0);
    let long = (way.0 * way.0 + way.1 * way.1).max(1e-9);
    let mut cuts = Vec::new();
    for r in rings {
        for k in 0..r.len() {
            let (p, q) = (r[k], r[(k + 1) % r.len()]);
            let (s, t) = (side(p), side(q));
            if (s < 0.0) != (t < 0.0) {
                let m = s / (s - t);
                let x = (p.0 + (q.0 - p.0) * m, p.1 + (q.1 - p.1) * m);
                cuts.push(((x.0 - a.0) * way.0 + (x.1 - a.1) * way.1) / long);
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    let at = |t: f64| (a.0 + way.0 * t, a.1 + way.1 * t);
    let parts = cuts.as_chunks::<2>().0.iter();
    let parts = parts.map(|[s, e]| (s.max(0.0), e.min(1.0)));
    parts
        .filter(|(s, e)| e > s)
        .map(|(s, e)| [at(s), at(e)])
        .collect()
}

/// With something `over` it, it is faint.
fn painted(
    p: &Project,
    shapes: &[Shape],
    scene: Scene,
    part: &str,
    paper: &str,
    over: Option<&str>,
) -> Preview {
    let Scene {
        all,
        order,
        size,
        clear,
        light,
    } = scene;
    let (width, height) = size;
    let mut fills: Vec<String> = Vec::new();
    let mut body = String::new();
    let mut drawn = std::collections::BTreeSet::new();
    let mut open: Option<usize> = None;
    for (k, (i, f)) in order.iter().map(|k| (*k, &all[*k])) {
        let s = &shapes[*i];
        if open != Some(*i) {
            if open.is_some() {
                body += "</g>\n";
            }
            let _ = write!(body, "<g data-id=\"{}\">", s.id.as_str());
            open = Some(*i);
            drawn.insert(*i);
        }
        let look = &s.parts[f.part].0;
        let fill = match over {
            Some(_) => hex(super::services::faint(p, look), 0.7 + 0.3 * f.shade),
            None => {
                let finish = p.types.finish(look);
                let pane = finish.opacity < 1.0 && s.kind != Kind::Railing;
                light.colour(s, look, finish.colour, f.shade, pane)
            }
        };
        let stroke = match k < clear {
            true => fill.clone(),
            false => "none".into(),
        };
        let fill = match k < clear {
            true => fill,
            false => format!(
                "{fill};fill-opacity:{:.2}",
                p.types.finish(look).opacity.min(0.35)
            ),
        };
        let c = fills.iter().position(|x| *x == fill).unwrap_or_else(|| {
            fills.push(fill);
            fills.len() - 1
        });
        // leaves have no edges
        let soft = s.kind == Kind::Space && s.id.name().starts_with("tree.");
        let whole = f.cuts.is_empty() && f.seams.is_empty();
        let _ = match whole && !soft {
            true => write!(body, "<path class=\"f{c}\" d=\""),
            false => write!(
                body,
                "<path class=\"f{c}\" stroke=\"{stroke}\" stroke-width=\".9\" d=\""
            ),
        };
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
        if !whole && !soft {
            let mut d = String::new();
            for [a, b] in edges(f) {
                let _ = write!(d, "M{:.0} {:.0}L{:.0} {:.0}", a.0, a.1, b.0, b.1);
            }
            if !d.is_empty() {
                let _ = write!(body, "<path d=\"{d}\"/>");
            }
        }
        let mut d = String::new();
        for l in &f.lines {
            for [a, b] in within(*l, &f.rings) {
                let _ = write!(d, "M{:.0} {:.0}L{:.0} {:.0}", a.0, a.1, b.0, b.1);
            }
        }
        if !d.is_empty() {
            let _ = write!(
                body,
                "<path fill=\"none\" stroke-opacity=\".55\" d=\"{d}\"/>"
            );
        }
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
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {height}\" width=\"{w}\" height=\"{height}\">\n<title>{title}{}</title>\n<style>{style}</style>\n<rect width=\"100%\" height=\"100%\" fill=\"{paper}\"/>\n<g stroke=\"{line}\" stroke-width=\"0.4\" stroke-linejoin=\"round\" fill-rule=\"evenodd\">\n{body}</g>\n{over}</svg>\n",
        part,
        line = if over.is_some() { "#b4b4b4" } else { "#3a3a3a" },
        over = over.unwrap_or_default(),
        w = width,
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
        let site = if around { nearby(&p, &g) } else { Vec::new() };
        check(scene(&drawn(&g, None, site)))
    }

    #[test]
    fn the_evening_is_dark_outside_and_warm_within() {
        let shape = |level: &str, kind: Kind| Shape {
            id: bimowl_core::model::ElementId::new(level, kind, "x"),
            kind,
            parts: Vec::new(),
        };
        let (wall, window) = (shape("L00", Kind::Wall), shape("L00", Kind::Window));
        let water = shape("site", Kind::Space);
        let light = |mood: Mood, inside: bool| Light { mood, inside };
        let grey = [200, 200, 200];
        let of = |l: Light, s: &Shape, pane: bool| l.colour(s, "x", grey, 1.0, pane);
        let (day, dusk) = (light(Mood::Day, false), light(Mood::Dusk, false));
        assert_eq!(of(day, &wall, false), "#c8c8c8");
        assert_eq!(of(dusk, &wall, false), "#545c78");
        // windows shine, water does not
        assert_eq!(of(dusk, &window, true), "#ffd28c");
        assert_eq!(of(dusk, &water, true), of(dusk, &wall, false));
        let room = light(Mood::Dusk, true);
        assert_eq!(of(room, &wall, false), "#c2b29a");
        assert_eq!(of(room, &water, false), of(dusk, &wall, false));
        for l in [day, dusk, room, light(Mood::Overcast, true)] {
            assert_eq!(l.colour(&wall, "light", grey, 0.6, false), "#fff5e4");
        }
        assert_ne!(day.sky(), dusk.sky());
    }

    #[test]
    fn a_cut_face_shows_no_edge_where_it_was_cut() {
        let square = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let whole = Face {
            rings: vec![square],
            depth: 0.0,
            plane: (0.0, 0.0, 0.0),
            inverse: false,
            shade: 1.0,
            part: 0,
            lines: Vec::new(),
            cuts: Vec::new(),
            seams: Vec::new(),
        };
        assert_eq!(edges(&whole).len(), 4);
        // its wall goes on beside half of the right side
        let mut beside = Face {
            rings: whole.rings.clone(),
            lines: Vec::new(),
            cuts: Vec::new(),
            seams: vec![[(10.0, 5.0), (10.0, 10.0)]],
            ..whole
        };
        let right = |f: &Face| {
            let all = edges(f).into_iter().filter(|[a, b]| a.0 > 9.9 && b.0 > 9.9);
            all.map(|[a, b]| (b.1 - a.1).abs()).sum::<f64>()
        };
        assert!((right(&beside) - 4.8).abs() < 1e-6);
        beside.seams = vec![[(0.0, 0.0), (10.0, 10.0)]];
        assert_eq!(edges(&beside).len(), 4, "a seam across is none");
        let mut all = vec![(0, whole)];
        split(&mut all, vec![vec![(1.0, 0.0, -4.0)]]);
        assert_eq!(all.len(), 2);
        for (_, f) in &all {
            assert_eq!(edges(f).len(), 3, "{:?}", f.rings);
        }
    }

    fn nearby(p: &Project, g: &bimowl_geom::Geometry) -> Vec<Shape> {
        let mut site = crate::site(p, g);
        site.retain(|s| s.id.name() != AROUND);
        site
    }

    /// The same for every shot of an example.
    fn wrong_shots(example: &str) -> Vec<[usize; 3]> {
        let dir = format!("{}/../../examples/{example}", env!("CARGO_MANIFEST_DIR"));
        let p = load(&format!("{dir}/main.bimowl"), &FsLoader).0.unwrap();
        let g = bimowl_geom::build(&p);
        let mut shapes = crate::shapes(&g, None, true);
        shapes.extend(crate::site(&p, &g));
        let shots = p.shots.iter();
        shots
            .map(|s| {
                let c = bimowl_geom::shots::camera(&p, &g, s).unwrap();
                check(arrange((
                    view::seen(&shapes, &c, &|_| None),
                    view::size(&c),
                )))
            })
            .collect()
    }

    fn check(scene: Scene) -> [usize; 3] {
        let Scene {
            all, order, size, ..
        } = scene;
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
        // a strip along an edge is thin one way or the other: beside it or above it all is right again
        let beside = |k: usize, d: usize| right(k + d) || right(k.wrapping_sub(d));
        let wide = |k: &&usize| !(1..=STRIP).any(|d| beside(**k, d) || beside(**k, d * size.0));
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
        let shapes = drawn(&g, None, nearby(&p, &g));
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

    #[test]
    fn shots_are_painted_as_the_camera_sees_them() {
        let seen = ["house", "podium-tower", "residential-6", "tower-30"].map(wrong_shots);
        // hundreds of thin mullions one behind the other leave more edges than the axonometry
        let fine = |[bad, wide, all]: &[usize; 3]| bad * 400 <= *all && wide * 100_000 <= *all;
        assert!(
            seen.iter().flatten().all(fine),
            "wrong, wide, all: {seen:?}"
        );
    }

    /// Small faces are left out, but never a piece of the building.
    #[test]
    fn leaving_out_small_faces_does_not_show() {
        let seen = ["house", "podium-tower", "residential-6", "tower-30"].map(lost);
        assert!(
            seen.iter().all(|[bad, all]| bad * 1000 <= *all),
            "differ, all: {seen:?}"
        );
    }

    /// The side faces of a leaning column lie in the planes their depths are read from.
    #[test]
    fn a_shifted_side_is_as_deep_as_its_corners() {
        let at = |x: f64, y: f64| Point2::new(x, y);
        let so = Solid {
            outer: vec![
                at(0.0, 0.0),
                at(500.0, 0.0),
                at(500.0, 500.0),
                at(0.0, 500.0),
            ],
            holes: Vec::new(),
            z0: 0.0,
            z1: 4800.0,
            lean: None,
            shift: at(300.0, -1500.0),
            head: None,
            level_foot: false,
            laid: None,
        };
        let s = Shape {
            id: bimowl_core::model::ElementId::new("L00", bimowl_core::model::Kind::Column, "c"),
            kind: bimowl_core::model::Kind::Column,
            parts: vec![(String::new(), vec![so.clone()])],
        };
        let mut corners = Vec::new();
        for q in &so.outer {
            for (p, z) in [so.low(*q), so.high(*q)] {
                corners.push((screen(p, z), depth(p, z)));
            }
        }
        let all = faces(&s);
        assert_eq!(all.len(), 3);
        for f in all {
            let (a, b, c) = f.plane;
            for (x, y) in f.rings.iter().flatten() {
                let deep = |k: &&((f64, f64), f64)| (k.0.0 - x).hypotenuse(k.0.1 - y) < 1e-6;
                let near = corners.iter().find(deep).unwrap().1;
                assert!((a * x + b * y + c - near).abs() < 1e-6);
            }
        }
    }

    /// What is left are edges, where a pixel can belong to either face.
    #[test]
    fn a_leaning_face_is_as_deep_as_its_corners() {
        let at = |x: f64, y: f64| Point2::new(x, y);
        let so = Solid {
            outer: vec![at(1e3, 2e3), at(9e3, 2e3), at(9e3, 5e3), at(1e3, 5e3)],
            holes: Vec::new(),
            z0: -3200.0,
            z1: -3000.0,
            lean: Some((at(1e3, 2e3), at(0.15, -0.05))),
            shift: Point2::default(),
            head: None,
            level_foot: false,
            laid: None,
        };
        let (a, b, c) = top(&so);
        for q in &so.outer {
            let z = so.z1 + so.lift(*q);
            let (x, y) = screen(*q, z);
            assert!((a * x + b * y + c - depth(*q, z)).abs() < 1e-6);
        }
    }

    #[test]
    fn the_painted_picture_is_what_the_viewer_sees() {
        let seen = [false, true]
            .map(|s| ["house", "podium-tower", "residential-6", "tower-30"].map(|m| wrong(m, s)));
        let fine = |[bad, wide, all]: &[usize; 3]| bad * 1000 <= *all && *wide == 0;
        assert!(
            seen.iter().flatten().all(fine),
            "wrong, wide, all: {seen:?}"
        );
    }

    #[test]
    fn one_looks_through_a_guard_of_glass_and_at_the_floor_of_a_room() {
        let src = "grid x A..B every 6000\ngrid y 1..2 every 6000\nlevel L at 0 use t\nlevel R at 3000 use r\n\
                   site latitude 41 longitude 29 zone 3\nfinish living floor oakwood\n\
                   type slab S thickness 200 material concrete\ntype wall W thickness 200 material masonry\n\
                   type railing G height 1000 material steel infill glass\n\
                   template t\n  slab S within A/1 .. B/2\n  wall W along *\n  space living within A/1 .. B/2 as all\n  \
                   railing G from A/1+(500,3000) to B/1+(-500,3000) as g\n\
                   template r\n  slab S within A/1 .. B/2\nshot in in L/space/all look ne\n";
        let l = bimowl_core::resolve::MemLoader([("t.bimowl".to_string(), src.to_string())].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let c = bimowl_geom::shots::camera(&p, &g, &p.shots[0]).unwrap();
        let svg = write_shot(&p, &g, &c).svg;
        assert!(svg.contains(";fill-opacity:0.35}"), "no glass");
        // the floor of oak, seen from above
        let oak = p.types.finish("oakwood").colour;
        assert!(
            svg.contains(&format!("{{fill:{}}}", hex(oak, 1.0))),
            "no oak"
        );
        // and out of the window: what is there is painted first
        let (pane, ground) = (svg.find("L/window/"), svg.find("site/ground"));
        assert!(pane.zip(ground).is_none_or(|(a, b)| b < a));
        // what stands behind the guard is painted before it
        let wall = svg.find("L/wall/").unwrap();
        assert!(wall < svg.find("L/railing/").unwrap());
    }

    #[test]
    fn boards_show_their_joints_in_a_shot() {
        let src = |look: &str| {
            format!(
                "grid x A..B every 6000\ngrid y 1..2 every 6000\nlevel L at 0 use t\nlevel R at 3000\n\
                 site latitude 41 longitude 29 zone 3\nlook planks colour \"8a6a4a\" {look}\n\
                 type wall W thickness 200 material masonry look planks\ntemplate t\n  wall W along *\nshot s from s\n"
            )
        };
        let lines = |look: &str| {
            let l = [("t.bimowl".to_string(), src(look))].into();
            let (p, d) = load("t.bimowl", &bimowl_core::resolve::MemLoader(l));
            let p = p.unwrap_or_else(|| panic!("{d:?}"));
            let g = bimowl_geom::build(&p);
            let c = bimowl_geom::shots::camera(&p, &g, &p.shots[0]).unwrap();
            let svg = write_shot(&p, &g, &c).svg;
            let all = svg.split("stroke-opacity=").skip(1);
            all.map(|x| x.split('"').nth(3).unwrap().matches('M').count())
                .max()
        };
        assert_eq!(lines(""), None);
        // 5800 mm of wall between those across, 200 apart
        assert_eq!(lines("joints upright 200"), Some(29));
    }

    #[test]
    fn a_line_ends_at_the_edge_and_the_holes_of_a_face() {
        let ring = |a: f64, b: f64| vec![(a, a), (b, a), (b, b), (a, b)];
        let all = within(
            [(-5.0, 5.0), (20.0, 5.0)],
            &[ring(0.0, 10.0), ring(4.0, 6.0)],
        );
        let ends: Vec<_> = all
            .iter()
            .map(|l| (l[0].0.round(), l[1].0.round()))
            .collect();
        assert_eq!(ends, [(0.0, 4.0), (6.0, 10.0)]);
    }
}
