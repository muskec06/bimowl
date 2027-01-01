// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where the texts of a drawing go (D-078). A label has a list of places, the wished one first;
//! it takes the cheapest, and a place costs what its box lies on: another text most, then walls
//! and columns, then doors, windows and stairs, thin lines least. Everything is measured at the
//! sheet scale, where the texts have the size both writers draw.

use crate::svg::text_size;
use crate::{Drawing, Shape, add, dim_text, len, sub};
use bimowl_core::math::Exact;
use bimowl_core::model::{Mm, Point2};

/// Width of a character per text height (Helvetica; the CAD font with its width factor).
const CHAR: f64 = 0.65;
/// Dimension text: height and distance from its line (paper mm).
pub const DIM_TEXT: f64 = 2.0;
const DIM_LIFT: f64 = 1.3;

const ON_TEXT: f64 = 1000.0;
const ON_CUT: f64 = 300.0;
const ON_PART: f64 = 30.0;
const ON_LINE: f64 = 3.0;
const ON_PIECE: f64 = 8.0;

/// Axis-parallel box: x0, y0, x1, y1.
#[derive(Debug, Clone, Copy)]
pub struct Rect(pub f64, pub f64, pub f64, pub f64);

impl Rect {
    fn around(c: Point2, w: f64, h: f64) -> Rect {
        Rect(c.x - w / 2.0, c.y - h / 2.0, c.x + w / 2.0, c.y + h / 2.0)
    }
    /// The box of a circle.
    pub(crate) fn round(c: Point2, r: f64) -> Rect {
        Rect::around(c, 2.0 * r, 2.0 * r)
    }
    pub(crate) fn grow(self, m: f64) -> Rect {
        Rect(self.0 - m, self.1 - m, self.2 + m, self.3 + m)
    }
    pub fn meets(&self, o: &Rect) -> bool {
        self.0 < o.2 && o.0 < self.2 && self.1 < o.3 && o.1 < self.3
    }
    pub fn corners(&self) -> [Point2; 4] {
        [
            Point2::new(self.0, self.1),
            Point2::new(self.2, self.1),
            Point2::new(self.2, self.3),
            Point2::new(self.0, self.3),
        ]
    }
    /// Whether the segment runs through the box (its parameter range is clipped side by side).
    pub(crate) fn crossed(&self, a: Point2, b: Point2) -> bool {
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for (p, d, lo, hi) in [
            (a.x, b.x - a.x, self.0, self.2),
            (a.y, b.y - a.y, self.1, self.3),
        ] {
            if d.abs() < 1e-9 {
                if p <= lo || p >= hi {
                    return false;
                }
            } else {
                let (u, v) = ((lo - p) / d, (hi - p) / d);
                t0 = t0.max(u.min(v));
                t1 = t1.min(u.max(v));
            }
        }
        t0 < t1
    }
}

/// Whether `q` is inside the closed outline.
pub fn inside(v: &[Point2], q: Point2) -> bool {
    (0..v.len()).fold(false, |on, i| {
        let (a, b) = (v[i], v[(i + 1) % v.len()]);
        let hit = (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x);
        on != hit
    })
}

/// Box of a text of model height `h`, centred at `c`, at 1:`n`.
pub fn text_box(c: Point2, h: Mm, t: &str, n: f64) -> Rect {
    let s = text_size(h, n) * n;
    Rect::around(c, t.chars().count() as f64 * s * CHAR, s)
}

/// Text angle in degrees (y up), turned to read from the bottom or the right: (-90, 90].
pub fn readable(d: Point2) -> f64 {
    let mut a = d.y.arctangent2(d.x).to_degrees();
    if a > 90.0 + 1e-6 {
        a -= 180.0;
    } else if a <= -90.0 + 1e-6 {
        a += 180.0;
    }
    a
}

/// Centre and angle (degrees) of a dimension text at 1:`n`.
pub fn dim_text_at(a: Point2, b: Point2, off: Mm, shift: Point2, n: f64) -> (Point2, f64) {
    let v = sub(b, a);
    let l = len(v).max(1e-9);
    let nm = Point2::new(-v.y / l, v.x / l);
    let r = readable(v).to_radians();
    let mid = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let on = add(mid, nm, off);
    let up = Point2::new(-r.sine(), r.cosine());
    (add(add(on, up, DIM_LIFT * n), shift, 1.0), r.to_degrees())
}

/// Width of a dimension text (paper mm).
pub(crate) fn dim_width(t: &str) -> f64 {
    t.chars().count() as f64 * DIM_TEXT * CHAR
}

fn dim_box(a: Point2, b: Point2, off: Mm, shift: Point2, n: f64) -> Rect {
    let (c, ang) = dim_text_at(a, b, off, shift, n);
    let (w, h) = (dim_width(&dim_text(a, b)) * n, DIM_TEXT * n);
    if ang.abs() > 45.0 {
        Rect::around(c, h, w)
    } else {
        Rect::around(c, w, h)
    }
}

/// What a drawing holds that a text should not lie on.
#[derive(Default)]
pub struct Field {
    lines: Vec<(Point2, Point2, f64)>,
    areas: Vec<(Vec<Point2>, f64)>,
    texts: Vec<Rect>,
    /// Furniture: a text rather stands beside it than on it.
    pieces: Vec<(Vec<Point2>, f64)>,
}

impl Field {
    /// Outlines of walls and columns, where nothing is filled that names keep clear of.
    pub fn wall(&mut self, d: &Drawing) {
        for p in &d.prims {
            if !matches!(p.layer, "A-WALL" | "S-COLS") {
                continue;
            }
            match &p.shape {
                Shape::Line(a, b) => self.lines.push((*a, *b, ON_CUT)),
                Shape::Polygon(v) => {
                    let ends = (0..v.len()).map(|i| (v[i], v[(i + 1) % v.len()], ON_CUT));
                    self.lines.extend(ends);
                }
                _ => {}
            }
        }
    }

    /// Lines and cut areas of `d` (texts and dimensions are added as they are placed).
    pub fn of(d: &Drawing) -> Field {
        let mut f = Field::default();
        for p in &d.prims {
            let w = match p.layer {
                "S-GRID" | "S-SLAB-EDGE" | "A-OVHD" => ON_LINE,
                "A-WALL-HATCH" | "S-COLS-HATCH" => ON_CUT,
                "A-WALL-PRJ" | "A-DOOR" | "A-GLAZ" | "A-STAIR" | "A-LIFT" | "A-HRAL" | "A-FURN"
                | "P-FIXT" | "M-DUCT" | "P-PIPE" | "P-STRM" | "E-TRAY" | "M-HOTW-SUPP"
                | "M-HOTW-RETN" | "P-DOMW-COLD" | "P-DOMW-HOTW" | "P-SANR-PIPE" | "M-HVAC-EXHS"
                | "M-HVAC-SPLY" | "M-HVAC-RETN" | "A-DEMO" | "A-NEWW" | "P-PIPE-EXST" => ON_PART,
                _ => continue,
            };
            if matches!(p.layer, "A-FURN" | "P-FIXT") {
                match &p.shape {
                    Shape::Polygon(v) => f.pieces.push((v.clone(), ON_PIECE)),
                    Shape::Circle(c, r) => {
                        f.pieces.push((crate::circle_points(*c, *r), ON_PIECE));
                    }
                    _ => {}
                }
            }
            let mut ring = |v: &[Point2]| {
                for i in 0..v.len() {
                    f.lines.push((v[i], v[(i + 1) % v.len()], w));
                }
            };
            match &p.shape {
                Shape::Line(a, b) => f.lines.push((*a, *b, w)),
                Shape::Polygon(v) => ring(v),
                Shape::Hatch(v, _) => f.areas.push((v.clone(), w)),
                Shape::Circle(c, r) => ring(&crate::circle_points(*c, *r)),
                Shape::Arc(c, r, a0, a1) => {
                    let at = |k: i32| {
                        let t = (a0 + (a1 - a0) * f64::from(k) / 8.0).to_radians();
                        Point2::new(c.x + r * t.cosine(), c.y + r * t.sine())
                    };
                    (0..8).for_each(|k| f.lines.push((at(k), at(k + 1), w)));
                }
                _ => {}
            }
        }
        f
    }

    /// The sizes of `d`, already in their places at 1:`n`, count as texts.
    pub(crate) fn sizes(&mut self, d: &Drawing, n: f64) {
        self.texts
            .extend(d.prims.iter().filter_map(|x| match &x.shape {
                Shape::Dim(a, b, off, s) => Some(dim_box(*a, *b, *off, *s, n)),
                _ => None,
            }));
    }

    /// The signs of an electrician's plan and the dashed lines between them.
    pub(crate) fn signs(&mut self, d: &Drawing) {
        // curves of light give way to names
        let own = |x: &&crate::Prim| {
            crate::fitters::LAYERS.contains(&x.layer)
                && x.layer != crate::lux::CURVES
                && x.layer != crate::lux::DAYS
                && x.layer != crate::flow::LAYERS[0]
                && x.layer != crate::cars::LAYERS[0]
                && x.layer != crate::access::LAYERS[1]
        };
        for x in d.prims.iter().filter(own) {
            let ring = match &x.shape {
                Shape::Line(a, b) => vec![*a, *b],
                Shape::Polygon(v) => v.clone(),
                Shape::Circle(c, r) => crate::circle_points(*c, *r),
                _ => continue,
            };
            let next = ring.iter().cycle().skip(1);
            let all = ring.iter().zip(next).map(|(a, b)| (*a, *b, ON_PART));
            self.lines.extend(all);
        }
    }

    /// The lines of its rows of sizes, for a text that could come among them.
    pub(crate) fn rows(&mut self, d: &Drawing) {
        for x in &d.prims {
            let Shape::Dim(a, b, off, _) = &x.shape else {
                continue;
            };
            let long = sub(*b, *a).x.hypotenuse(sub(*b, *a).y).max(1.0);
            let up = Point2::new(-(b.y - a.y) / long, (b.x - a.x) / long);
            let (c, e) = (add(*a, up, *off), add(*b, up, *off));
            let all = [(*a, c), (*b, e), (c, e)];
            self.lines.extend(all.map(|(p, q)| (p, q, ON_PIECE)));
        }
    }

    /// Texts and sizes of `d` that stand in their places.
    pub(crate) fn told(&mut self, d: &Drawing, n: f64) {
        self.sizes(d, n);
        let of = |x: &crate::Prim| match &x.shape {
            Shape::Text(c, h, t) => Some(text_box(*c, *h, t, n)),
            _ => None,
        };
        self.texts.extend(d.prims.iter().filter_map(of));
    }

    /// All lines.
    pub(crate) fn lines(&self) -> impl Iterator<Item = (Point2, Point2)> + '_ {
        self.lines.iter().map(|l| (l.0, l.1))
    }

    /// Whether a wall or column stands between two points.
    pub fn parted(&self, p: Point2, q: Point2) -> bool {
        self.areas.iter().any(|(v, _)| {
            (0..v.len()).any(|i| {
                let (a, b) = (v[i], v[(i + 1) % v.len()]);
                let side =
                    |o: Point2, d: Point2, x: Point2| crate::cross(sub(d, o), sub(x, o)) > 0.0;
                side(p, q, a) != side(p, q, b) && side(a, b, p) != side(a, b, q)
            })
        })
    }

    /// What can touch any of `boxes`: all that the cost of these needs.
    fn near<'a>(&'a self, boxes: impl Iterator<Item = Rect>) -> Near<'a> {
        let none = Rect(f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        let all = boxes.fold(none, |a, b| {
            Rect(a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
        });
        let lines = self.lines.iter().filter(|(p, q, _)| {
            p.x.min(q.x) <= all.2
                && p.x.max(q.x) >= all.0
                && p.y.min(q.y) <= all.3
                && p.y.max(q.y) >= all.1
        });
        let areas = self.areas.iter().chain(&self.pieces).filter(|(v, _)| {
            let b = v.iter().fold(none, |a, q| {
                Rect(a.0.min(q.x), a.1.min(q.y), a.2.max(q.x), a.3.max(q.y))
            });
            b.0 <= all.2 && b.2 >= all.0 && b.1 <= all.3 && b.3 >= all.1
        });
        Near {
            lines: lines.collect(),
            areas: areas.collect(),
            texts: self.texts.iter().filter(|o| all.meets(o)).collect(),
        }
    }

    /// The cheapest of `places` (boxes of one label, and what the place costs by itself);
    /// the first one when equal. Its boxes are taken.
    pub fn take(&mut self, places: &[(Vec<Rect>, f64)], margin: f64) -> usize {
        let all = places.iter().flat_map(|x| &x.0);
        let near = self.near(all.map(|b| b.grow(margin)));
        let mut best = (0, f64::MAX);
        for (i, (boxes, own)) in places.iter().enumerate() {
            if *own >= best.1 {
                continue;
            }
            let c = own
                + boxes
                    .iter()
                    .map(|b| near.cost(&b.grow(margin)))
                    .sum::<f64>();
            if c < best.1 - 1e-9 {
                best = (i, c);
            }
        }
        if let Some((boxes, _)) = places.get(best.0) {
            self.texts.extend(boxes);
        }
        best.0
    }
}

/// The part of a [`Field`] round one label.
struct Near<'a> {
    lines: Vec<&'a (Point2, Point2, f64)>,
    areas: Vec<&'a (Vec<Point2>, f64)>,
    texts: Vec<&'a Rect>,
}

impl Near<'_> {
    fn cost(&self, b: &Rect) -> f64 {
        let on = |w: f64, hit: bool| if hit { w } else { 0.0 };
        let t: f64 = self.texts.iter().map(|o| on(ON_TEXT, b.meets(o))).sum();
        let l: f64 = self
            .lines
            .iter()
            .map(|(p, q, w)| on(*w, b.crossed(*p, *q)))
            .sum();
        let a: f64 = self.areas.iter().map(|(v, w)| on(*w, covers(v, b))).sum();
        t + l + a
    }
}

/// Whether the area touches the box.
fn covers(v: &[Point2], b: &Rect) -> bool {
    (0..v.len()).any(|i| b.crossed(v[i], v[(i + 1) % v.len()])) || inside(v, b.corners()[0])
}

/// The boxes that texts, sizes and bubbles of `d` take at 1:`n`.
pub(crate) fn taken(d: &Drawing, n: f64) -> Vec<Rect> {
    let of = |x: &crate::Prim| match &x.shape {
        Shape::Text(c, h, t) => Some(text_box(*c, *h, t, n)),
        Shape::Dim(a, b, off, s) => Some(dim_box(*a, *b, *off, *s, n)),
        Shape::Circle(c, r) if x.layer == "S-GRID" => Some(Rect::around(*c, 2.0 * r, 2.0 * r)),
        _ => None,
    };
    d.prims
        .iter()
        .filter_map(of)
        .map(|b| b.grow(0.4 * n))
        .collect()
}

/// Moves dimension texts off each other and off the grid lines: one with room slides along its
/// line, a narrow one goes beside it, to the other side of the line or one row further. Texts of the drawing so far are respected.
pub fn settle_dims(d: &mut Drawing, n: f64) {
    let mut f = Field::default();
    for p in &d.prims {
        match &p.shape {
            Shape::Text(c, h, t) => f.texts.push(text_box(*c, *h, t, n)),
            Shape::Circle(c, r) if p.layer == "S-GRID" => {
                f.texts.push(Rect::around(*c, 2.0 * r, 2.0 * r));
            }
            Shape::Line(a, b) if p.layer == "S-GRID" => f.lines.push((*a, *b, ON_LINE)),
            Shape::Dim(a, b, off, _) => {
                let v = sub(*b, *a);
                let nm = Point2::new(-v.y / len(v).max(1e-9), v.x / len(v).max(1e-9));
                let (a2, b2) = (add(*a, nm, *off), add(*b, nm, *off));
                f.lines.push((a2, b2, ON_PART));
                // the extension lines run 1 mm past the dimension line
                let over = n * off.signum();
                f.lines.push((*a, add(a2, nm, over), ON_LINE));
                f.lines.push((*b, add(b2, nm, over), ON_LINE));
            }
            _ => {}
        }
    }
    let zero = Point2::new(0.0, 0.0);
    let width = |r: Rect| (r.2 - r.0).max(r.3 - r.1);
    let (mut order, mut narrow) = (Vec::new(), Vec::new());
    for (i, p) in d.prims.iter().enumerate() {
        if let Shape::Dim(a, b, off, _) = p.shape {
            let fits = width(dim_box(a, b, off, zero, n)) <= len(sub(b, a));
            if fits { &mut order } else { &mut narrow }.push((i, fits));
        }
    }
    order.append(&mut narrow);
    for (i, fits) in order {
        let Shape::Dim(a, b, off, shift) = &mut d.prims[i].shape else {
            continue;
        };
        let l = len(sub(*b, *a));
        let r = readable(sub(*b, *a)).to_radians();
        let along = Point2::new(r.cosine(), r.sine());
        let up = Point2::new(-r.sine(), r.cosine());
        let w = width(dim_box(*a, *b, *off, zero, n));
        let mut shifts = vec![zero];
        if fits {
            // stays between its extension lines, beside a grid line through the middle
            let x = w / 2.0 + 0.6 * n;
            // … or beside its bubble
            for x in [x, x + crate::BUBBLE] {
                if x + w / 2.0 < l / 2.0 {
                    shifts.extend([-x, x].map(|x| add(zero, along, x)));
                }
            }
        } else {
            let x = (w + l) / 2.0 + 0.4 * n;
            // paper mm: above, below, second row above, second row below
            let rows = [0.0, -2.0 * DIM_LIFT, 2.4, -2.0 * DIM_LIFT - 2.4];
            shifts = rows
                .iter()
                .flat_map(|y| [0.0, -0.5, 0.5, -1.0, 1.0].map(|k| (k * x, y * n)))
                .map(|(x, y)| add(add(zero, along, x), up, y))
                .collect();
        }
        let places: Vec<_> = shifts
            .iter()
            .enumerate()
            .map(|(k, s)| (vec![dim_box(*a, *b, *off, *s, n)], 0.5 * k as f64))
            .collect();
        *shift = shifts[f.take(&places, 0.1 * n)];
    }
}

/// Texts of `d` that lie on another text, a cut wall or column, or a door, window or stair, at
/// the scale of its sheet: one line each.
pub fn collisions(d: &Drawing) -> Vec<String> {
    let n = crate::svg::scale(d);
    let mut texts: Vec<(String, Rect)> = Vec::new();
    for p in &d.prims {
        let id = p.id.as_deref().unwrap_or(p.layer);
        match &p.shape {
            Shape::Text(c, h, t) => texts.push((format!("{t} [{id}]"), text_box(*c, *h, t, n))),
            Shape::Dim(a, b, off, s) => {
                texts.push((
                    format!("{} [{id}]", dim_text(*a, *b)),
                    dim_box(*a, *b, *off, *s, n),
                ));
            }
            _ => {}
        }
    }
    let f = Field::of(d);
    let mut out = Vec::new();
    for (i, (t, b)) in texts.iter().enumerate() {
        for (u, o) in &texts[i + 1..] {
            if b.meets(o) {
                out.push(format!("{t} on {u}"));
            }
        }
        if f.areas.iter().any(|(v, _)| covers(v, b)) {
            out.push(format!("{t} on a wall or column"));
        } else if f
            .lines
            .iter()
            .any(|(p, q, w)| *w > ON_LINE && b.crossed(*p, *q))
        {
            out.push(format!("{t} on a door, window or stair"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_segment_crosses_a_box() {
        let b = Rect(0.0, 0.0, 10.0, 10.0);
        let p = Point2::new;
        assert!(b.crossed(p(-5.0, 5.0), p(15.0, 5.0)));
        assert!(b.crossed(p(4.0, 4.0), p(5.0, 5.0)));
        assert!(!b.crossed(p(-5.0, 10.0), p(15.0, 10.0)));
        assert!(!b.crossed(p(-5.0, 6.0), p(6.0, 17.0)));
    }

    #[test]
    fn narrow_dimensions_step_aside() {
        let mut d = Drawing::default();
        let p = |x: f64| Point2::new(x, 0.0);
        let zero = Point2::new(0.0, 0.0);
        for (a, b) in [(0.0, 120.0), (120.0, 240.0), (240.0, 3500.0)] {
            let s = Shape::Dim(p(a), p(b), 700.0, zero);
            d.push("A-DIMS", None, s);
        }
        assert_eq!(collisions(&d).len(), 1);
        let n = crate::svg::scale(&d);
        settle_dims(&mut d, n);
        assert_eq!(collisions(&d), Vec::<String>::new());
        assert!(matches!(d.prims[2].shape, Shape::Dim(.., s) if s == zero));
    }
}
