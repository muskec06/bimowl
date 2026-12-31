// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Three sums a permit asks beside areas: earth dug out for the building, cars and trees asked and there.
//!
//! The pit is the lowest that any part under the ground needs: its foot, `room` beyond it, and from there up
//! with the slope of the sides; it goes round a corner. What the building fills of it, cellars with their air,
//! does not go back. Earth is counted as it lies, not as it swells on a lorry. W0622: fewer bays than the cars
//! that are asked. W0623: fewer trees.

use crate::{Level, What};
use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project, QuotaOf};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Prism, Profile};
use bimowl_homes::{Home, Size, homes, measure};

/// Cells of the plan are at most so wide; edges of what stands in the pit are edges of cells.
const CELL: Mm = 250.0;

/// In m³, and the deepest place in mm under the ground there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dug {
    pub cut: f64,
    /// Filled in again round the building.
    pub back: f64,
    pub deep: Mm,
}

impl Dug {
    /// Carried away.
    pub fn away(&self) -> f64 {
        self.cut - self.back
    }
}

/// An upright body: its ring, the box round that, foot and head.
struct Body {
    ring: Vec<Point2>,
    holes: Vec<Vec<Point2>>,
    low: Point2,
    high: Point2,
    z: (Mm, Mm),
}

impl Body {
    fn of(s: &Prism) -> Body {
        let (ring, holes) = match &s.profile {
            Profile::Polygon { outer, holes } => (outer.clone(), holes.clone()),
            Profile::Circle { center, radius } => {
                let at = |i: i32| {
                    let (s, c) = (f64::from(i) * std::f64::consts::PI / 18.0).sine_cosine();
                    Point2::new(center.x + radius * c, center.y + radius * s)
                };
                ((0..36).map(at).collect(), Vec::new())
            }
        };
        let end = |f: fn(f64, f64) -> f64, from: f64| {
            let all = ring.iter();
            all.fold((from, from), |e, q| (f(e.0, q.x), f(e.1, q.y)))
        };
        let (low, high) = (end(f64::min, f64::MAX), end(f64::max, f64::MIN));
        Body {
            low: Point2::new(low.0, low.1),
            high: Point2::new(high.0, high.1),
            ring,
            holes,
            z: (s.z0, s.z1),
        }
    }

    /// Whether `q` is on it, holes filled or not.
    fn holds(&self, q: Point2, filled: bool) -> bool {
        let near =
            q.x >= self.low.x && q.x <= self.high.x && q.y >= self.low.y && q.y <= self.high.y;
        near && inside(q, &self.ring) && (filled || !self.holes.iter().any(|h| inside(q, h)))
    }

    /// How far `q` is from it, or `most` if that is less.
    fn far(&self, q: Point2, most: Mm) -> Mm {
        let out = |v: f64, a: f64, b: f64| (a - v).max(v - b).max(0.0);
        let near = out(q.x, self.low.x, self.high.x).max(out(q.y, self.low.y, self.high.y));
        if near >= most {
            return most;
        }
        if self.holds(q, true) {
            return 0.0;
        }
        let n = self.ring.len();
        let mut least = most;
        for i in 0..n {
            let (a, b) = (self.ring[i], self.ring[(i + 1) % n]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let long = dx * dx + dy * dy;
            let t = match long > 0.0 {
                true => (((q.x - a.x) * dx + (q.y - a.y) * dy) / long).clamp(0.0, 1.0),
                false => 0.0,
            };
            let (x, y) = (a.x + dx * t - q.x, a.y + dy * t - q.y);
            least = least.min(x.hypotenuse(y));
        }
        least
    }
}

/// Edges of cells: every place in `at`, and between two of them so many more that none is wider than `CELL`.
fn cells(mut at: Vec<Mm>) -> Vec<Mm> {
    at.sort_by(f64::total_cmp);
    at.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    let mut out = Vec::new();
    for w in at.windows(2) {
        let n = ((w[1] - w[0]) / CELL).ceil().max(1.0);
        out.extend((0..n as usize).map(|i| w[0] + (w[1] - w[0]) * i as f64 / n));
    }
    out.extend(at.last());
    out
}

/// The earth dug for the building; `None` without `site pit`, or where nothing is under the ground.
pub fn dug(p: &Project, g: &Geometry) -> Option<Dug> {
    let pit = p.site.pit?;
    let top = p.earth_ends().1;
    let mut feet: Vec<Body> = Vec::new();
    let mut fills: Vec<Body> = Vec::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        let counts = match &e.data {
            ElementData::Slab(s) => !s.balcony,
            _ => matches!(
                e.kind(),
                Kind::Footing | Kind::Wall | Kind::Column | Kind::Beam | Kind::Space
            ),
        };
        for s in it.solids.iter().filter(|s| counts && s.z0 < top - 1.0) {
            // rooms stand on slabs; without one they are the floor themselves
            feet.push(Body::of(s));
            fills.push(Body::of(s));
        }
    }
    if feet.is_empty() {
        return None;
    }
    // upright sides have no foot outside the room
    let steep = match pit.slope >= 89.9 {
        true => None,
        false => Some((pit.slope * std::f64::consts::PI / 180.0).tangent()),
    };
    let floor = feet.iter().map(|b| b.z.0).fold(f64::MAX, f64::min);
    let reach = |b: &Body| pit.room + steep.map_or(0.0, |t| (top - b.z.0) / t);
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for b in &feet {
        for d in [0.0, pit.room, reach(b)] {
            xs.extend([b.low.x - d, b.high.x + d]);
            ys.extend([b.low.y - d, b.high.y + d]);
        }
    }
    let (xs, ys) = (cells(xs), cells(ys));
    let (mut cut, mut full, mut deep) = (0.0, 0.0, 0.0f64);
    let mut spans: Vec<(Mm, Mm)> = Vec::new();
    for x in xs.windows(2) {
        let mid = (x[0] + x[1]) / 2.0;
        // only what this strip can meet
        let near: Vec<(&Body, Mm)> = (feet.iter().map(|b| (b, reach(b))))
            .filter(|(b, r)| mid > b.low.x - r && mid < b.high.x + r)
            .collect();
        let on: Vec<&Body> = (fills.iter())
            .filter(|b| mid > b.low.x && mid < b.high.x)
            .collect();
        for y in ys.windows(2) {
            let q = Point2::new(mid, (y[0] + y[1]) / 2.0);
            let ground = p.earth(q);
            let mut low = ground;
            for (b, r) in &near {
                if b.z.0 >= low {
                    continue;
                }
                let d = b.far(q, *r);
                if d <= pit.room {
                    low = b.z.0;
                } else if let Some(t) = steep.filter(|_| d < *r) {
                    low = low.min(b.z.0 + (d - pit.room) * t);
                }
            }
            if low >= ground {
                continue;
            }
            let size = (x[1] - x[0]) * (y[1] - y[0]) / 1e9;
            cut += (ground - low) * size;
            deep = deep.max(ground - low);
            spans.clear();
            let taken = on.iter().filter(|b| b.z.0 < ground && b.holds(q, false));
            spans.extend(taken.map(|b| (b.z.0, b.z.1.min(ground))));
            spans.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut from = floor;
            for (a, b) in &spans {
                full += (b - a.max(from)).max(0.0) * size;
                from = from.max(*b);
            }
        }
    }
    let back = (cut - full).max(0.0);
    (cut > 0.0).then_some(Dug { cut, back, deep })
}

/// So many asked, and so many there.
#[derive(Debug, Clone, PartialEq)]
pub struct Count {
    /// Each line with what it is for, how much there is of it, and how many that makes.
    pub lines: Vec<(usize, f64, f64)>,
    pub there: usize,
}

impl Count {
    /// The sum, a part of one as a whole one.
    pub fn asked(&self) -> usize {
        let sum: f64 = self.lines.iter().map(|l| l.2).sum();
        (sum - 1e-9).ceil().max(0.0) as usize
    }
}

/// Cars against bays; `None` without a `rule cars` line.
pub fn cars(p: &Project, g: &Geometry, levels: &[Level], homes: &[(Home, Size)]) -> Option<Count> {
    let mut lines = Vec::new();
    for (i, x) in p.quotas.iter().enumerate() {
        let of = match &x.of {
            QuotaOf::Garden => continue,
            QuotaOf::Homes(to) => {
                let to = to.unwrap_or(f64::MAX);
                // a home goes to the line with the least that takes it
                let less = p.quotas.iter().filter_map(|y| match y.of {
                    QuotaOf::Homes(Some(m)) if m < to => Some(m),
                    _ => None,
                });
                let from = less.fold(0.0, f64::max);
                let takes = |a: f64| a > from && a <= to;
                homes.iter().filter(|h| takes(h.1.gross)).count() as f64
            }
            QuotaOf::Uses(uses) => {
                let parts = levels.iter().flat_map(|l| &l.parts);
                let of = parts.filter(|r| r.what == What::Room && uses.contains(&r.usage));
                of.map(|r| r.gross).fold(0.0, |a, b| a + b)
            }
        };
        lines.push((i, of, of / x.each * x.count));
    }
    let bays = p.elements.iter().zip(&g.items);
    let bays = bays.filter(|(e, _)| e.kind() == Kind::Parking);
    let there = bays.map(|(_, it)| it.solids.len()).sum();
    (!lines.is_empty()).then_some(Count { lines, there })
}

/// Trees for the plot beside the building; `None` without a `rule trees` line or without a plot.
pub fn trees(p: &Project, g: &Geometry) -> Option<Count> {
    let i = p.quotas.iter().position(|x| x.of == QuotaOf::Garden)?;
    let b = bimowl_geom::plot::built(p, g)?;
    let of = (b.plot - b.covered).max(0.0);
    let x = &p.quotas[i];
    Some(Count {
        lines: vec![(i, of, of / x.each * x.count)],
        there: bimowl_geom::site::trees(p).len(),
    })
}

/// Only a pack asks for trees and the model has none: nothing to judge yet.
fn undrawn(p: &Project) -> bool {
    let mut lines = p.quotas.iter().filter(|x| x.of == QuotaOf::Garden);
    let pack = lines.any(|x| x.by.as_ref().is_some_and(|b| b.contains(", rules ")));
    pack && p.site.trees.is_empty()
}

/// A line that says so; no warning, for an early design has no garden.
pub fn note(p: &Project, g: &Geometry) -> Option<String> {
    let c = trees(p, g).filter(|c| undrawn(p) && c.asked() > 0)?;
    Some(format!(
        "note: trees not judged, none is drawn and the rules ask {}: `site trees south every 5000`",
        c.asked()
    ))
}

/// Fewer bays or trees than the lines of the model ask.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if p.quotas.is_empty() {
        return out;
    }
    let first = |kind: Option<Kind>| {
        let i = p.elements.iter().position(|e| Some(e.kind()) == kind);
        let at = i.and_then(|i| origins.get(i)).or(origins.first());
        at.cloned().unwrap_or_default()
    };
    let by = |c: &Count| {
        let of = c.lines.iter().find_map(|l| p.quotas[l.0].by.as_ref());
        of.map_or(String::new(), |b| format!(" ({b})"))
    };
    let homes = homes(p, g);
    let sizes = measure(p, g, &homes);
    let levels = crate::areas(p, g, &homes);
    let homes: Vec<(Home, Size)> = homes.into_iter().zip(sizes).collect();
    if let Some(c) = cars(p, g, &levels, &homes)
        && c.there < c.asked()
    {
        let (file, line, col) = first(Some(Kind::Parking));
        let msg = format!(
            "{} bays for {} cars that are asked{}",
            c.there,
            c.asked(),
            by(&c)
        );
        let hint =
            "parking along 1 from A to F aisle north; or say in the brief where the others stand";
        out.push(Diagnostic::warning(file, line, col, "W0622", msg).with_hint(hint));
    }
    if let Some(c) = trees(p, g)
        && c.there < c.asked()
        && !undrawn(p)
    {
        let (file, line, col) = first(None);
        let msg = format!(
            "{} trees on the plot; {} are asked for {:.0} m2 beside the building{}",
            c.there,
            c.asked(),
            c.lines[0].1,
            by(&c)
        );
        let hint = "site trees south every 5000: a row along that side of the plot";
        out.push(Diagnostic::warning(file, line, col, "W0623", msg).with_hint(hint));
    }
    out
}
