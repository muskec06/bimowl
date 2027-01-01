// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A room as a closed box over its outline: every surface in patches, each of which sees the others. What
//! falls on them straight from the lamps goes from one to another until it is used up.

use bimowl_core::math::Exact;
use bimowl_core::model::{Mm, Point2};
use bimowl_geom::poly::inside;
use bimowl_photo::Photo;
use std::f64::consts::PI;

/// About so many patches a room has.
const PATCHES: f64 = 500.0;
/// None is smaller, mm.
const SMALL: Mm = 200.0;
/// A cell of a floor is looked at in so many places each way.
const FINE: usize = 4;
/// What a window gives back of the light in the room.
const PANE: f64 = 0.1;

/// Where the light of a lamp goes.
#[derive(Debug, Clone)]
pub enum Shine<'a> {
    /// By the cosine, all of it down.
    Even,
    File(&'a Photo),
}

/// What shines, as one point: a small lamp, or a small piece of a long one.
#[derive(Debug, Clone)]
pub struct Lamp<'a> {
    /// East, north and height over the table, mm.
    pub at: [Mm; 3],
    /// The way its length goes.
    pub way: Point2,
    pub lumens: f64,
    pub shine: Shine<'a>,
    /// What shines, m² as seen from below and from the side; 0 where that is not known.
    pub opens: [f64; 2],
}

impl Lamp<'_> {
    /// Candela towards `d` (to there from the lamp), `far` its length.
    pub(crate) fn candela(&self, d: [f64; 3], far: f64) -> f64 {
        let down = -d[2] / far;
        match self.shine {
            Shine::Even => self.lumens / PI * down.max(0.0),
            Shine::File(x) => {
                let along = d[0] * self.way.x + d[1] * self.way.y;
                let across = d[1] * self.way.x - d[0] * self.way.y;
                let around = across.arctangent2(along).to_degrees();
                let up = down.clamp(-1.0, 1.0).arccosine().to_degrees();
                x.candela(around, up) * self.lumens / x.lumens.max(1e-9)
            }
        }
    }
}

/// A place and the way it looks.
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    pub at: [Mm; 3],
    pub looks: [f64; 3],
}

/// A piece of a surface.
#[derive(Debug, Clone, Copy)]
struct Patch {
    on: Spot,
    /// Its two sides, mm.
    sides: [[Mm; 3]; 2],
    /// m²
    area: f64,
    back: f64,
}

/// The room between table and ceiling.
pub struct Closed<'a> {
    ring: &'a [Point2],
    /// Upright things in it that light does not go through.
    posts: &'a [Vec<Point2>],
    /// Nothing is hidden behind a corner.
    open: bool,
    patches: Vec<Patch>,
    /// What each gives back, in lumens for a m², from [`Closed::light`] on.
    gives: Vec<f64>,
}

fn less(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Whether the ways a-b and c-d cross, both ends not counted.
fn cross(a: Point2, b: Point2, c: Point2, d: Point2) -> bool {
    let side =
        |p: Point2, q: Point2, r: Point2| (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
    let (u, v) = (side(a, b, c), side(a, b, d));
    let (s, t) = (side(c, d, a), side(c, d, b));
    u * v < 0.0 && s * t < 0.0
}

/// Twice the area of an outline, more than 0 if it goes counter-clockwise.
fn twice(ring: &[Point2]) -> f64 {
    let next = ring.iter().cycle().skip(1);
    ring.iter()
        .zip(next)
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum()
}

fn convex(ring: &[Point2]) -> bool {
    let n = ring.len();
    (0..n).all(|i| {
        let (a, b, c) = (ring[i], ring[(i + 1) % n], ring[(i + 2) % n]);
        (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x) > -1.0
    })
}

/// The cells of a flat outline: middle and share of the cell that lies in it.
fn cells(ring: &[Point2], step: Mm) -> Vec<(Point2, f64)> {
    let low = |f: fn(&Point2) -> f64| ring.iter().map(f).fold(f64::INFINITY, f64::min);
    let high = |f: fn(&Point2) -> f64| ring.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
    let (x0, y0) = (low(|q| q.x), low(|q| q.y));
    let (wide, deep) = (high(|q| q.x) - x0, high(|q| q.y) - y0);
    let (nx, ny) = ((wide / step).ceil().max(1.0), (deep / step).ceil().max(1.0));
    let (dx, dy) = (wide / nx, deep / ny);
    let mut out = Vec::new();
    for i in 0..nx as usize {
        for j in 0..ny as usize {
            let (mut sum, mut n) = (Point2::new(0.0, 0.0), 0);
            for k in 0..FINE * FINE {
                let part = |k: usize| (k as f64 + 0.5) / FINE as f64;
                let q = Point2::new(
                    x0 + dx * (i as f64 + part(k / FINE)),
                    y0 + dy * (j as f64 + part(k % FINE)),
                );
                if inside(q, ring) {
                    (sum, n) = (Point2::new(sum.x + q.x, sum.y + q.y), n + 1);
                }
            }
            if n > 0 {
                let mid = Point2::new(sum.x / f64::from(n), sum.y / f64::from(n));
                out.push((mid, f64::from(n)));
            }
        }
    }
    out
}

impl<'a> Closed<'a> {
    /// `ring` counter-clockwise, in mm; `back`: what ceiling, walls and table give back.
    pub fn new(
        ring: &'a [Point2],
        high: Mm,
        back: [f64; 3],
        posts: &'a [Vec<Point2>],
    ) -> Closed<'a> {
        let area = twice(ring).abs() / 2.0;
        let sides: Vec<(Point2, Point2)> = (0..ring.len())
            .map(|i| (ring[i], ring[(i + 1) % ring.len()]))
            .collect();
        let far = |a: Point2, b: Point2| (b.x - a.x).hypotenuse(b.y - a.y);
        let round: Mm = sides.iter().map(|s| far(s.0, s.1)).sum();
        let step = ((2.0 * area + round * high) / PATCHES).sqrt().max(SMALL);
        let mut patches = Vec::new();
        let flat = cells(ring, step);
        let all: f64 = flat.iter().map(|c| c.1).sum();
        for (z, looks, back) in [(high, -1.0, back[0]), (0.0, 1.0, back[2])] {
            patches.extend(flat.iter().map(|(q, n)| Patch {
                on: Spot {
                    at: [q.x, q.y, z],
                    looks: [0.0, 0.0, looks],
                },
                sides: [[step, 0.0, 0.0], [0.0, step, 0.0]],
                area: area * n / all / 1e6,
                back,
            }));
        }
        let ups = (high / step).ceil().max(1.0);
        for (a, b) in sides {
            let long = far(a, b);
            if long < 1.0 {
                continue;
            }
            let n = (long / step).ceil();
            for i in 0..n as usize {
                for k in 0..ups as usize {
                    let t = (i as f64 + 0.5) / n;
                    let z = high * (k as f64 + 0.5) / ups;
                    patches.push(Patch {
                        on: Spot {
                            at: [a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, z],
                            looks: [(a.y - b.y) / long, (b.x - a.x) / long, 0.0],
                        },
                        sides: [
                            [(b.x - a.x) / n, (b.y - a.y) / n, 0.0],
                            [0.0, 0.0, high / ups],
                        ],
                        area: long / n * high / ups / 1e6,
                        back: back[1],
                    });
                }
            }
        }
        Closed {
            ring,
            posts,
            open: convex(ring) && posts.is_empty(),
            gives: vec![0.0; patches.len()],
            patches,
        }
    }

    pub fn sees(&self, a: [Mm; 3], b: [Mm; 3]) -> bool {
        if self.open {
            return true;
        }
        let (p, q) = (Point2::new(a[0], a[1]), Point2::new(b[0], b[1]));
        let hits = |r: &[Point2]| (0..r.len()).any(|i| cross(p, q, r[i], r[(i + 1) % r.len()]));
        !hits(self.ring) && !self.posts.iter().any(|r| hits(r))
    }

    /// Lux straight from the lamps.
    pub fn straight(&self, on: &Spot, lamps: &[Lamp]) -> f64 {
        let one = |l: &Lamp| {
            let d = less(on.at, l.at);
            let far = dot(d, d).sqrt();
            let falls = -dot(d, on.looks) / far.max(1e-9);
            if far < 1.0 || falls <= 1e-9 || !self.sees(l.at, on.at) {
                return 0.0;
            }
            l.candela(d, far) * falls / (far * far / 1e6)
        };
        lamps.iter().map(one).sum()
    }

    /// Lux on a patch from one lamp; of one near by the mean of many places in it.
    fn falls(&self, p: &Patch, lamp: &Lamp) -> f64 {
        let l = std::slice::from_ref(lamp);
        let long = p
            .sides
            .map(|s| dot(s, s).sqrt())
            .into_iter()
            .fold(0.0, f64::max);
        let d = less(p.on.at, lamp.at);
        let n: usize = match dot(d, d).sqrt() / long {
            k if k < 1.0 => 8,
            k if k < 3.0 => 4,
            _ => return self.straight(&p.on, l),
        };
        let part = |k: usize| (k as f64 + 0.5) / n as f64 - 0.5;
        let mut sum = 0.0;
        for k in 0..n * n {
            let (u, v) = (part(k / n), part(k % n));
            let at = [0, 1, 2].map(|i| p.on.at[i] + u * p.sides[0][i] + v * p.sides[1][i]);
            sum += self.straight(
                &Spot {
                    at,
                    looks: p.on.looks,
                },
                l,
            );
        }
        sum / (n * n) as f64
    }

    /// How much of what a place gives off goes to a m² there, looked at from both sides.
    fn between(&self, a: &Spot, b: &Spot, area: f64) -> f64 {
        let d = less(b.at, a.at);
        let far = dot(d, d) / 1e6;
        let (u, v) = (dot(d, a.looks), -dot(d, b.looks));
        if u <= 0.0 || v <= 0.0 || !self.sees(a.at, b.at) {
            return 0.0;
        }
        u * v / 1e6 / far / (PI * far + area)
    }

    /// Lets light that comes from outside go round: `first` is how much comes straight to each
    /// of [`Closed::spots`], `glass` what part of a piece of wall is a window; that gives back
    /// little of what falls on it.
    pub fn open(&mut self, first: Vec<f64>, glass: impl Fn(&Spot) -> f64) {
        for p in self.patches.iter_mut().filter(|p| p.on.looks[2] == 0.0) {
            p.back += glass(&p.on).clamp(0.0, 1.0) * (PANE - p.back);
        }
        let (sees, share) = self.seen();
        self.round(first, &sees, &share);
    }

    /// The middles of its surfaces, piece by piece; the table is the floor.
    pub fn spots(&self) -> impl Iterator<Item = &Spot> {
        self.patches.iter().map(|p| &p.on)
    }

    /// What each patch sees of each other, and what makes all of it together one.
    fn seen(&self) -> (Vec<f64>, Vec<f64>) {
        let n = self.patches.len();
        let all = &self.patches;
        // what each sees of each other, the same both ways
        let mut sees = vec![0.0; n * n];
        for i in 0..n {
            for j in 0..i {
                let area = (all[i].area + all[j].area) / 2.0;
                let v = self.between(&all[i].on, &all[j].on, area);
                (sees[i * n + j], sees[j * n + i]) = (v, v);
            }
        }
        // the room is closed: all that one gives off falls on the others
        let mut share = vec![1.0; n];
        for _ in 0..30 {
            let next: Vec<f64> = (0..n)
                .map(|i| {
                    let row = &sees[i * n..(i + 1) * n];
                    let all = row
                        .iter()
                        .zip(&share)
                        .zip(all)
                        .map(|((s, k), p)| s * k * p.area);
                    all.sum::<f64>()
                })
                .collect();
            for (k, sum) in share.iter_mut().zip(next) {
                *k = (*k / sum.max(1e-12)).sqrt();
            }
        }
        (sees, share)
    }

    /// Lets the light of the lamps go round; `up`: lumens thrown evenly to the ceiling besides.
    pub fn light(&mut self, lamps: &[Lamp], up: f64) {
        let (sees, share) = self.seen();
        let all = &self.patches;
        let n = all.len();
        // straight light, as much as the lamps give
        let mut first = vec![0.0; n];
        for l in lamps {
            let own: Vec<f64> = all.iter().map(|p| self.falls(p, l)).collect();
            let down = match l.shine {
                Shine::Even => 1.0,
                Shine::File(x) => x.down(),
            };
            // what goes up and what goes down, each as much as it is
            for (above, part) in [(false, down), (true, 1.0 - down)] {
                let here = |p: &Patch| (p.on.at[2] > l.at[2]) == above;
                let lumens = part * l.lumens;
                let both = own.iter().zip(all).filter(|x| here(x.1));
                let falls: f64 = both.map(|(e, p)| e * p.area).sum();
                if falls > 0.3 * lumens && falls > 0.0 {
                    for ((f, e), p) in first.iter_mut().zip(&own).zip(all) {
                        *f += if here(p) { e * lumens / falls } else { 0.0 };
                    }
                } else if lumens > 0.0 {
                    // so near a surface that the net has no place for it
                    let far = |p: &Patch| {
                        let d = less(p.on.at, l.at);
                        dot(d, d)
                    };
                    let near = (0..n).filter(|i| here(&all[*i]));
                    if let Some(i) = near.min_by(|a, b| far(&all[*a]).total_cmp(&far(&all[*b]))) {
                        first[i] += lumens / all[i].area;
                    }
                }
            }
        }
        let ceiling = |p: &Patch| p.on.looks[2] < 0.0;
        let wide: f64 = all.iter().filter(|p| ceiling(p)).map(|p| p.area).sum();
        for (f, _) in first.iter_mut().zip(all).filter(|x| ceiling(x.1)) {
            *f += up / wide.max(1e-9);
        }
        self.round(first, &sees, &share);
    }

    /// From what falls on each patch at first to what each gives back in the end.
    fn round(&mut self, first: Vec<f64>, sees: &[f64], share: &[f64]) {
        let all = &self.patches;
        let n = all.len();
        let mut on = first.clone();
        for _ in 0..200 {
            let gives: Vec<f64> = (0..n)
                .map(|j| on[j] * all[j].back * all[j].area * share[j])
                .collect();
            let next: Vec<f64> = (0..n)
                .map(|i| {
                    let row = &sees[i * n..(i + 1) * n];
                    let come: f64 = row.iter().zip(&gives).map(|(s, g)| s * g).sum();
                    first[i] + share[i] * come
                })
                .collect();
            let moved = next
                .iter()
                .zip(&on)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max);
            let most = next.iter().copied().fold(0.0, f64::max);
            on = next;
            if moved <= 1e-6 * most {
                break;
            }
        }
        self.gives = on.iter().zip(all).map(|(e, p)| e * p.back).collect();
    }

    /// How much of what a place sees a patch is; one near by is looked at in parts.
    fn shows(&self, on: &Spot, p: &Patch) -> f64 {
        let long = p.sides.map(|s| dot(s, s)).into_iter().fold(0.0, f64::max);
        let d = less(p.on.at, on.at);
        let n: usize = match dot(d, d) / long {
            k if k < 1.0 => 8,
            k if k < 9.0 => 3,
            _ => return self.between(on, &p.on, p.area) * p.area,
        };
        let part = |k: usize| (k as f64 + 0.5) / n as f64 - 0.5;
        let area = p.area / (n * n) as f64;
        let one = |k: usize| {
            let (u, v) = (part(k / n), part(k % n));
            let at = [0, 1, 2].map(|i| p.on.at[i] + u * p.sides[0][i] + v * p.sides[1][i]);
            let looks = p.on.looks;
            self.between(on, &Spot { at, looks }, area) * area
        };
        (0..n * n).map(one).sum()
    }

    /// Lux from the surfaces, after [`Closed::light`].
    pub fn thrown(&self, on: &Spot) -> f64 {
        let (mut sum, mut seen) = (0.0, 0.0);
        for (p, g) in self.patches.iter().zip(&self.gives) {
            let v = self.shows(on, p);
            sum += v * g;
            seen += v;
        }
        if seen > 0.0 { sum / seen } else { 0.0 }
    }

    /// What falls on all surfaces together and their area, for tests against closed forms.
    #[cfg(test)]
    pub(crate) fn fallen(&self) -> Vec<(f64, f64)> {
        let all = self.gives.iter().zip(&self.patches);
        all.map(|(g, p)| (g / p.back, p.area)).collect()
    }
}
