// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-draw: 2D drawings from the model's geometry, as typed primitives on named layers.
//! The SVG and DXF writers read a [`Drawing`]; nothing here knows a file format (D-040).
//!
//! A plan is a horizontal cut of one level at a height above its elevation: walls and
//! columns crossing the cut are cut (hatched regions plus an outline in which abutting
//! pieces merge, so wall joins show no seams), doors get a leaf and swing, windows glazing
//! lines, the level's slab edges, slab voids and stair steps below the cut are drawn in
//! projection, plus grid lines with bubbles and space labels.

use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::{Geometry, Item, Profile};
use std::collections::BTreeMap;
use std::fmt::Write;

pub mod svg;

/// Default cut height above the level elevation (mm).
pub const CUT: Mm = 1200.0;
/// How far grid lines run past the outer axes, and the bubble radius (mm).
const GRID_EXT: Mm = 2000.0;
const BUBBLE: Mm = 400.0;
/// Text heights (mm, at 1:1).
const TEXT: Mm = 250.0;
const TOL: Mm = 0.05;

pub const LAYERS: [&str; 11] = [
    "S-GRID",
    "S-SLAB-EDGE",
    "A-WALL",
    "A-WALL-HATCH",
    "A-WALL-PRJ",
    "S-COLS",
    "S-COLS-HATCH",
    "A-DOOR",
    "A-GLAZ",
    "A-STAIR",
    "A-AREA",
];

/// One drawing primitive. Points in mm, angles in degrees counter-clockwise from +x.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Line(Point2, Point2),
    /// Closed outline.
    Polygon(Vec<Point2>),
    /// Filled region (no outline); `class` names the fill (material word).
    Hatch(Vec<Point2>, String),
    Circle(Point2, Mm),
    /// Arc from `start` to `end` degrees, counter-clockwise.
    Arc(Point2, Mm, f64, f64),
    /// Text centred on the point.
    Text(Point2, Mm, String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Prim {
    pub layer: &'static str,
    /// Element the primitive belongs to, if any.
    pub id: Option<String>,
    pub shape: Shape,
}

/// A set of primitives in drawing order, with its title.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Drawing {
    pub title: String,
    pub prims: Vec<Prim>,
}

impl Drawing {
    fn push(&mut self, layer: &'static str, id: Option<&str>, shape: Shape) {
        self.prims.push(Prim {
            layer,
            id: id.map(str::to_string),
            shape,
        });
    }

    /// Number of primitives per layer, in [`LAYERS`] order (layers without any are left out).
    pub fn counts(&self) -> Vec<(&'static str, usize)> {
        LAYERS
            .iter()
            .map(|l| (*l, self.prims.iter().filter(|p| p.layer == *l).count()))
            .filter(|(_, n)| *n > 0)
            .collect()
    }

    /// Bounding box of every point (min x, min y, max x, max y).
    pub fn bounds(&self) -> (Mm, Mm, Mm, Mm) {
        let mut b = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        let mut add = |p: &Point2, r: Mm| {
            b = (
                b.0.min(p.x - r),
                b.1.min(p.y - r),
                b.2.max(p.x + r),
                b.3.max(p.y + r),
            );
        };
        for pr in &self.prims {
            match &pr.shape {
                Shape::Line(a, c) => {
                    add(a, 0.0);
                    add(c, 0.0);
                }
                Shape::Polygon(v) | Shape::Hatch(v, _) => v.iter().for_each(|p| add(p, 0.0)),
                Shape::Circle(c, r) | Shape::Arc(c, r, ..) => add(c, *r),
                Shape::Text(p, h, _) => add(p, *h),
            }
        }
        if b.0 > b.2 { (0.0, 0.0, 0.0, 0.0) } else { b }
    }
}

/// A coordinate rounded to 0.1 mm, without `-0.0`.
pub fn r1(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    format!("{:.1}", if r == 0.0 { 0.0 } else { r })
}

fn pt(p: &Point2) -> String {
    format!("{},{}", r1(p.x), r1(p.y))
}

/// Plain-text dump of a drawing, one primitive per line (golden tests, debugging).
pub fn dump(d: &Drawing) -> String {
    let mut s = format!("drawing {}\n", d.title);
    for p in &d.prims {
        let id = p.id.as_deref().map_or(String::new(), |i| format!(" [{i}]"));
        let pts = |v: &[Point2]| v.iter().map(pt).collect::<Vec<_>>().join(" ");
        let body = match &p.shape {
            Shape::Line(a, b) => format!("line {} {}", pt(a), pt(b)),
            Shape::Polygon(v) => format!("polygon {}", pts(v)),
            Shape::Hatch(v, c) => format!("hatch {c} {}", pts(v)),
            Shape::Circle(c, r) => format!("circle {} r{}", pt(c), r1(*r)),
            Shape::Arc(c, r, a, b) => format!("arc {} r{} {}..{}", pt(c), r1(*r), r1(*a), r1(*b)),
            Shape::Text(c, h, t) => format!("text {} h{} {t}", pt(c), r1(*h)),
        };
        let _ = writeln!(s, "{} {body}{id}", p.layer);
    }
    s
}

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

fn cross(a: Point2, b: Point2) -> f64 {
    a.x * b.y - a.y * b.x
}

fn len(a: Point2) -> f64 {
    a.x.hypot(a.y)
}

fn outline(p: &Profile) -> Option<&[Point2]> {
    match p {
        Profile::Polygon { outer, .. } => Some(outer),
        Profile::Circle { .. } => None,
    }
}

fn area(p: &[Point2]) -> f64 {
    (0..p.len())
        .map(|i| cross(p[i], p[(i + 1) % p.len()]))
        .sum::<f64>()
        / 2.0
}

fn centroid(p: &[Point2]) -> Point2 {
    let a = area(p);
    if a.abs() < 1e-9 {
        let n = p.len().max(1) as f64;
        return Point2::new(
            p.iter().map(|q| q.x).sum::<f64>() / n,
            p.iter().map(|q| q.y).sum::<f64>() / n,
        );
    }
    let (mut cx, mut cy) = (0.0, 0.0);
    for i in 0..p.len() {
        let (a0, a1) = (p[i], p[(i + 1) % p.len()]);
        let c = cross(a0, a1);
        cx += (a0.x + a1.x) * c;
        cy += (a0.y + a1.y) * c;
    }
    Point2::new(cx / (6.0 * a), cy / (6.0 * a))
}

/// Local frame of a band (wall piece, door, window): origin, unit axis along the longest
/// edge, unit normal; and the band's u and v extents in that frame.
struct Frame {
    o: Point2,
    d: Point2,
    n: Point2,
    u: (f64, f64),
    v: (f64, f64),
}

impl Frame {
    fn of(band: &[Point2]) -> Option<Frame> {
        let k = (0..band.len()).max_by(|&i, &j| {
            let li = len(sub(band[(i + 1) % band.len()], band[i]));
            let lj = len(sub(band[(j + 1) % band.len()], band[j]));
            li.total_cmp(&lj).then(j.cmp(&i))
        })?;
        let (a, b) = (band[k], band[(k + 1) % band.len()]);
        let l = len(sub(b, a));
        if l < TOL {
            return None;
        }
        let d = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
        let mut f = Frame {
            o: a,
            d,
            n: Point2::new(-d.y, d.x),
            u: (f64::MAX, f64::MIN),
            v: (f64::MAX, f64::MIN),
        };
        for p in band {
            let (u, v) = f.local(*p);
            f.u = (f.u.0.min(u), f.u.1.max(u));
            f.v = (f.v.0.min(v), f.v.1.max(v));
        }
        Some(f)
    }

    fn local(&self, p: Point2) -> (f64, f64) {
        let q = sub(p, self.o);
        (
            q.x * self.d.x + q.y * self.d.y,
            q.x * self.n.x + q.y * self.n.y,
        )
    }

    fn at(&self, u: f64, v: f64) -> Point2 {
        Point2::new(
            self.o.x + self.d.x * u + self.n.x * v,
            self.o.y + self.d.y * u + self.n.y * v,
        )
    }

    fn rect(&self, u0: f64, u1: f64) -> Vec<Point2> {
        vec![
            self.at(u0, self.v.0),
            self.at(u1, self.v.0),
            self.at(u1, self.v.1),
            self.at(u0, self.v.1),
        ]
    }
}

/// `[a, b]` minus the given intervals, pieces longer than TOL.
fn subtract(a: f64, b: f64, cuts: &mut [(f64, f64)]) -> Vec<(f64, f64)> {
    cuts.sort_by(|x, y| x.0.total_cmp(&y.0));
    let (mut out, mut at) = (Vec::new(), a);
    for &(c0, c1) in cuts.iter() {
        if c0 > at + TOL {
            out.push((at, c0.min(b)));
        }
        at = at.max(c1);
        if at >= b {
            break;
        }
    }
    if b > at + TOL {
        out.push((at, b));
    }
    out.retain(|(x, y)| y - x > TOL);
    out
}

/// Boundary of the union of abutting polygons: every edge split at the end points of the
/// collinear edges of the others, then segments that occur twice (shared) dropped.
fn merged_outline(polys: &[Vec<Point2>]) -> Vec<(Point2, Point2)> {
    let edges: Vec<(Point2, Point2)> = polys
        .iter()
        .flat_map(|p| (0..p.len()).map(move |i| (p[i], p[(i + 1) % p.len()])))
        .filter(|(a, b)| len(sub(*b, *a)) > TOL)
        .collect();
    let mut pieces: BTreeMap<(String, String), (Point2, Point2, usize)> = BTreeMap::new();
    for &(a, b) in &edges {
        let d = sub(b, a);
        let l = len(d);
        let mut ts = vec![0.0, 1.0];
        for &(c, e) in &edges {
            for q in [c, e] {
                let w = sub(q, a);
                if (cross(d, w) / l).abs() < TOL {
                    let t = (w.x * d.x + w.y * d.y) / (l * l);
                    if t > TOL / l && t < 1.0 - TOL / l {
                        ts.push(t);
                    }
                }
            }
        }
        ts.sort_by(f64::total_cmp);
        ts.dedup_by(|x, y| (*x - *y).abs() * l < TOL);
        for w in ts.windows(2) {
            let p = Point2::new(a.x + d.x * w[0], a.y + d.y * w[0]);
            let q = Point2::new(a.x + d.x * w[1], a.y + d.y * w[1]);
            let (kp, kq) = (pt(&p), pt(&q));
            let key = if kp <= kq { (kp, kq) } else { (kq, kp) };
            pieces.entry(key).or_insert((p, q, 0)).2 += 1;
        }
    }
    pieces
        .into_values()
        .filter(|(_, _, n)| *n == 1)
        .map(|(p, q, _)| (p, q))
        .collect()
}

fn circle_points(c: Point2, r: Mm) -> Vec<Point2> {
    (0..24)
        .map(|i| {
            let t = i as f64 / 24.0 * std::f64::consts::TAU;
            Point2::new(c.x + r * t.cos(), c.y + r * t.sin())
        })
        .collect()
}

fn deg(v: Point2) -> f64 {
    let a = v.y.atan2(v.x).to_degrees();
    if a < 0.0 { a + 360.0 } else { a }
}

/// Plan of `level`, cut `cut` mm above its elevation. `None` if there is no such level.
pub fn plan(p: &Project, g: &Geometry, level: &str, cut: Mm) -> Option<Drawing> {
    let lv = p.levels.iter().find(|l| l.name == level)?;
    let z = lv.elevation + cut;
    let mut d = Drawing {
        title: format!(
            "{} plan {level} (cut +{} mm)",
            p.name,
            r1(cut).trim_end_matches(".0")
        ),
        prims: Vec::new(),
    };
    let on: Vec<(usize, &Item)> = g
        .items
        .iter()
        .enumerate()
        .filter(|(i, _)| p.elements[*i].level == level)
        .collect();
    grid(p, &mut d);

    // slab edges and slab voids, in projection
    for (_, it) in on.iter().filter(|(_, it)| it.kind == Kind::Slab) {
        for s in &it.solids {
            if let Profile::Polygon { outer, holes } = &s.profile {
                let id = Some(it.id.to_string());
                d.push("S-SLAB-EDGE", id.as_deref(), Shape::Polygon(outer.clone()));
                for h in holes {
                    d.push("S-SLAB-EDGE", id.as_deref(), Shape::Polygon(h.clone()));
                    if h.len() == 4 {
                        d.push("S-SLAB-EDGE", id.as_deref(), Shape::Line(h[0], h[2]));
                        d.push("S-SLAB-EDGE", id.as_deref(), Shape::Line(h[1], h[3]));
                    }
                }
            }
        }
    }

    // walls: cut pieces minus the openings at the cut height; low walls in projection
    let mut cut_walls = Vec::new();
    for (_, it) in on.iter().filter(|(_, it)| it.kind == Kind::Wall) {
        let id = it.id.to_string();
        for s in &it.solids {
            let Some(band) = outline(&s.profile) else {
                continue;
            };
            if s.z1 <= z {
                d.push("A-WALL-PRJ", Some(&id), Shape::Polygon(band.to_vec()));
                continue;
            }
            if s.z0 > z {
                continue;
            }
            let Some(f) = Frame::of(band) else { continue };
            let mut cuts: Vec<(f64, f64)> = it
                .voids
                .iter()
                .filter(|v| v.z0 <= z && v.z1 > z)
                .filter_map(|v| outline(&v.profile))
                .map(|v| {
                    v.iter()
                        .map(|q| f.local(*q).0)
                        .fold((f64::MAX, f64::MIN), |(a, b), u| (a.min(u), b.max(u)))
                })
                .collect();
            for (u0, u1) in subtract(f.u.0, f.u.1, &mut cuts) {
                let r = f.rect(u0, u1);
                d.push(
                    "A-WALL-HATCH",
                    Some(&id),
                    Shape::Hatch(r.clone(), it.material.clone()),
                );
                cut_walls.push(r);
            }
        }
    }
    for (a, b) in merged_outline(&cut_walls) {
        d.push("A-WALL", None, Shape::Line(a, b));
    }

    // columns crossing the cut
    for (_, it) in on.iter().filter(|(_, it)| it.kind == Kind::Column) {
        let id = it.id.to_string();
        for s in it.solids.iter().filter(|s| s.z0 <= z && s.z1 > z) {
            match &s.profile {
                Profile::Polygon { outer, .. } => {
                    d.push(
                        "S-COLS-HATCH",
                        Some(&id),
                        Shape::Hatch(outer.clone(), it.material.clone()),
                    );
                    d.push("S-COLS", Some(&id), Shape::Polygon(outer.clone()));
                }
                Profile::Circle { center, radius } => {
                    let pts = circle_points(*center, *radius);
                    d.push(
                        "S-COLS-HATCH",
                        Some(&id),
                        Shape::Hatch(pts, it.material.clone()),
                    );
                    d.push("S-COLS", Some(&id), Shape::Circle(*center, *radius));
                }
            }
        }
    }

    // doors (leaf and swing) and windows (glazing) at the cut
    for (i, it) in &on {
        let id = it.id.to_string();
        let Some(s) = it.solids.first() else { continue };
        let Some(f) = outline(&s.profile).and_then(Frame::of) else {
            continue;
        };
        match &p.elements[*i].data {
            ElementData::Door(_) => {
                let w = f.u.1 - f.u.0;
                let hinge = f.at(f.u.0, f.v.1);
                let leaf = f.at(f.u.0, f.v.1 + w);
                d.push("A-DOOR", Some(&id), Shape::Line(hinge, leaf));
                let (a0, a1) = (deg(f.d), deg(f.n));
                d.push(
                    "A-DOOR",
                    Some(&id),
                    Shape::Arc(hinge, w, a0.min(a1), a0.max(a1)),
                );
                if (a0 - a1).abs() > 180.0 {
                    // the swing crosses 0 degrees: keep it the short way round
                    d.prims.pop();
                    d.push(
                        "A-DOOR",
                        Some(&id),
                        Shape::Arc(hinge, w, a0.max(a1), a0.min(a1) + 360.0),
                    );
                }
            }
            ElementData::Window(_) if s.z0 <= z && s.z1 > z => {
                let vm = (f.v.0 + f.v.1) / 2.0;
                for v in [f.v.0, vm, f.v.1] {
                    d.push(
                        "A-GLAZ",
                        Some(&id),
                        Shape::Line(f.at(f.u.0, v), f.at(f.u.1, v)),
                    );
                }
            }
            _ => {}
        }
    }

    // stair steps below the cut and the walking line
    for (i, it) in on.iter().filter(|(_, it)| it.kind == Kind::Stair) {
        let id = it.id.to_string();
        for s in it.solids.iter().filter(|s| s.z0 < z) {
            if let Some(o) = outline(&s.profile) {
                d.push("A-STAIR", Some(&id), Shape::Polygon(o.to_vec()));
            }
        }
        if let ElementData::Stair(st) = &p.elements[*i].data
            && let (Some(a), Some(b)) = (p.grid.resolve(&st.start), p.grid.resolve(&st.end))
        {
            d.push("A-STAIR", Some(&id), Shape::Line(a, b));
            d.push("A-STAIR", Some(&id), Shape::Text(a, TEXT, "UP".into()));
        }
    }

    // space labels: usage and area
    for (i, it) in on.iter().filter(|(_, it)| it.kind == Kind::Space) {
        let (ElementData::Space(sp), Some(o)) = (
            &p.elements[*i].data,
            it.solids.first().and_then(|s| outline(&s.profile)),
        ) else {
            continue;
        };
        let id = it.id.to_string();
        let c = centroid(o);
        d.push("A-AREA", Some(&id), Shape::Text(c, TEXT, sp.usage.clone()));
        let label = format!("{} m2", r1(area(o).abs() / 1e6).trim_end_matches(".0"));
        d.push(
            "A-AREA",
            Some(&id),
            Shape::Text(Point2::new(c.x, c.y - 1.6 * TEXT), TEXT * 0.8, label),
        );
    }
    Some(d)
}

/// Grid lines past the outer axes with a named bubble at the top / left end.
fn grid(p: &Project, d: &mut Drawing) {
    let ext = |v: &[bimowl_core::model::Axis]| {
        v.iter().fold((f64::MAX, f64::MIN), |(a, b), x| {
            (a.min(x.position), b.max(x.position))
        })
    };
    let ((x0, x1), (y0, y1)) = (ext(&p.grid.x), ext(&p.grid.y));
    if p.grid.x.is_empty() || p.grid.y.is_empty() {
        return;
    }
    for a in &p.grid.x {
        let (lo, hi) = (y0 - GRID_EXT, y1 + GRID_EXT);
        d.push(
            "S-GRID",
            None,
            Shape::Line(Point2::new(a.position, lo), Point2::new(a.position, hi)),
        );
        let c = Point2::new(a.position, hi + BUBBLE);
        d.push("S-GRID", None, Shape::Circle(c, BUBBLE));
        d.push("S-GRID", None, Shape::Text(c, TEXT * 1.4, a.name.clone()));
    }
    for a in &p.grid.y {
        let (lo, hi) = (x0 - GRID_EXT, x1 + GRID_EXT);
        d.push(
            "S-GRID",
            None,
            Shape::Line(Point2::new(lo, a.position), Point2::new(hi, a.position)),
        );
        let c = Point2::new(lo - BUBBLE, a.position);
        d.push("S-GRID", None, Shape::Circle(c, BUBBLE));
        d.push("S-GRID", None, Shape::Text(c, TEXT * 1.4, a.name.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtract_intervals() {
        assert_eq!(
            subtract(0.0, 10.0, &mut [(2.0, 3.0), (5.0, 12.0)]),
            vec![(0.0, 2.0), (3.0, 5.0)]
        );
        assert_eq!(subtract(0.0, 10.0, &mut []), vec![(0.0, 10.0)]);
    }

    #[test]
    fn abutting_squares_merge() {
        let sq = |x: f64| {
            vec![
                Point2::new(x, 0.0),
                Point2::new(x + 1.0, 0.0),
                Point2::new(x + 1.0, 1.0),
                Point2::new(x, 1.0),
            ]
        };
        // two unit squares side by side: the shared edge goes, 6 unit edges remain
        assert_eq!(merged_outline(&[sq(0.0), sq(1.0)]).len(), 6);
        // T: a short square against the middle of a long bar's top face
        let bar = vec![
            Point2::new(0.0, 0.0),
            Point2::new(3.0, 0.0),
            Point2::new(3.0, 1.0),
            Point2::new(0.0, 1.0),
        ];
        let stem = vec![
            Point2::new(1.0, 1.0),
            Point2::new(2.0, 1.0),
            Point2::new(2.0, 2.0),
            Point2::new(1.0, 2.0),
        ];
        let e = merged_outline(&[bar, stem]);
        assert!(
            !e.iter()
                .any(|(a, b)| a.y == 1.0 && b.y == 1.0 && a.x.min(b.x) == 1.0)
        );
        assert_eq!(e.len(), 8);
    }
}
