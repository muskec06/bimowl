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

use bimowl_core::math::Exact;
use bimowl_core::model::drain::cells;
use bimowl_core::model::{
    Arc, Base, DrainPart, ElementData, Kind, Mm, OpeningHost, Point2, Project, Section, Track,
};
use bimowl_geom::poly::covers;
use bimowl_geom::roof::{Face, Pitched};
use bimowl_geom::{Geometry, Item, Prism, Profile};
use std::collections::BTreeMap;
use std::fmt::Write;

use labels::{Field, Rect};

mod access;
mod airs;
pub mod areas;
pub mod board;
pub mod carbon;
pub mod cars;
pub mod catalogue;
pub mod ceilings;
pub mod colour;
pub mod detail;
mod dormers;
mod fire;
pub mod fitters;
mod flow;
mod hide;
pub mod labels;
pub mod lists;
mod lux;
pub mod offer;
mod outside;
pub use outside::trimmed;
pub use outside::{Allowed, planting, site};
mod pipes;
pub mod power;
pub mod revised;
pub mod risers;
pub mod room;
mod sales;
pub mod say;
pub mod section;
pub mod set;
mod sound;
mod strings;
pub mod svg;
pub mod works;
pub use svg::Paper;
mod symbols;
pub mod tell;

/// Default cut height above the level elevation (mm).
pub const CUT: Mm = 1200.0;
/// How far grid lines run past the outer axes, and the bubble radius (mm).
const GRID_EXT: Mm = 2000.0;
const BUBBLE: Mm = 400.0;
/// Text heights (mm, at 1:1).
const TEXT: Mm = 250.0;
const TOL: Mm = 0.05;

pub const LAYERS: [&str; 50] = [
    "C-PROP",
    "C-SETB",
    "C-ROAD",
    "C-BLDG",
    "L-PVMT",
    "L-WALL",
    "L-POOL",
    "L-TREE",
    "L-FURN",
    "L-LITE",
    "A-OVHD",
    "A-BGND",
    "S-GRID",
    "S-SLAB-EDGE",
    "A-WALL",
    "A-WALL-HATCH",
    "A-WALL-LAYR",
    "A-WALL-PRJ",
    "A-CLNG",
    "S-COLS",
    "S-COLS-HATCH",
    "S-SLAB",
    "S-SLAB-HATCH",
    "S-FNDN",
    "S-FNDN-HATCH",
    "A-DOOR",
    "A-GLAZ",
    "A-OPNG",
    "A-STAIR",
    "A-LIFT",
    "A-HRAL",
    "A-PRKG",
    "A-FURN",
    "P-FIXT",
    "M-DUCT",
    "P-PIPE",
    "M-HOTW-SUPP",
    "M-HOTW-RETN",
    "P-DOMW-COLD",
    "P-DOMW-HOTW",
    "P-SANR-PIPE",
    "M-HVAC-EXHS",
    "M-HVAC-SPLY",
    "M-HVAC-RETN",
    "P-STRM",
    "E-TRAY",
    "A-AREA",
    "A-LEVEL",
    "A-ANNO",
    "A-DIMS",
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
    /// Dimension of the distance `a`–`b`, its line offset by the third value along the
    /// left normal of `a`→`b` (negative: right). The text is the length in whole mm; the last
    /// value moves it from its place over the middle ([`labels::dim_text_at`]).
    Dim(Point2, Point2, Mm, Point2),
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
    /// True curves behind runs of chords in the polygons.
    pub arcs: Vec<Arc>,
    /// The sheet shows the building; what lies outside runs on past its edge.
    pub within: bool,
    /// A diagram: nothing on it is to scale.
    pub free: bool,
    pub paper: Paper,
    /// Of its texts, as [`Project::language`]; empty is English.
    pub language: String,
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
        (works::LAYERS.iter().chain(&[room::JOINTS]).chain(&LAYERS))
            .chain(&fitters::LAYERS)
            .map(|l| (*l, self.prims.iter().filter(|p| p.layer == *l).count()))
            .filter(|(_, n)| *n > 0)
            .collect()
    }

    /// Bounding box of every point (min x, min y, max x, max y).
    pub fn bounds(&self) -> (Mm, Mm, Mm, Mm) {
        let mut b = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        let mut grow = |p: &Point2, r: Mm| {
            b = (
                b.0.min(p.x - r),
                b.1.min(p.y - r),
                b.2.max(p.x + r),
                b.3.max(p.y + r),
            );
        };
        let outside = |x: &&Prim| self.within && outside::LAYERS.contains(&x.layer);
        for pr in self.prims.iter().filter(|x| !outside(x)) {
            match &pr.shape {
                Shape::Line(a, c) => {
                    grow(a, 0.0);
                    grow(c, 0.0);
                }
                Shape::Polygon(v) | Shape::Hatch(v, _) => v.iter().for_each(|p| grow(p, 0.0)),
                Shape::Circle(c, r) => grow(c, *r),
                Shape::Arc(c, r, from, to) => {
                    // its ends, and where it runs through north, west, south or east
                    let end = from + (to - from).rem_euclid(360.0);
                    let first = (from / 90.0).ceil() as i64;
                    let turns = (first..).map(|k| k as f64 * 90.0);
                    for t in turns.take_while(|t| *t < end).chain([*from, end]) {
                        let (s, k) = t.to_radians().sine_cosine();
                        grow(&Point2::new(c.x + r * k, c.y + r * s), 0.0);
                    }
                }
                Shape::Text(p, h, _) => grow(p, *h),
                Shape::Dim(a, c, off, _) => {
                    let l = len(sub(*c, *a)).max(1e-9);
                    let left = Point2::new((a.y - c.y) / l, (c.x - a.x) / l);
                    for q in [a, c] {
                        grow(q, 0.0);
                        grow(&add(*q, left, *off), TEXT);
                    }
                }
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

/// [`r1`] without a needless `.0`.
fn brief(v: f64) -> String {
    let t = r1(v);
    t.strip_suffix(".0").map_or(t.clone(), str::to_string)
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
            Shape::Dim(a, b, off, s) => format!(
                "dim {} {} off{} = {}{}",
                pt(a),
                pt(b),
                r1(*off),
                dim_text(*a, *b),
                if s.x == 0.0 && s.y == 0.0 {
                    String::new()
                } else {
                    format!(" text moved {}", pt(s))
                }
            ),
        };
        let _ = writeln!(s, "{} {body}{id}", p.layer);
    }
    s
}

/// The text of a dimension: its length in whole millimetres.
pub fn dim_text(a: Point2, b: Point2) -> String {
    format!("{}", len(sub(b, a)).round() as i64)
}

/// Offsets of the dimension rows outside the plan (mm): facade openings, grid, overall.
const DIM_ROWS: [Mm; 3] = [700.0, 1300.0, 1900.0];

/// Text placement of the sections, that avoids earlier labels: tries a fixed list of shifts (D-042).
#[derive(Default)]
struct Labels {
    boxes: Vec<(f64, f64, f64, f64)>,
}

impl Labels {
    /// Where to put a block of `lines` text lines of height `h` centred at `c`, `w` wide.
    fn place(&mut self, c: Point2, w: f64, h: f64, lines: usize) -> Point2 {
        let bh = h * 1.6 * lines as f64;
        let shifts = [
            (0.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 2.0),
            (0.0, -2.0),
        ];
        let mut best = c;
        for (sx, sy) in shifts {
            let q = Point2::new(c.x + sx * w, c.y + sy * bh);
            let b = (q.x - w / 2.0, q.y - bh + h, q.x + w / 2.0, q.y + h);
            if !self
                .boxes
                .iter()
                .any(|o| b.0 < o.2 && o.0 < b.2 && b.1 < o.3 && o.1 < b.3)
            {
                best = q;
                self.boxes.push(b);
                return best;
            }
        }
        self.boxes.push((
            best.x - w / 2.0,
            best.y - bh + h,
            best.x + w / 2.0,
            best.y + h,
        ));
        best
    }
}

/// Whether a space name was made from its corners (`A-1.H-3`) rather than given with `as`.
fn auto_name(name: &str) -> bool {
    match name.split_once('.') {
        Some((a, b)) => a.contains('-') && b.contains('-'),
        None => false,
    }
}

/// Facade chains (wall ends and jambs) on all four sides, grid chains and overall
/// dimensions below and right of the plan (the grid bubbles are above and left), and the level mark.
fn dimensions(
    p: &Project,
    (level, elev): (&str, Mm),
    (out, laid): (&[Point2], &[Point2]),
    walls: &[Vec<Point2>],
    d: &mut Drawing,
) {
    let pts: Vec<Point2> = walls.iter().flatten().copied().collect();
    // the chords of a curved wall are not dimensions
    let walls: Vec<&Vec<Point2>> = walls.iter().filter(|r| r.len() == 4).collect();
    let flat: Vec<Point2> = walls.iter().flat_map(|r| r.iter().copied()).collect();
    let gx: Vec<Mm> = p.grid.x.iter().map(|a| a.position).collect();
    let gy: Vec<Mm> = p.grid.y.iter().map(|a| a.position).collect();
    let ext = |v: &mut dyn Iterator<Item = f64>| {
        v.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
    };
    let (x0, x1) = ext(&mut pts.iter().map(|q| q.x).chain(gx.iter().copied()));
    let (y0, y1) = ext(&mut pts.iter().map(|q| q.y).chain(gy.iter().copied()));
    if x0 > x1 || y0 > y1 {
        return;
    }
    // the rows start outside `out`
    // and outside the bubbles of a part at an angle
    let bubbles = p.grid.turned.iter().flat_map(|t| {
        let last = t.x.last().map_or(0.0, |a| a.position);
        let end = move |a: &bimowl_core::model::Axis| {
            t.place(Point2::new(last + GRID_EXT + 2.0 * BUBBLE, a.position))
        };
        t.y.iter().map(end)
    });
    let out: Vec<Point2> = out.iter().copied().chain(bubbles).collect();
    let (bx0, bx1) = ext(&mut out.iter().map(|q| q.x));
    let (by0, by1) = ext(&mut out.iter().map(|q| q.y));
    let (x0, x1, y0, y1) = (x0.min(bx0), x1.max(bx1), y0.min(by0), y1.max(by1));
    // rows are 700/1300/1900 mm at 1:100 and grow with the sheet scale, so they keep
    // their paper distance (the estimate uses the extent the grid bubbles give; a garden keeps the scale)
    let pad = 2.0 * (2000.0 + 2.0 * BUBBLE + DIM_ROWS[2]);
    let k = (d.paper.fit(x1 - x0 + pad, y1 - y0 + pad) / 100.0).max(1.0);
    // … and outside the terraces and steps at the building, where they also start
    let (lx0, lx1) = ext(&mut laid.iter().map(|q| q.x));
    let (ly0, ly1) = ext(&mut laid.iter().map(|q| q.y));
    let over = [lx0 < x0, lx1 > x1, ly0 < y0, ly1 > y1];
    let (x0, x1, y0, y1) = (x0.min(lx0), x1.max(lx1), y0.min(ly0), y1.max(ly1));
    let row = |i: usize| DIM_ROWS[i] * k;
    // above and left the text of the row ends before the grid bubbles, which stay where they are
    let near = row(0).min((GRID_EXT - 300.0 * k).max(250.0 * k));
    let chain = |d: &mut Drawing, mut v: Vec<f64>, at: &dyn Fn(f64) -> Point2, off: f64| {
        v.sort_by(f64::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        for w in v.windows(2) {
            d.push(
                "A-DIMS",
                None,
                Shape::Dim(at(w[0]), at(w[1]), off, Point2::new(0.0, 0.0)),
            );
        }
    };
    // facade chains: rectangle ends along each side of the cut walls' extent
    let (wx0, wx1) = ext(&mut flat.iter().map(|q| q.x));
    let (wy0, wy1) = ext(&mut flat.iter().map(|q| q.y));
    if !flat.is_empty() {
        let from = |i: usize, wall: Mm, far: Mm| if over[i] { far } else { wall };
        let (sx0, sx1) = (from(0, wx0, x0), from(1, wx1, x1));
        let (sy0, sy1) = (from(2, wy0, y0), from(3, wy1, y1));
        let on = |f: &dyn Fn(&Point2) -> bool, g: &dyn Fn(&Point2) -> f64| -> Vec<f64> {
            walls
                .iter()
                .filter(|r| r.iter().filter(|q| f(q)).count() >= 2)
                .flat_map(|r| r.iter().map(g).collect::<Vec<_>>())
                .collect()
        };
        let s = on(&|q| (q.y - wy0).abs() < 1.0, &|q| q.x);
        chain(d, s, &|x| Point2::new(x, sy0), -row(0) - (sy0 - y0));
        let n = on(&|q| (q.y - wy1).abs() < 1.0, &|q| q.x);
        chain(d, n, &|x| Point2::new(x, sy1), near + (y1 - sy1));
        let w = on(&|q| (q.x - wx0).abs() < 1.0, &|q| q.y);
        chain(d, w, &|y| Point2::new(sx0, y), near + (sx0 - x0));
        let e = on(&|q| (q.x - wx1).abs() < 1.0, &|q| q.y);
        chain(d, e, &|y| Point2::new(sx1, y), -row(0) - (x1 - sx1));
    }
    // grid chains and overall dimensions, below and left
    if gx.len() > 1 {
        chain(d, gx.clone(), &|x| Point2::new(x, y0), -row(1));
        let (a, b) = ext(&mut gx.iter().copied());
        // between two axes it is the size already there
        if gx.len() > 2 {
            chain(d, vec![a, b], &|x| Point2::new(x, y0), -row(2));
        }
    }
    if gy.len() > 1 {
        chain(d, gy.clone(), &|y| Point2::new(x1, y), -row(1));
        let (a, b) = ext(&mut gy.iter().copied());
        if gy.len() > 2 {
            chain(d, vec![a, b], &|y| Point2::new(x1, y), -row(2));
        }
    }
    // a part at an angle: its axes and its whole, along its own two outer sides
    for t in &p.grid.turned {
        let of = |v: &[bimowl_core::model::Axis]| v.iter().map(|a| a.position).collect::<Vec<_>>();
        let (gx, gy) = (of(&t.x), of(&t.y));
        let ((_, x1), (y0, _)) = (ext(&mut gx.iter().copied()), ext(&mut gy.iter().copied()));
        let (below, beside) = (
            |x| t.place(Point2::new(x, y0)),
            |y| t.place(Point2::new(x1, y)),
        );
        // the bubbles stand beside: one row there
        chain(d, gy, &beside, -near);
        let (a, b) = ext(&mut gx.iter().copied());
        let more = gx.len() > 2;
        chain(d, gx, &below, -row(0));
        if more {
            chain(d, vec![a, b], &below, -row(1));
        }
    }
    let mark = format!("{level} {}", say::height(&p.language, elev));
    let at = Point2::new(x0 - 2.0 * BUBBLE - 2000.0, y0 - 2000.0 - 2.0 * BUBBLE);
    d.push("A-ANNO", None, Shape::Text(at, TEXT, mark));
}

fn add(a: Point2, d: Point2, t: f64) -> Point2 {
    Point2::new(a.x + d.x * t, a.y + d.y * t)
}

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

fn cross(a: Point2, b: Point2) -> f64 {
    a.x * b.y - a.y * b.x
}

fn len(a: Point2) -> f64 {
    a.x.hypotenuse(a.y)
}

/// A wall under a roof is cut where it is so high, even if the plan cuts higher.
const LOW: Mm = 500.0;

/// Where the plan cuts a wall: at `z`, or under the head of a lower one that carries a roof.
fn knee(g: &Geometry, it: &Item, z: Mm) -> Mm {
    let [s] = &it.solids[..] else { return z };
    if it.pitched.is_some() || s.z1 > z || s.z1 - s.z0 < LOW {
        return z;
    }
    let Some(foot) = outline(&s.profile) else {
        return z;
    };
    let m = centroid(foot);
    let roofs = g.items.iter().filter(|x| x.kind == Kind::Slab);
    let mut faces = roofs
        .filter_map(|x| x.pitched.as_ref())
        .flat_map(|r| r.whole());
    // that under a gable is low at its ends only
    let near = |q: &Point2| Point2::new(q.x + (m.x - q.x) * 0.02, q.y + (m.y - q.y) * 0.02);
    let at: Vec<Point2> = foot.iter().map(near).chain([m]).collect();
    let on = |f: &Face| {
        at.iter().any(|q| {
            let t = f.top(*q);
            t > s.z1 - 50.0 && t < s.z1 + 1000.0 && bimowl_geom::poly::inside(*q, &f.ring)
        })
    };
    if faces.any(on) { s.z1 - 50.0 } else { z }
}

/// Fills a cut piece of a wall; one of layers, with its centre line, layer by layer.
fn fill_wall(d: &mut Drawing, it: &Item, line: Option<&Track>, ring: &[Point2]) {
    let id = it.id.to_string();
    let Some(line) = line else {
        let hatch = Shape::Hatch(ring.to_vec(), it.material.clone());
        return d.push("A-WALL-HATCH", Some(&id), hatch);
    };
    let us = ring.iter().map(|q| line.local(*q).0);
    let (u0, u1) = us.fold((f64::MAX, f64::MIN), |(a, b), u| (a.min(u), b.max(u)));
    let strip = |at| line.strip(at, u0, u1);
    for (i, l) in it.layers.iter().enumerate() {
        let (ring, _) = strip(l.at);
        let hatch = Shape::Hatch(ring, l.material.clone());
        d.push("A-WALL-HATCH", Some(&id), hatch);
        // the face towards the layer after it
        if let Some(next) = it.layers.get(i + 1) {
            let v = if next.at.0 >= l.at.1 - 1e-6 {
                l.at.1
            } else {
                l.at.0
            };
            let (ring, _) = strip((v, v));
            let half = &ring[..ring.len() / 2];
            for q in half.windows(2) {
                d.push("A-WALL-LAYR", Some(&id), Shape::Line(q[0], q[1]));
            }
        }
    }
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
    /// Of a band whose long edges are arcs: on the straight way between their ends.
    fn round(band: &[Point2], arcs: &[Arc]) -> Option<Frame> {
        let ends: Vec<Point2> = Arc::edges(band, arcs).into_iter().map(|e| e.0).collect();
        Frame::of(&ends)
    }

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

/// A segment, and an arc by centre, radius and the angles it runs between, to the left.
type Segment = (Point2, Point2);
type Bend = (Point2, f64, f64, f64);

/// Takes the chords of each of `arcs` out of `lines` if all are there, and gives the arc instead.
fn bends(mut lines: Vec<Segment>, arcs: &[Arc]) -> (Vec<Segment>, Vec<Bend>) {
    let mut out = Vec::new();
    for arc in arcs {
        let mut run = vec![arc.a];
        run.extend(arc.between());
        run.push(arc.b);
        let near = |a: Point2, b: Point2| len(sub(a, b)) < 2.0 * TOL;
        let of = |w: &[Point2]| {
            lines.iter().position(|(a, b)| {
                near(*a, w[0]) && near(*b, w[1]) || near(*a, w[1]) && near(*b, w[0])
            })
        };
        let Some(mut found) = run.windows(2).map(of).collect::<Option<Vec<usize>>>() else {
            continue;
        };
        found.sort_unstable();
        found.dedup();
        for i in found.into_iter().rev() {
            lines.remove(i);
        }
        let o = arc.center();
        let (from, to) = if arc.turn() > 0.0 {
            (arc.a, arc.b)
        } else {
            (arc.b, arc.a)
        };
        let (from, to) = (deg(sub(from, o)), deg(sub(to, o)));
        out.push((
            o,
            arc.radius(),
            from,
            if to < from { to + 360.0 } else { to },
        ));
    }
    (lines, out)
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
            Point2::new(c.x + r * t.cosine(), c.y + r * t.sine())
        })
        .collect()
}

fn deg(v: Point2) -> f64 {
    let a = v.y.arctangent2(v.x).to_degrees();
    if a < 0.0 { a + 360.0 } else { a }
}

/// Floors of two parts less than this apart are half a storey apart.
const HALF: Mm = 2500.0;

/// Plan of `level`, cut `cut` mm above its elevation. `None` if there is no such level.
pub fn plan(p: &Project, g: &Geometry, level: &str, cut: Mm) -> Option<Drawing> {
    plan_on(p, g, level, cut, &Paper::default())
}

pub(crate) fn plan_on(
    p: &Project,
    g: &Geometry,
    level: &str,
    cut: Mm,
    paper: &Paper,
) -> Option<Drawing> {
    let mut d = drawn(p, g, level, cut, For::Building, paper)?;
    half_beside(p, g, level, cut, &mut d);
    outside::add(p, g, level, &mut d);
    Some(d)
}

/// The next half storey up beside the floors of `level`, when parts of the building stand half a storey
/// apart: in grey, cut over its own floor, with its name and height.
fn half_beside(p: &Project, g: &Geometry, level: &str, cut: Mm, d: &mut Drawing) {
    let Some(i) = p.levels.iter().position(|l| l.name == level) else {
        return;
    };
    let (own, up) = (&p.levels[i], p.levels.get(i + 1));
    let Some(up) = up.filter(|u| u.part != own.part && u.elevation - own.elevation < HALF) else {
        return;
    };
    // the roof of the part beside is no floor to walk on to
    let mut rooms = g.items.iter().zip(&p.elements);
    let Some((room, _)) = rooms.find(|(it, e)| e.level == up.name && it.kind == Kind::Space) else {
        return;
    };
    let Some(half) = drawn(p, g, &up.name, cut, For::Building, &d.paper) else {
        return;
    };
    let at = room.solids.first().and_then(|s| outline(&s.profile));
    for x in half.prims {
        let drop = matches!(x.shape, Shape::Text(..) | Shape::Hatch(..) | Shape::Dim(..));
        if !drop && x.layer != "S-GRID" {
            d.push("A-BGND", x.id.as_deref(), x.shape);
        }
    }
    if let Some(at) = at {
        let n = at.len() as f64;
        let (x, y) = at.iter().fold((0.0, 0.0), |c, q| (c.0 + q.x, c.1 + q.y));
        let text = format!("{} {}", up.name, say::height(&p.language, up.elevation));
        d.push(
            "A-BGND",
            None,
            Shape::Text(Point2::new(x / n, y / n), TEXT, text),
        );
    }
}

/// Whether ducts, pipes or trays run on `level`.
pub fn has_runs(p: &Project, g: &Geometry, level: &str) -> bool {
    let mut on = p.elements.iter().filter(|e| e.level == level);
    on.any(|e| e.kind().is_run()) || pipes::has(p, g, level)
}

/// Whether [`foundations`] of a level shows anything.
pub fn has_footings(p: &Project, level: &str) -> bool {
    let mut on = p.elements.iter().filter(|e| e.level == level);
    on.any(|e| e.kind() == Kind::Footing)
}

/// The lower left corner of all there is, dimensions too: where a list goes.
fn foot(d: &Drawing) -> (Mm, Mm) {
    let ends = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Line(a, b) => Some((a.x.min(b.x), a.y.min(b.y))),
        Shape::Text(a, ..) => Some((f64::MAX, a.y)),
        // its own text is as high as one of ours
        Shape::Dim(a, b, off, _) => {
            let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1.0);
            let down = (b.x - a.x) / l * off;
            Some((f64::MAX, a.y.min(b.y) + down.min(0.0)))
        }
        _ => None,
    });
    ends.fold((f64::MAX, f64::MAX), |a, b| (a.0.min(b.0), a.1.min(b.1)))
}

/// The pads, strips and rafts under `level` (layer `S-FNDN`) with their type, below the columns
/// and walls on them in grey, and a list of the types. `None` if there is none.
pub fn foundations(p: &Project, g: &Geometry, level: &str) -> Option<Drawing> {
    foundations_on(p, g, level, &Paper::default())
}

pub(crate) fn foundations_on(
    p: &Project,
    g: &Geometry,
    level: &str,
    paper: &Paper,
) -> Option<Drawing> {
    let mut d = drawn(p, g, level, CUT, For::Building, paper).filter(|_| has_footings(p, level))?;
    d.title = say::say(&p.language, "{0} foundations {1}", &[&p.name, level]);
    d.prims.retain(|x| {
        let kept = ["S-GRID", "A-DIMS", "S-COLS", "A-WALL", "A-WALL-PRJ"];
        kept.contains(&x.layer) || x.layer == "A-ANNO" && x.id.is_none()
    });
    for x in &mut d.prims {
        if ["S-COLS", "A-WALL", "A-WALL-PRJ"].contains(&x.layer) {
            x.layer = "A-BGND";
        }
    }
    let base = p.level(level)?.elevation;
    let axes = |all: &[bimowl_core::model::Axis]| {
        let at = |k: Option<&bimowl_core::model::Axis>| k.map_or(0.0, |a| a.position);
        (at(all.first()) + at(all.last())) / 2.0
    };
    let middle = Point2::new(axes(&p.grid.x), axes(&p.grid.y));
    // type, how many, and the height of its top over project zero
    let mut list: BTreeMap<(String, i64), usize> = BTreeMap::new();
    let n = svg::scale(&d);
    let text = svg::text_size(TEXT, n) * n;
    for (e, it) in p.elements.iter().zip(&g.items) {
        let ElementData::Footing(x) = &e.data else {
            continue;
        };
        if e.level != level {
            continue;
        }
        let id = it.id.to_string();
        let ty = &x.footing_type;
        let top = it.solids.first().map_or(base, |s| s.z1);
        *list.entry((ty.clone(), top.round() as i64)).or_default() += 1;
        let rings = it.soles().filter_map(|s| outline(&s.profile));
        for r in rings.clone() {
            d.push("S-FNDN", Some(&id), Shape::Polygon(r.to_vec()));
        }
        // beside a strip, in the corner of a pad or raft
        let at = match &x.base {
            Base::Strip(path) => p.wall_track(path).map(|t| {
                let wide = p.types.footing.get(ty).and_then(|t| t.width);
                let beside = |side: f64| t.at(t.length() / 2.0, side).0;
                let off = wide.unwrap_or(0.0) / 2.0 + text;
                // on the side of the building, clear of the dimensions
                let far = |q: &Point2| (q.x - middle.x).hypotenuse(q.y - middle.y);
                let (a, b) = (beside(off), beside(-off));
                if far(&a) <= far(&b) { a } else { b }
            }),
            Base::Pad { .. } | Base::Raft(_) => rings.clone().next().map(|r| {
                let mid = r.iter().fold(Point2::default(), |a, q| add(a, *q, 1.0));
                let k = r.len() as f64;
                let mid = Point2::new(mid.x / k, mid.y / k);
                let low = |a: &&Point2, b: &&Point2| (a.x + a.y).total_cmp(&(b.x + b.y));
                let corner = r.iter().min_by(low).copied().unwrap_or(mid);
                let wide = ty.chars().count() as f64 * text * 0.35 + text * 0.4;
                let toward = |a: Mm, b: Mm, by: Mm| a + (b - a).signum() * by.min((b - a).abs());
                // off the walls at the edge of a raft
                let off = match &x.base {
                    Base::Raft(_) => 5.0 * text,
                    _ => 0.0,
                };
                Point2::new(
                    toward(corner.x, mid.x, wide + off),
                    toward(corner.y, mid.y, text * 0.9 + off),
                )
            }),
        };
        if let Some(at) = at {
            d.push("S-FNDN", Some(&id), Shape::Text(at, TEXT, ty.clone()));
        }
    }
    let (x, y) = foot(&d);
    for (k, ((ty, top), count)) in list.iter().enumerate() {
        let size = p
            .types
            .footing
            .get(ty)
            .map_or(String::new(), |t| match (t.size, t.width) {
                (Some((w, d)), _) => format!("{w}x{d}x{}", t.thickness),
                (_, Some(w)) => {
                    let (w, t) = (w.to_string(), t.thickness.to_string());
                    say::say(&p.language, "{0} wide, {1} thick", &[&w, &t])
                }
                _ => say::say(&p.language, "{0} thick", &[&t.thickness.to_string()]),
            });
        let top = say::decimal(&p.language, format!("{:+.3}", *top as f64 / 1000.0));
        let line = say::say(
            &p.language,
            "{0}: {1}, top {2}, {3} pcs",
            &[ty, &size, &top, &count.to_string()],
        );
        let b = labels::text_box(Point2::default(), TEXT, &line, n);
        let at = Point2::new(x + (b.2 - b.0) / 2.0, y - (k as f64 + 1.0) * 1.6 * text);
        d.push("S-FNDN", None, Shape::Text(at, TEXT, line));
    }
    Some(d)
}

/// The ducts, pipes and trays of `level` over its plan in grey (layer `A-BGND`), each with its
/// type, size and the height of its underside over the level. `None` if nothing runs there.
pub fn services(p: &Project, g: &Geometry, level: &str) -> Option<Drawing> {
    services_on(p, g, level, &Paper::default())
}

/// What a plan is for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum For {
    Building,
    Services,
    Power,
    Ceilings,
    Lux,
    Day,
    Fire,
    Sound,
    Ways,
    Cars,
    /// On wheels.
    Access,
}

/// What one sees looking up on `level`, over its walls; `None` without rooms.
pub(crate) fn ceilings_on(
    p: &Project,
    g: &Geometry,
    level: &str,
    paper: &Paper,
) -> Option<Drawing> {
    let mut d = drawn(p, g, level, CUT, For::Ceilings, paper)
        .filter(|_| p.numbered_on(level).any(|(_, e)| e.kind() == Kind::Space))?;
    d.title = say::say(&p.language, "{0} ceilings {1}", &[&p.name, level]);
    Some(d)
}

/// How bright the lamps of `level` make it on a table, in curves over its plan in grey; `None` without lamps.
pub(crate) fn lux_on(p: &Project, g: &Geometry, level: &str, paper: &Paper) -> Option<Drawing> {
    let points = bimowl_points::points(p, g).points;
    let lit = |x: &bimowl_points::Point| x.sort == "light" && p.elements[x.room].level == level;
    let mut d = drawn(p, g, level, CUT, For::Lux, paper).filter(|_| points.iter().any(lit))?;
    d.title = say::say(&p.language, "{0} light {1}", &[&p.name, level]);
    let n = svg::scale(&d);
    lux::clear(&mut d, n);
    Some(d)
}

/// How much of the light outside comes to a table, in curves over the plan of `level` in grey; `None` where no
/// window looks out.
pub(crate) fn day_on(p: &Project, g: &Geometry, level: &str, paper: &Paper) -> Option<Drawing> {
    let mut d = drawn(p, g, level, CUT, For::Day, paper)?;
    if !d.prims.iter().any(|x| x.layer == lux::DAYS) {
        return None;
    }
    d.title = say::say(&p.language, "{0} daylight {1}", &[&p.name, level]);
    let n = svg::scale(&d);
    lux::clear(&mut d, n);
    Some(d)
}

/// Walls and doors of `level` by the minutes they hold, with the compartments; `None` where nothing says
/// or asks for any.
pub(crate) fn fire_on(p: &Project, g: &Geometry, level: &str, paper: &Paper) -> Option<Drawing> {
    if p.types.fire.is_empty() && p.fires.is_empty() {
        return None;
    }
    let mut d = drawn(p, g, level, CUT, For::Fire, paper)?;
    d.title = say::say(&p.language, "{0} fire {1}", &[&p.name, level]);
    Some(d)
}

/// Walls and doors of `level` by the dB they keep out, with what each room hears; `None` where no type says any.
pub(crate) fn sound_on(p: &Project, g: &Geometry, level: &str, paper: &Paper) -> Option<Drawing> {
    if p.types.sound.is_empty() {
        return None;
    }
    let mut d = drawn(p, g, level, CUT, For::Sound, paper)?;
    d.title = say::say(&p.language, "{0} sound {1}", &[&p.name, level]);
    Some(d)
}

/// The ways out of the rooms of `level`; `None` without rooms.
pub(crate) fn ways_on(p: &Project, g: &Geometry, level: &str, paper: &Paper) -> Option<Drawing> {
    p.numbered_on(level)
        .find(|(_, e)| e.kind() == Kind::Space)?;
    let mut d = drawn(p, g, level, CUT, For::Ways, paper)?;
    d.title = say::say(&p.language, "{0} ways out {1}", &[&p.name, level]);
    Some(d)
}

/// The bays of `level` and the way of a car into the worst of them; `None` without bays.
pub(crate) fn cars_on(p: &Project, g: &Geometry, level: &str, paper: &Paper) -> Option<Drawing> {
    p.numbered_on(level)
        .find(|(i, e)| e.kind() == Kind::Parking && !g.items[*i].solids.is_empty())?;
    let mut d = drawn(p, g, level, CUT, For::Cars, paper)?;
    d.title = say::say(&p.language, "{0} cars {1}", &[&p.name, level]);
    Some(d)
}

/// The ways on wheels into the rooms of `level`; `None` without rooms.
pub(crate) fn access_on(p: &Project, g: &Geometry, level: &str, paper: &Paper) -> Option<Drawing> {
    p.numbered_on(level)
        .find(|(_, e)| e.kind() == Kind::Space)?;
    let mut d = drawn(p, g, level, CUT, For::Access, paper)?;
    d.title = say::say(&p.language, "{0} access {1}", &[&p.name, level]);
    Some(d)
}

/// The lights, switches and sockets of `level` with their circuits over its plan in grey; `None` if it has
/// none.
pub(crate) fn power_on(p: &Project, g: &Geometry, level: &str, paper: &Paper) -> Option<Drawing> {
    let found = bimowl_power::circuits(p, g);
    let mut d = Some(())
        .filter(|()| power::has(p, &found, level))
        .and_then(|()| drawn(p, g, level, CUT, For::Power, paper))?;
    d.title = say::say(&p.language, "{0} electricity {1}", &[&p.name, level]);
    d.prims.retain(|x| !matches!(x.shape, Shape::Hatch(..)));
    for x in &mut d.prims {
        let own = fitters::LAYERS.contains(&x.layer);
        if !own && !matches!(x.layer, "S-GRID" | "A-ANNO" | "A-DIMS") {
            x.layer = "A-BGND";
        }
    }
    Some(d)
}

pub(crate) fn services_on(
    p: &Project,
    g: &Geometry,
    level: &str,
    paper: &Paper,
) -> Option<Drawing> {
    let mut d = drawn(p, g, level, CUT, For::Services, paper).filter(|_| has_runs(p, g, level))?;
    d.title = say::say(&p.language, "{0} services {1}", &[&p.name, level]);
    d.prims.retain(|x| !matches!(x.shape, Shape::Hatch(..)));
    for x in &mut d.prims {
        if !matches!(
            x.layer,
            "S-GRID"
                | "M-DUCT"
                | "P-PIPE"
                | "E-TRAY"
                | "A-ANNO"
                | "A-DIMS"
                | pipes::FLOW
                | pipes::RETURN
                | pipes::COLD
                | pipes::HOT
                | pipes::WASTE
                | pipes::EXTRACT
                | pipes::SUPPLY
                | pipes::BACK
        ) {
            x.layer = "A-BGND";
        }
    }
    Some(d)
}

fn drawn(
    p: &Project,
    g: &Geometry,
    level: &str,
    cut: Mm,
    of: For,
    paper: &Paper,
) -> Option<Drawing> {
    let services = of != For::Building;
    let lv = p.levels.iter().find(|l| l.name == level)?;
    let z = lv.elevation + cut;
    let mut d = Drawing {
        title: {
            let at = say::decimal(&p.language, brief(cut));
            format!(
                "{} {}",
                say::say(&p.language, "{0} plan {1}", &[&p.name, level]),
                say::say(&p.language, "(cut +{0} mm)", &[&at])
            )
        },
        prims: Vec::new(),
        arcs: Vec::new(),
        within: false,
        free: false,
        paper: *paper,
        language: p.language.clone(),
    };
    // `outside` draws these
    let garden = bimowl_geom::furniture::garden(p, &g.items);
    let on: Vec<(usize, &Item)> = g
        .items
        .iter()
        .enumerate()
        .filter(|(i, _)| p.elements[*i].level == level && !garden.contains(i))
        .collect();
    d.arcs
        .extend(on.iter().flat_map(|(_, it)| it.arcs.iter().copied()));
    let cars = cars(p);
    let lights = on.iter().filter(|(_, it)| it.kind == Kind::Window);
    let lights: Vec<&[Point2]> = lights
        .filter_map(|(_, it)| outline(&it.pitched.as_ref()?.plan))
        .collect();
    // the holes that dormers fill
    let outs: Vec<Vec<Point2>> = (p.elements_on(level))
        .filter_map(|e| match &e.data {
            ElementData::Slab(s) if s.dormer.is_some() => Some(
                s.boundary
                    .iter()
                    .filter_map(|a| p.grid.resolve(a))
                    .collect(),
            ),
            _ => None,
        })
        .collect();
    let below = outside::below(p, g, level, cut);
    let own = on.iter().filter(|(_, it)| it.kind == Kind::Stair);
    let own = own.flat_map(|(_, it)| it.solids.iter().filter_map(|s| outline(&s.profile)));
    let steps: Vec<Point2> = below
        .iter()
        .flat_map(|b| b.steps.iter().map(Vec::as_slice))
        .chain(own)
        .map(centroid)
        .chain(outs.iter().map(|r| centroid(r)))
        .collect();
    // a void has a cross, but not over a stair or under a dormer; the cars of a lift have one of their own, a skylight has its panes
    let crossed = |h: &[Point2]| {
        let lit = |l: &&[Point2]| l.iter().zip(h).all(|(a, b)| len(sub(*a, *b)) < 1.0);
        let filled = |c: &Point2| labels::inside(h, *c);
        h.len() == 4 && !cars.iter().chain(&steps).any(filled) && !lights.iter().any(lit)
    };
    // slab edges and slab voids, in projection
    for (_, it) in on.iter().filter(|(_, it)| it.kind == Kind::Slab) {
        if let Some(r) = &it.pitched {
            let id = it.id.to_string();
            roof(r, &id, &mut d);
            if let Profile::Polygon { holes, .. } = &r.plan {
                holes.iter().for_each(|h| hole(h, crossed(h), &id, &mut d));
            }
            continue;
        }
        for s in &it.solids {
            if let Profile::Polygon { outer, holes } = &s.profile {
                let id = it.id.to_string();
                d.push("S-SLAB-EDGE", Some(&id), Shape::Polygon(outer.clone()));
                holes.iter().for_each(|h| hole(h, crossed(h), &id, &mut d));
            }
        }
    }

    for (id, way, _) in falls(p, level) {
        arrow(way, &id, &mut d);
    }

    // walls: cut pieces minus the openings at the cut height; low walls in projection
    let mut cut_walls = Vec::new();
    // without those that the cut meets where the roof comes down
    let mut measured = Vec::new();
    let slab_arcs = d.arcs.len();
    let cut = z;
    for (i, it) in on.iter().filter(|(_, it)| it.kind == Kind::Wall) {
        let id = it.id.to_string();
        // a knee wall under a roof is cut below its head: the plan steps down for it
        let z = knee(g, it, cut);
        let track = match &p.elements[*i].data {
            ElementData::Wall(w) if !it.layers.is_empty() => p.wall_track(&w.path),
            _ => None,
        };
        // one under a roof has its sizes where the cut meets all of it
        let mut entire = it.pitched.is_none();
        let solids = match &it.pitched {
            Some(r) => {
                let all = r.at(z);
                let whole = !all.is_empty() && all.iter().all(|s| s.z1 - s.z0 >= LOW);
                let ends = all
                    .iter()
                    .fold((Mm::MAX, z + 1.0), |a, s| (a.0.min(s.z0), a.1.max(s.z1)));
                match outline(&r.plan) {
                    // high enough everywhere: cut as one, not slice by slice
                    Some(ring) if whole && ring.len() == 4 => {
                        entire = true;
                        vec![Prism {
                            profile: r.plan.clone(),
                            z0: ends.0,
                            z1: ends.1,
                        }]
                    }
                    _ => all,
                }
            }
            // one that leans: the cut, over the line of its foot
            None => match &it.rake {
                Some(r) => {
                    if let Profile::Polygon { outer, .. } = &r.foot {
                        d.push("A-WALL-PRJ", Some(&id), Shape::Polygon(outer.clone()));
                    }
                    let (z0, z1) = (r.z0, r.z1);
                    let profile = r.at(z.min(z1));
                    vec![Prism { profile, z0, z1 }]
                }
                None => it.solids.clone(),
            },
        };
        for s in &solids {
            let Some(band) = outline(&s.profile) else {
                continue;
            };
            // the low end of a gable is cut like the knee wall beside it
            let low = it.pitched.is_some() && s.z1 - s.z0 >= LOW;
            if s.z1 <= z && !low {
                d.push("A-WALL-PRJ", Some(&id), Shape::Polygon(band.to_vec()));
                continue;
            }
            if s.z0 > z {
                continue;
            }
            // a curved wall is cut along its own line, which only a model of ours knows
            let line = match &p.elements[*i].data {
                ElementData::Wall(w) => p.wall_track(&w.path).filter(|l| l.arc.is_some()),
                _ => None,
            };
            if let Some(line) = line {
                let us = |ring: &[Point2]| {
                    let u = ring.iter().map(|q| line.local(*q).0);
                    u.fold((f64::MAX, f64::MIN), |(a, b), u| (a.min(u), b.max(u)))
                };
                let vs = band.iter().map(|q| line.local(*q).1);
                let (right, left) = vs.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
                let holes = it.voids.iter().filter(|v| v.z0 <= z && v.z1 > z);
                let mut cuts: Vec<_> = holes.filter_map(|v| outline(&v.profile)).map(us).collect();
                let (u0, u1) = us(band);
                for (u0, u1) in subtract(u0, u1, &mut cuts) {
                    let (ring, arcs) = line.strip((right, left), u0, u1);
                    d.arcs.extend(arcs);
                    fill_wall(&mut d, it, track.as_ref(), &ring);
                    cut_walls.push(ring);
                }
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
                fill_wall(&mut d, it, track.as_ref(), &r);
                if entire && !p.types.screen(&p.elements[*i].data) {
                    measured.push(r.clone());
                }
                cut_walls.push(r);
            }
        }
    }
    let (lines, bends) = bends(merged_outline(&cut_walls), &d.arcs[slab_arcs..]);
    for (a, b) in lines {
        d.push("A-WALL", None, Shape::Line(a, b));
    }
    for (o, r, from, to) in bends {
        d.push("A-WALL", None, Shape::Arc(o, r, from, to));
    }

    // columns crossing the cut
    for (_, it) in on.iter().filter(|(_, it)| it.kind == Kind::Column) {
        let id = it.id.to_string();
        let leans = it.rake.as_ref().map(|r| (r.z0, r.z1, r.at(z)));
        let upright = it.solids.iter().map(|s| (s.z0, s.z1, s.profile.clone()));
        let cuts: Vec<_> = match leans {
            Some(cut) => vec![cut],
            None => upright.collect(),
        };
        // a leaning one: its foot below the cut and its head above it
        if let Some(r) = &it.rake {
            for q in [r.z0, r.z1] {
                let ring = match r.at(q) {
                    Profile::Polygon { outer, .. } => outer,
                    Profile::Circle { center, radius } => circle_points(center, radius),
                };
                d.push("S-SLAB-EDGE", Some(&id), Shape::Polygon(ring));
            }
        }
        for (_, _, cut) in cuts.iter().filter(|s| s.0 <= z && s.1 > z) {
            match cut {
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
        // in a leaning wall: where the cut meets it
        let moved = it.rake.as_ref().filter(|r| r.z0 <= z && r.z1 > z).map(|r| {
            let mut it = Item::clone(it);
            it.solids[0].profile = r.at(z);
            it
        });
        let it = moved.as_ref().unwrap_or(it);
        let Some(s) = it.solids.first() else { continue };
        let Some(f) = outline(&s.profile).and_then(|o| Frame::round(o, &it.arcs)) else {
            continue;
        };
        match &p.elements[*i].data {
            ElementData::Door(door) => {
                let ty = p.types.door.get(&door.door_type);
                if let Some(t) = ty.filter(|t| t.frame.tracks) {
                    // sashes on two tracks, those that slide on the inner one, with the way they go
                    let n = t.frame.panes.0;
                    let ((u0, u1), v) = (f.u, (f.v.0 + f.v.1) / 2.0);
                    let wide = (u1 - u0) / f64::from(n);
                    for k in 0..n {
                        let moves = k % 2 == 1;
                        let (a, b) = (u0 + wide * f64::from(k), u0 + wide * f64::from(k + 1));
                        let v = if moves { v + 5.0 } else { v - 45.0 };
                        let ring = [(a, v), (b, v), (b, v + 40.0), (a, v + 40.0)];
                        let ring = ring.map(|(u, v)| f.at(u, v)).to_vec();
                        d.push("A-DOOR", Some(&id), Shape::Polygon(ring));
                        if moves {
                            let (from, to, v) = (b - wide * 0.3, a + wide * 0.3, v + 110.0);
                            for (p, q) in [
                                ((from, v), (to, v)),
                                ((to, v), (to + 90.0, v - 45.0)),
                                ((to, v), (to + 90.0, v + 45.0)),
                            ] {
                                let line = Shape::Line(f.at(p.0, p.1), f.at(q.0, q.1));
                                d.push("A-DOOR", Some(&id), line);
                            }
                        }
                    }
                } else if ty.is_some_and(|t| t.slides) {
                    // two leaves, one behind the other half way
                    let ((u0, u1), v) = (f.u, (f.v.0 + f.v.1) / 2.0);
                    for (a, b, v) in [
                        (u0, u0 + (u1 - u0) * 0.52, v),
                        (u0 + (u1 - u0) * 0.48, u1, v + 30.0),
                    ] {
                        let ring = [(a, v), (b, v), (b, v + 30.0), (a, v + 30.0)];
                        let ring = ring.map(|(u, v)| f.at(u, v)).to_vec();
                        d.push("A-DOOR", Some(&id), Shape::Polygon(ring));
                    }
                }
                for l in bimowl_geom::doors::leaves(&p.types, door, it) {
                    let (hinge, w) = (l.hinge, l.width);
                    let end = Point2::new(hinge.x + l.open.x * w, hinge.y + l.open.y * w);
                    d.push("A-DOOR", Some(&id), Shape::Line(hinge, end));
                    let (a0, a1) = (deg(l.shut), deg(l.open));
                    let (lo, hi) = (a0.min(a1), a0.max(a1));
                    // the short way round, also across 0 degrees
                    let (from, to) = if hi - lo > 180.0 {
                        (hi, lo + 360.0)
                    } else {
                        (lo, hi)
                    };
                    d.push("A-DOOR", Some(&id), Shape::Arc(hinge, w, from, to));
                }
            }
            // it lies in the roof: seen from above, whatever the cut
            ElementData::Window(w) if w.lies.is_some() => {
                let whole = it.pitched.iter().flat_map(|r| &r.faces);
                let panes = it.parts.iter().filter(|x| x.pane).flat_map(|x| &x.faces);
                for f in whole.chain(panes) {
                    d.push("A-GLAZ", Some(&id), Shape::Polygon(f.ring.clone()));
                }
                // one that was read from a file
                if let (None, Some(o)) = (&it.pitched, outline(&s.profile)) {
                    d.push("A-GLAZ", Some(&id), Shape::Polygon(o.to_vec()));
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
    let mut ups = Vec::new();
    for (i, it) in on.iter().filter(|(_, it)| it.kind == Kind::Stair) {
        let id = it.id.to_string();
        let turns = matches!(&p.elements[*i].data, ElementData::Stair(s) if s.back.is_some());
        // two flights lie beside each other: both are shown
        for s in it.solids.iter().filter(|s| turns || s.z0 < z) {
            if let Some(o) = outline(&s.profile) {
                d.push("A-STAIR", Some(&id), Shape::Polygon(o.to_vec()));
            }
        }
        if let ElementData::Stair(st) = &p.elements[*i].data
            && turns
            && let Some(c) = p.climb(&p.elements[*i].level, st)
        {
            for w in c.walk.windows(2) {
                d.push("A-STAIR", Some(&id), Shape::Line(w[0], w[1]));
            }
            let (from, tip) = (c.walk[2], c.walk[3]);
            let l = len(sub(tip, from)).max(1e-9);
            let u = Point2::new((tip.x - from.x) / l, (tip.y - from.y) / l);
            for side in [1.0, -1.0] {
                let q = add(tip, u, -st.width / 4.0);
                let q = add(q, Point2::new(-u.y, u.x), side * st.width / 8.0);
                d.push("A-STAIR", Some(&id), Shape::Line(q, tip));
            }
            ups.push((id, c.walk[0], c.walk[1], None));
        } else if let ElementData::Stair(st) = &p.elements[*i].data
            && let (Some(a), Some(b)) = (p.grid.resolve(&st.start), p.grid.resolve(&st.end))
        {
            d.push("A-STAIR", Some(&id), Shape::Line(a, b));
            ups.push((id, a, b, None));
        }
    }
    for (id, ring) in outside::guards_below(p, g, level, cut, &below) {
        d.push("A-HRAL", Some(&id), Shape::Polygon(ring));
    }
    // the stair that comes up in the well, from its head
    for b in &below {
        let id = p.elements[b.at].id().to_string();
        for s in &b.steps {
            d.push("A-STAIR", Some(&id), Shape::Polygon(s.clone()));
        }
        let ElementData::Stair(st) = &p.elements[b.at].data else {
            continue;
        };
        let walk = match p
            .climb(&p.elements[b.at].level, st)
            .filter(|_| st.back.is_some())
        {
            Some(c) => c.walk.to_vec(),
            None => [&st.start, &st.end]
                .into_iter()
                .filter_map(|a| p.grid.resolve(a))
                .collect(),
        };
        let [.., q, head] = walk[..] else { continue };
        // with its line, if all of it is seen
        if b.whole {
            for w in walk.windows(2) {
                d.push("A-STAIR", Some(&id), Shape::Line(w[0], w[1]));
            }
        }
        ups.push((
            id,
            head,
            q,
            Some((0.0, say::word(&p.language, "DN").into())),
        ));
    }
    // ramps: whole, with an arrow up the slope
    for (_, it) in on.iter() {
        let Some(r) = &it.slope else { continue };
        let id = it.id.to_string();
        d.push("A-STAIR", Some(&id), Shape::Polygon(r.outline()));
        for w in r.line.points().windows(2) {
            d.push("A-STAIR", Some(&id), Shape::Line(w[0], w[1]));
        }
        let l = r.length().max(1e-9);
        // where it turns from gentle to steep and back, and the landings
        for at in r.breaks() {
            let side = |k: f64| r.line.at(at, k * r.width / 2.0).0;
            d.push("A-STAIR", Some(&id), Shape::Line(side(-1.0), side(1.0)));
        }
        let (tip, u) = r.line.at(l, 0.0);
        let head = (r.width / 4.0).min(l / 4.0);
        for side in [1.0, -1.0] {
            let q = add(tip, u, -head);
            let q = add(q, Point2::new(-u.y, u.x), side * head / 2.0);
            d.push("A-STAIR", Some(&id), Shape::Line(q, tip));
        }
        let slope = say::decimal(&p.language, brief(r.percent()));
        let text = say::say(&p.language, "UP {0}%", &[&slope]);
        let (a, u) = r.line.at(0.0, 0.0);
        ups.push((id, a, add(a, u, l), Some((r.width, text))));
    }

    // parking bays
    for (_, it) in on.iter().filter(|(_, it)| it.kind == Kind::Parking) {
        let id = it.id.to_string();
        for o in it.solids.iter().filter_map(|s| outline(&s.profile)) {
            d.push("A-PRKG", Some(&id), Shape::Polygon(o.to_vec()));
        }
    }

    // lifts on every floor of their shaft: the car, crossed
    for e in &p.elements {
        let ElementData::Lift(x) = &e.data else {
            continue;
        };
        let here = |s: &bimowl_core::model::Shaft| s.levels.iter().any(|l| l == level);
        if !p.shaft(x).is_some_and(here) {
            continue;
        }
        let car: Vec<Point2> = x.car.iter().filter_map(|a| p.grid.resolve(a)).collect();
        let id = e.id().to_string();
        if let [a, b, c, q] = car[..] {
            d.push("A-LIFT", Some(&id), Shape::Polygon(car));
            d.push("A-LIFT", Some(&id), Shape::Line(a, c));
            d.push("A-LIFT", Some(&id), Shape::Line(b, q));
        }
    }

    // furniture and sanitary ware: what one sees of it from above
    for (i, it) in on.iter().filter(|(_, it)| it.kind == Kind::Piece) {
        let ty = p.elements[*i].type_name().and_then(|n| p.types.piece(n));
        let layer = match ty.is_some_and(|t| t.sanitary()) {
            true => "P-FIXT",
            false => "A-FURN",
        };
        let id = it.id.to_string();
        for x in from_above(it, ty) {
            d.push(layer, Some(&id), x);
        }
    }

    // railings from above: the hand rail
    for (_, it) in on.iter().filter(|(_, it)| it.kind == Kind::Railing) {
        let id = it.id.to_string();
        // up a flight: the whole of it
        if let Some(o) = it.pitched.as_ref().and_then(|x| outline(&x.plan)) {
            d.push("A-HRAL", Some(&id), Shape::Polygon(o.to_vec()));
            continue;
        }
        let top = it.solids.iter().map(|s| s.z1).fold(f64::MIN, f64::max);
        for s in it.solids.iter().filter(|s| s.z1 > top - 1.0) {
            if let Some(o) = outline(&s.profile) {
                d.push("A-HRAL", Some(&id), Shape::Polygon(o.to_vec()));
            }
        }
    }

    // gutters from above, and the downpipes that pass here
    let mut rain: Vec<(usize, &Item)> = (g.items.iter().enumerate())
        .filter(|(i, it)| {
            let own = p.elements[*i].level == level;
            let passes = |s: &Prism| s.z0 < z && s.z1 > z;
            it.kind == Kind::Drain && (own || it.solids.first().is_some_and(passes))
        })
        .collect();
    let mut rims = Vec::new();
    for (i, it) in &rain {
        let id = it.id.to_string();
        let own = p.elements[*i].level == level;
        for s in it.solids.iter().filter(|s| own || s.z0 < z && s.z1 > z) {
            if let Profile::Circle { center, radius } = s.profile {
                d.push("P-STRM", Some(&id), Shape::Circle(center, radius));
                rims.push(center);
            } else if let Some(o) = outline(&s.profile) {
                d.push("P-STRM", Some(&id), Shape::Polygon(o.to_vec()));
                rims.extend(o);
            }
        }
    }

    // grid bubbles and dimension rows keep clear of the balconies and the door leaves
    let mut out = balcony_points(p, level);
    out.extend(rims);
    out.extend(outside::over(p, g, level).iter().flat_map(|x| x.1));
    let laid = match services {
        true => Vec::new(),
        false => outside::attached(p, g, level, paper),
    };
    let slabs = on.iter().filter(|(_, it)| it.kind == Kind::Slab);
    out.extend(slabs.flat_map(|(_, it)| it.arcs.iter().flat_map(|x| [x.a, x.mid, x.b])));
    for pr in d.prims.iter().filter(|pr| pr.layer == "A-DOOR") {
        if let Shape::Line(a, b) = pr.shape {
            out.extend([a, b]);
        }
    }
    let mut under = Drawing::default();
    // walls far outside the axes have their sizes outside too
    let mut far = measured.iter().flatten().copied().collect::<Vec<_>>();
    let nearest = |v: &[bimowl_core::model::Axis], x: f64| {
        let near = |a: &bimowl_core::model::Axis| (a.position - x).abs();
        v.iter().map(near).fold(f64::MAX, f64::min)
    };
    far.retain(|q| {
        p.grid.turned.is_empty()
            && nearest(&p.grid.x, q.x) > 400.0
            && nearest(&p.grid.y, q.y) > 400.0
    });
    grid(p, &[&out[..], &laid, &far].concat(), &mut under);
    d.prims.splice(0..0, under.prims);
    dimensions(p, (level, lv.elevation), (&out, &laid), &measured, &mut d);
    let mut n = svg::scale(&d);
    if matches!(
        of,
        For::Power
            | For::Ceilings
            | For::Lux
            | For::Day
            | For::Fire
            | For::Sound
            | For::Ways
            | For::Cars
            | For::Access
    ) {
        // the rows under the plan may ask for a smaller scale
        let (x, y) = foot(&d);
        let row = Point2::new(x, y - 11.0 * n);
        d.push("A-ANNO", None, Shape::Line(row, row));
        n = svg::scale(&d);
        d.prims.pop();
    }
    labels::settle_dims(&mut d, n);
    if of == For::Power {
        power::draw(p, g, level, n, &mut d);
    }
    let mut over = BTreeMap::new();
    let mut burns = None;
    let mut sounds = None;
    if matches!(
        of,
        For::Ceilings
            | For::Lux
            | For::Day
            | For::Fire
            | For::Sound
            | For::Ways
            | For::Cars
            | For::Access
    ) {
        // what stands on the floor is not seen in it
        let floor = ["A-FURN", "P-FIXT", "A-PRKG", "P-STRM", "A-HRAL"];
        let bays = |x: &Prim| matches!(of, For::Cars | For::Access) && x.layer == "A-PRKG";
        d.prims.retain(|x| {
            (bays(x) || !floor.contains(&x.layer)) && !matches!(x.shape, Shape::Hatch(..))
        });
        for x in &mut d.prims {
            if ["A-DOOR", "A-STAIR", "A-LIFT"].contains(&x.layer) {
                x.layer = "A-BGND";
            }
        }
        if of == For::Lux {
            let lit = lux::lit(p, g, level);
            lux::draw(p, g, &lit, n, &mut d);
            over = lux::tags(&lit, n);
        } else if of == For::Day {
            let lit = lux::by_day(p, g, level);
            lux::draw_days(p, &lit, n, &mut d);
            over = lux::halves(&lit);
        } else if of == For::Cars {
            cars::draw(p, g, (level, n), &mut d);
        } else if of == For::Access {
            access::draw(p, g, (level, n), &mut d);
        } else if of == For::Ways {
            if let Some(f) = bimowl_lint::flow::floor(p, g, level) {
                flow::draw(p, &f, n, &mut d);
                over = flow::tags(&f);
            }
        } else if of == For::Fire {
            if let Some(s) = fire::sheet(p, g) {
                over = fire::tags(p, g, &s);
                burns = Some((fire::draw(p, &s, level, &mut d), s));
            }
        } else if of == For::Sound {
            let s = sound::sheet(p, g);
            sounds = Some(sound::draw(p, &s, level, &mut d));
            over = s.tags;
        } else {
            ceilings::draw(p, g, level, n, &mut d);
            over = ceilings::tags(p, g, level);
        }
    }
    if of == For::Services {
        for (i, it) in on.iter().filter(|(_, it)| it.kind.is_run()) {
            run(p, *i, it, &mut d);
        }
    }
    // names of rooms keep clear of pipes, sizes of pipes of names
    let told = match of {
        For::Services => pipes::draw(p, g, level, &mut d),
        _ => Vec::new(),
    };
    let nets = bimowl_homes::nets(p, g, Some(level));
    let highs = bimowl_homes::highs(p, g, Some(level));
    annotate(
        p,
        (&on, &nets, &highs),
        &cut_walls,
        (&ups, of, &over),
        n,
        &mut d,
    );
    if let Some((marks, s)) = burns {
        fire::words(p, &s, level, marks, n, &mut d);
    }
    if let Some(marks) = sounds {
        sound::words(p, marks, n, &mut d);
    }
    if !services {
        // the shaft a pipe goes down has its name on every plan
        let down =
            |i: usize| matches!(&p.elements[i].data, ElementData::Drain(x) if x.side.is_none());
        rain.retain(|(i, _)| p.elements[*i].level == level || !down(*i));
        run_tags(p, &rain, (&mut Field::of(&d), n), &mut d);
    } else if of == For::Services {
        pipes::tell(told, n, &mut d);
    }
    Some(d)
}

/// A run from above: its outline without the seams of its pieces, a round one with its centre line.
fn run(p: &Project, i: usize, it: &Item, d: &mut Drawing) {
    let ElementData::Run(r) = &p.elements[i].data else {
        return;
    };
    let Some(layer) = section::line_layer(it.kind) else {
        return;
    };
    let id = it.id.to_string();
    let rings: Vec<Vec<Point2>> = (it.solids.iter())
        .filter_map(|s| outline(&s.profile))
        .map(<[Point2]>::to_vec)
        .collect();
    for (a, b) in merged_outline(&rings) {
        d.push(layer, Some(&id), Shape::Line(a, b));
    }
    if !it.tubes.is_empty() {
        for l in bimowl_geom::runs::lines(p, r) {
            d.push(layer, Some(&id), Shape::Line(l.a, l.b));
        }
    }
}

/// `SUP 400x150 +2610`: type, size and underside over the level in mm.
fn run_text(p: &Project, i: usize, it: &Item) -> Option<String> {
    if let ElementData::Drain(x) = &p.elements[i].data {
        let t = p.types.drain.get(&x.drain_type)?;
        return Some(match x.part {
            DrainPart::Outlet => return None,
            DrainPart::Overflow => "300x100".to_string(),
            DrainPart::Gutter => format!("{:.0}x{:.0}", t.gutter.0, t.gutter.1),
            DrainPart::Pipe => format!("\u{d8}{:.0}", t.diameter),
        });
    }
    let ElementData::Run(r) = &p.elements[i].data else {
        return None;
    };
    let size = match p.types.run.get(&(r.kind, r.run_type.clone()))?.section {
        Section::Rect { width, depth } => format!("{width:.0}x{depth:.0}"),
        Section::Circle { diameter } => format!("\u{d8}{diameter:.0}"),
    };
    let floor = p.level(&p.elements[i].level)?.elevation;
    let foot = it.solids.first()?.z0 - floor;
    Some(format!("{} {size} {foot:+.0}", r.run_type))
}

/// A hole in a floor or a roof, with a cross if nothing stands or lies in it.
fn hole(h: &[Point2], crossed: bool, id: &str, d: &mut Drawing) {
    let layer = "S-SLAB-EDGE";
    d.push(layer, Some(id), Shape::Polygon(h.to_vec()));
    if crossed {
        d.push(layer, Some(id), Shape::Line(h[0], h[2]));
        d.push(layer, Some(id), Shape::Line(h[1], h[3]));
    }
}

/// A roof from below: its edge, its ridges and hips, and an arrow down each face.
fn roof(r: &Pitched, id: &str, d: &mut Drawing) {
    let layer = "S-SLAB-EDGE";
    if let Some(edge) = outline(&r.plan) {
        d.push(layer, Some(id), Shape::Polygon(edge.to_vec()));
    }
    let on = |q: Point2, a: Point2, b: Point2| {
        let l = len(sub(b, a)).max(1e-9);
        ((b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x)).abs() / l < 1.0
    };
    let faces = planes(r);
    for (i, f) in faces.iter().enumerate() {
        let n = f.ring.len();
        for k in 0..n {
            let (a, b) = (f.ring[k], f.ring[(k + 1) % n]);
            // an edge that a face before this one has too
            let shared = faces[..i].iter().any(|o| {
                let m = o.ring.len();
                (0..m).any(|j| {
                    let (c, e) = (o.ring[j], o.ring[(j + 1) % m]);
                    on(a, c, e) && on(b, c, e)
                })
            });
            // round the crown of a dome they would run into each other
            let least = if r.curved { 400.0 } else { 1.0 };
            if shared && len(sub(b, a)) > least {
                d.push(layer, Some(id), Shape::Line(a, b));
            }
        }
        if r.curved {
            continue;
        }
        arrow(fall(f), id, d);
    }
}

/// One face for each plane of a roof: the eaves of a dormer are pieces of their own.
fn planes(r: &Pitched) -> &[Face] {
    let whole = r.whole();
    let same = |a: &Face, b: &Face| a.climb == b.climb;
    let twice = |i: usize| whole[..i].iter().any(|o| same(o, &whole[i]));
    match !r.curved && (0..whole.len()).any(twice) {
        true => &r.inner,
        false => whole,
    }
}

/// An arrow down a roof.
fn arrow((tail, tip): (Point2, Point2), id: &str, d: &mut Drawing) {
    let layer = "S-SLAB-EDGE";
    d.push(layer, Some(id), Shape::Line(tail, tip));
    let l = len(sub(tip, tail)).max(1e-9);
    let u = Point2::new((tip.x - tail.x) / l, (tip.y - tail.y) / l);
    for side in [1.0, -1.0] {
        let q = add(tip, u, -l / 5.0);
        let q = add(q, Point2::new(-u.y, u.x), side * l / 12.0);
        d.push(layer, Some(id), Shape::Line(q, tip));
    }
}

/// Which way the water of the flat roofs of a level goes: the slab, tail and tip of an arrow for
/// each outlet, and the fall if the model says it.
fn falls(p: &Project, level: &str) -> Vec<(String, (Point2, Point2), Option<f64>)> {
    let mut said = Vec::new();
    for e in p.elements_on(level) {
        let ElementData::Slab(s) = &e.data else {
            continue;
        };
        let mine = p.elements_on(level).filter_map(|x| match &x.data {
            ElementData::Drain(o) if o.part == DrainPart::Outlet && o.roof == e.name => {
                Some((p.grid.resolve(&o.ends[0])?, o.fall))
            }
            _ => None,
        });
        let mine: Vec<(Point2, Option<f64>)> = mine.collect();
        let at: Vec<Point2> = mine.iter().map(|x| x.0).collect();
        let corners = s.boundary.iter();
        let ring: Vec<Point2> = corners.filter_map(|a| p.grid.resolve(a)).collect();
        for ((to, fall), cell) in mine.iter().zip(cells(&ring, &at)) {
            if cell.len() < 3 {
                continue;
            }
            let c = centroid(&cell);
            let l = len(sub(*to, c));
            if l < 1000.0 {
                continue;
            }
            let u = Point2::new((to.x - c.x) / l, (to.y - c.y) / l);
            let long = (l * 0.6).min(3000.0);
            said.push((e.id().to_string(), (c, add(c, u, long)), *fall));
        }
    }
    said
}

/// The arrow of a roof face, from its tail to its tip: down, through its middle.
fn fall(f: &Face) -> (Point2, Point2) {
    let c = f.centre();
    let l = f.climb.x.hypotenuse(f.climb.y).max(1e-9);
    let u = Point2::new(-f.climb.x / l, -f.climb.y / l);
    let way = f.ring.iter().map(|q| (q.x - c.x) * u.x + (q.y - c.y) * u.y);
    let down = way.fold(0.0, f64::max).min(3000.0) * 0.6;
    (add(c, u, -down), add(c, u, down))
}

/// What one sees of a piece of furniture from above.
fn from_above(it: &Item, ty: Option<bimowl_core::model::PieceType>) -> Vec<Shape> {
    let solids: Vec<&bimowl_geom::Prism> = it.parts.iter().flat_map(|x| &x.solids).collect();
    let shape = ty.map_or("", |t| t.shape);
    // the cloth of a parasol and the back of a lounger are many strips
    if shape == "parasol" {
        let circle = |s: &&bimowl_geom::Prism| match &s.profile {
            Profile::Circle { center, radius } => Some((*center, *radius)),
            Profile::Polygon { .. } => None,
        };
        let all = solids.iter().filter_map(circle);
        let widest = all.max_by(|a, b| a.1.total_cmp(&b.1));
        return widest.map_or(Vec::new(), |(q, r)| {
            vec![Shape::Circle(q, r), Shape::Circle(q, 30.0)]
        });
    }
    if shape == "lounger" {
        let whole = it.solids.iter().filter_map(|s| outline(&s.profile));
        let mut out: Vec<Shape> = whole.map(|v| Shape::Polygon(v.to_vec())).collect();
        if let [Shape::Polygon(v)] = &out[..]
            && let [a, b, c, d] = v[..]
        {
            let at = |p: Point2, q: Point2| {
                Point2::new(p.x + (q.x - p.x) * 0.36, p.y + (q.y - p.y) * 0.36)
            };
            out.push(Shape::Line(at(a, d), at(b, c)));
        }
        return out;
    }
    let solids: Vec<&bimowl_geom::Prism> = it.parts.iter().flat_map(|x| &x.solids).collect();
    let hidden = |s: &bimowl_geom::Prism| {
        let over = |t: &&bimowl_geom::Prism| {
            let round = |s: &bimowl_geom::Prism| match &s.profile {
                Profile::Polygon { outer, holes } if holes.is_empty() => Some(outer.clone()),
                _ => None,
            };
            let (a, b) = (round(t), round(s));
            t.z1 > s.z1 + 1.0
                && a.zip(b)
                    .is_some_and(|(a, b)| bimowl_geom::poly::covers(&a, &b))
        };
        solids.iter().any(over)
    };
    let mut out = Vec::new();
    for s in solids.iter().filter(|s| !hidden(s)) {
        match &s.profile {
            Profile::Polygon { outer, holes } => {
                for ring in std::iter::once(outer).chain(holes) {
                    out.push(Shape::Polygon(ring.clone()));
                }
            }
            Profile::Circle { center, radius } => {
                out.push(Shape::Circle(*center, *radius));
            }
        }
    }
    out
}

/// A stair or ramp from its foot to its head; width and text of a ramp, no width for a stair
/// from below.
type Way = (String, Point2, Point2, Option<(Mm, String)>);

/// m2 of rooms by their number.
type Areas = BTreeMap<usize, f64>;

/// Space labels, "UP" marks and door and window tags, each where it covers least (D-078).
fn annotate(
    p: &Project,
    (on, nets, highs): (&[(usize, &Item)], &Areas, &Areas),
    cut_walls: &[Vec<Point2>],
    (ups, of, over): (&[Way], For, &BTreeMap<usize, String>),
    n: f64,
    d: &mut Drawing,
) {
    // under a slope: the line from where it counts, before names look for a place beside it
    for (i, it) in on.iter() {
        let (ElementData::Space(sp), Some(floor)) = (&p.elements[*i].data, it.solids.first())
        else {
            continue;
        };
        let id = it.id.to_string();
        let z = floor.z0 + p.headroom(&sp.usage);
        for f in &it.loft {
            let ring = bimowl_geom::loft::higher(f, z);
            let ends = (0..ring.len()).map(|k| (ring[k], ring[(k + 1) % ring.len()]));
            let at = |q: Point2| (f.top(q) - z).abs() < 1.0;
            for (a, b) in ends.filter(|(a, b)| at(*a) && at(*b)) {
                d.push("A-OVHD", Some(&id), Shape::Line(a, b));
            }
        }
    }
    let mut field = Field::of(d);
    if matches!(
        of,
        For::Ceilings
            | For::Lux
            | For::Day
            | For::Fire
            | For::Sound
            | For::Ways
            | For::Cars
            | For::Access
    ) {
        // its walls are not filled
        field.wall(d);
    }
    match of {
        For::Power
        | For::Ceilings
        | For::Lux
        | For::Day
        | For::Fire
        | For::Sound
        | For::Ways
        | For::Cars
        | For::Access => {
            field.told(d, n);
            field.signs(d);
        }
        _ => field.sizes(d, n),
    }
    let size = |h: Mm| svg::text_size(h, n) * n;
    let margin = 0.3 * n;

    // space labels: name (if given), usage and area
    let spaces: Vec<(usize, &[Point2])> = on
        .iter()
        .filter(|(_, it)| it.kind == Kind::Space)
        .filter_map(|(i, it)| Some((*i, outline(&it.solids.first()?.profile)?)))
        .collect();
    // a flat that holds rooms gets one line, after the rooms have taken their places
    let holds = |i: usize, o: &[Point2]| {
        spaces
            .iter()
            .any(|(j, r)| *j != i && area(r).abs() < area(o).abs() && covers(o, r))
    };
    let (whole, rooms): (Vec<_>, Vec<_>) = on
        .iter()
        .filter(|(_, it)| it.kind == Kind::Space)
        .partition(|(i, _)| spaces.iter().any(|(j, o)| j == i && holds(*i, o)));
    for (i, it) in rooms.iter().chain(&whole) {
        let (ElementData::Space(sp), Some(o)) = (
            &p.elements[*i].data,
            it.solids.first().and_then(|s| outline(&s.profile)),
        ) else {
            continue;
        };
        let id = it.id.to_string();
        let name = &p.elements[*i].name;
        // `flat-1.hall`: the usage says it all; `flat.3`: the name does
        let by_usage = name.ends_with(&format!(".{}", sp.usage)) || name == &sp.usage;
        // `home.bedroom-3`: the name says it as well
        let last = name.rsplit('.').next().unwrap_or_default();
        let counted = last
            .strip_prefix(sp.usage.as_str())
            .and_then(|x| x.strip_prefix('-'))
            .is_some_and(|x| x.parse::<u32>().is_ok());
        let by_name = name.starts_with(&format!("{}.", sp.usage)) || counted;
        let mut lines = Vec::new();
        if !by_usage && !auto_name(name) {
            // the home has its own line, or is the only one
            let of_home = bimowl_homes::home_of(name, &sp.usage).is_some();
            let short = of_home && last.parse::<u32>().is_err();
            let name = if short { last } else { name };
            lines.extend(say::title(p, name).map(|t| (t, TEXT)));
        }
        if lines.is_empty() || !by_name {
            let h = if lines.is_empty() { TEXT } else { TEXT * 0.8 };
            let usage = say::usage(p, &sp.usage);
            if lines
                .first()
                .is_none_or(|l| l.0 != usage || p.language.is_empty())
            {
                lines.push((usage, h));
            }
        }
        let net = nets.get(i).copied().unwrap_or(area(o).abs() / 1e6);
        let all = say::decimal(&p.language, brief(net));
        let size_of = say::say(&p.language, "{0} m2", &[&all]);
        // what may be left out where it is narrow, and what that costs
        let mut spare = Vec::new();
        if lines.len() > 1 {
            spare.push((lines.len() - 1, 20.0));
        }
        // the well of a stair on an upper level has no floor
        match over.get(i) {
            Some(t) => lines.push((t.clone(), TEXT * 0.8)),
            None if matches!(
                of,
                For::Ceilings
                    | For::Lux
                    | For::Day
                    | For::Fire
                    | For::Sound
                    | For::Ways
                    | For::Cars
                    | For::Access
            ) => {}
            None if net >= 0.05 => lines.push((size_of, TEXT * 0.8)),
            None => {}
        }
        // what of it is high enough under a slope
        if let Some(high) = highs.get(i) {
            let most = *high >= 0.9 * net;
            let high = say::decimal(&p.language, brief(*high));
            let over = say::decimal(&p.language, format!("{:.2}", p.headroom(&sp.usage) / 1e3));
            spare.push((lines.len(), if most { 40.0 } else { 120.0 }));
            lines.push((format!("h > {over} m: {high} m2"), TEXT * 0.8));
        }
        if whole.iter().any(|(j, _)| j == i) {
            let all: Vec<&str> = lines.iter().map(|l| l.0.as_str()).collect();
            lines = vec![(all.join(", "), TEXT * 0.8)];
            spare.clear();
        }
        let step = 1.6 * size(TEXT);
        let mut spots = spots(o, size(TEXT));
        // `corridor-e` in a narrow one says what it is without a line for it, and looks closer for its place
        let fits = |lines: &[(String, Mm)], c: &Point2| {
            let mid = (lines.len() - 1) as f64 / 2.0;
            lines.iter().enumerate().all(|(k, (t, h))| {
                let at = Point2::new(c.x, c.y + (mid - k as f64) * step);
                let b = labels::text_box(at, *h, t, n).grow(margin);
                b.corners().iter().all(|q| labels::inside(o, *q))
            })
        };
        if !spots.iter().any(|(c, _)| fits(&lines, c)) {
            if lines.len() > 2 && lines[0].0.starts_with(&lines[1].0) {
                lines.remove(1);
                spare.clear();
            }
            spots = self::spots(o, size(TEXT) / 4.0);
        }
        // all lines, or without some of those that can be spared
        let ways: Vec<(Vec<(String, Mm)>, f64)> = (0..1usize << spare.len())
            .map(|mask| {
                let out =
                    |k: usize| (0..spare.len()).any(|b| mask >> b & 1 == 1 && spare[b].0 == k);
                let kept = lines.iter().enumerate().filter(|(k, _)| !out(*k));
                let bits = spare.iter().enumerate().filter(|(b, _)| mask >> b & 1 == 1);
                let cost = bits.map(|(_, x)| x.1).sum();
                (kept.map(|(_, l)| l.clone()).collect(), cost)
            })
            .collect();
        let line = |c: Point2, k: usize, lines: usize| {
            let mid = (lines - 1) as f64 / 2.0;
            Point2::new(c.x, c.y + (mid - k as f64) * step)
        };
        let places: Vec<(Vec<Rect>, f64)> = ways
            .iter()
            .flat_map(|w| spots.iter().map(move |s| (w, s)))
            .map(|((lines, less), (c, far))| {
                let boxes: Vec<Rect> = lines
                    .iter()
                    .enumerate()
                    .map(|(k, (t, h))| labels::text_box(line(*c, k, lines.len()), *h, t, n))
                    .collect();
                let out = boxes
                    .iter()
                    .flat_map(Rect::corners)
                    .any(|q| !labels::inside(o, q));
                // over a wall if need be, but not in another room or outside
                let away = !labels::inside(o, *c);
                let cost = if out { 100.0 } else { 0.0 } + if away { 1000.0 } else { 0.0 };
                (boxes, far + cost + less)
            })
            .collect();
        let best = field.take(&places, margin);
        let (lines, at) = (&ways[best / spots.len()].0, spots[best % spots.len()].0);
        for (k, (t, h)) in lines.iter().enumerate() {
            let c = line(at, k, lines.len());
            d.push("A-AREA", Some(&id), Shape::Text(c, *h, t.clone()));
        }
    }
    // how many bays a row has, near its middle
    for (_, it) in on.iter().filter(|(_, it)| it.kind == Kind::Parking) {
        let mids: Vec<Point2> = it
            .solids
            .iter()
            .filter_map(|s| outline(&s.profile))
            .map(|o| Point2::new((o[0].x + o[2].x) / 2.0, (o[0].y + o[2].y) / 2.0))
            .collect();
        let k = mids.len();
        if k == 0 {
            continue;
        }
        let bays = if k == 1 { "{0} bay" } else { "{0} bays" };
        let text = say::say(&p.language, bays, &[&bimowl_core::resolve::thousands(k)]);
        let far = |i: usize| (2 * i + 1).abs_diff(k) as f64;
        let places: Vec<_> = mids
            .iter()
            .enumerate()
            .map(|(i, c)| (vec![labels::text_box(*c, TEXT * 0.8, &text, n)], far(i)))
            .collect();
        let c = mids[field.take(&places, margin)];
        let id = it.id.to_string();
        d.push("A-PRKG", Some(&id), Shape::Text(c, TEXT * 0.8, text));
    }
    // the foot of each flight, on the side it starts from
    for (id, a, b, ramp) in ups {
        let text = ramp
            .as_ref()
            .map_or(say::word(&p.language, "UP"), |r| r.1.as_str());
        let l = len(sub(*b, *a)).max(1e-9);
        let along = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
        let side = Point2::new(-along.y, along.x);
        let s = size(TEXT);
        let mut at = Vec::new();
        // a ramp has room beside its arrow
        if let Some((width, _)) = ramp.as_ref().filter(|r| r.0 > 0.0) {
            let b = labels::text_box(*a, TEXT, text, n);
            let foot = (b.2 - b.0) / 2.0 + s;
            for back in [0.0, 2.0 * s, 4.0 * s] {
                for x in [-0.25, 0.25] {
                    at.push(add(add(*a, along, foot + back), side, x * width));
                }
            }
        }
        for back in [1.2, 2.0, 3.0, 0.0, -1.0, -2.0, -3.0, -4.0, -5.0, -6.0] {
            for x in [0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.0, -4.0, 5.0, -5.0] {
                at.push(add(add(*a, along, -back * s), side, x * s));
            }
        }
        let places: Vec<_> = at
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let b = vec![labels::text_box(*c, TEXT, text, n)];
                // in the stairwell, not behind its wall
                let out = if field.parted(*a, *c) { 200.0 } else { 0.0 };
                (b, i as f64 * 0.5 + out)
            })
            .collect();
        let c = at[field.take(&places, 0.0)];
        d.push("A-STAIR", Some(id), Shape::Text(c, TEXT, text.into()));
    }
    // how steep each roof face is, beside its arrow
    let level = on.first().map(|(i, _)| p.elements[*i].level.as_str());
    let mut slopes: Vec<(String, (Point2, Point2), f64)> = Vec::new();
    for (_, it) in on.iter().filter(|(_, it)| it.kind == Kind::Slab) {
        let faces = it.pitched.iter().filter(|r| !r.curved);
        let faces = faces.flat_map(planes);
        slopes.extend(faces.map(|f| (it.id.to_string(), fall(f), f.percent())));
    }
    let flat = falls(p, level.unwrap_or_default()).into_iter();
    slopes.extend(flat.filter_map(|(id, way, fall)| Some((id, way, fall?))));
    for (id, (tail, tip), percent) in slopes {
        let l = len(sub(tip, tail)).max(1e-9);
        let u = Point2::new((tip.x - tail.x) / l, (tip.y - tail.y) / l);
        let side = Point2::new(-u.y, u.x);
        let slope = say::decimal(&p.language, brief(percent));
        let text = say::say(&p.language, "{0}%", &[&slope]);
        let b = labels::text_box(tail, TEXT, &text, n);
        let half = (b.2 - b.0).hypotenuse(b.3 - b.1) / 2.0 + margin;
        let mid = add(tail, u, l / 2.0);
        let mut at = Vec::new();
        for k in [0.0, 0.3, -0.3, 0.6, -0.6] {
            for x in [1.0, -1.0, 1.6, -1.6] {
                at.push(add(add(mid, u, k * l), side, x * half));
            }
        }
        let places: Vec<_> = at
            .iter()
            .enumerate()
            .map(|(i, c)| (vec![labels::text_box(*c, TEXT, &text, n)], i as f64 * 0.1))
            .collect();
        let c = at[field.take(&places, margin)];
        d.push("A-ANNO", Some(&id), Shape::Text(c, TEXT, text));
    }
    // shafts by name; at its foot the floor is closed, so the cross is drawn here
    for s in p.shafts.iter().filter(|s| {
        let here = |l: &String| Some(l.as_str()) == level;
        s.levels.iter().any(here)
    }) {
        let ring = s.outline(p);
        let [a, _, c, _] = ring[..] else { continue };
        if s.levels.first().map(String::as_str) == level {
            d.push("S-SLAB-EDGE", None, Shape::Polygon(ring.clone()));
            let mid = |a: Point2, b: Point2| Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            let feet: Vec<Point2> = ups.iter().map(|u| mid(u.1, u.2)).collect();
            if !cars(p)
                .iter()
                .chain(&feet)
                .any(|c| labels::inside(&ring, *c))
            {
                d.push("S-SLAB-EDGE", None, Shape::Line(ring[0], ring[2]));
                d.push("S-SLAB-EDGE", None, Shape::Line(ring[1], ring[3]));
            }
        }
        let (h, mid) = (
            TEXT * 0.7,
            Point2::new((a.x + c.x) / 2.0, (a.y + c.y) / 2.0),
        );
        let text = match s.media.is_empty() {
            true => say::plain(p, &s.name),
            false => {
                let media: Vec<String> = s.media.iter().map(|m| say::plain(p, m)).collect();
                format!("{}: {}", say::plain(p, &s.name), media.join(", "))
            }
        };
        let mut at = Vec::new();
        for y in [0.0, 1.5, -1.5, 3.0, -3.0, 5.0, -5.0] {
            for x in [0.0, 3.0, -3.0, 6.0, -6.0] {
                at.push(Point2::new(mid.x + x * size(h), mid.y + y * size(h)));
            }
        }
        // or beside it
        let b = labels::text_box(mid, h, &text, n);
        let half = ((b.2 - b.0) + (c.x - a.x).abs()) / 2.0 + 2.0 * size(h);
        for x in [-half, half] {
            for y in [0.0, 1.5, -1.5] {
                at.push(Point2::new(mid.x + x, mid.y + y * size(h)));
            }
        }
        // one at an angle reaches further than its corners a and c
        if (a.x - ring[3].x).abs().min((a.y - ring[3].y).abs()) > 1.0 {
            for k in 0..4 {
                let (q, r) = (ring[k], ring[(k + 1) % 4]);
                let e = Point2::new((q.x + r.x) / 2.0 - mid.x, (q.y + r.y) / 2.0 - mid.y);
                let l = e.x.hypotenuse(e.y).max(1.0);
                for off in [
                    (b.2 - b.0) / 2.0 + 2.0 * size(h),
                    (b.2 - b.0) + 3.0 * size(h),
                ] {
                    let t = 1.0 + off / l;
                    at.push(Point2::new(mid.x + e.x * t, mid.y + e.y * t));
                }
            }
        }
        let places: Vec<_> = at
            .iter()
            .enumerate()
            .map(|(i, q)| (vec![labels::text_box(*q, h, &text, n)], i as f64 * 0.3))
            .collect();
        let at = at[field.take(&places, margin)];
        d.push("A-ANNO", None, Shape::Text(at, h, text));
    }
    if matches!(
        of,
        For::Power
            | For::Ceilings
            | For::Lux
            | For::Day
            | For::Fire
            | For::Sound
            | For::Ways
            | For::Cars
            | For::Access
    ) {
        return;
    }
    if of == For::Services {
        let runs = on.iter().filter(|(_, it)| it.kind.is_run());
        run_tags(p, &runs.copied().collect::<Vec<_>>(), (&mut field, n), d);
        return;
    }
    // the radius of each circle that walls, floors or holes follow, once
    let mut told: Vec<(Point2, f64)> = Vec::new();
    for (i, it) in on {
        let arcs = match &p.elements[*i].data {
            ElementData::Wall(w) => p
                .wall_track(&w.path)
                .and_then(|x| x.arc)
                .into_iter()
                .collect(),
            ElementData::Slab(_) | ElementData::Space(_) | ElementData::Ramp(_) => it.arcs.clone(),
            ElementData::Opening(o) if matches!(o.host, OpeningHost::Slab { .. }) => {
                it.arcs.clone()
            }
            _ => Vec::new(),
        };
        for arc in arcs {
            let (o, r) = (arc.center(), arc.radius());
            if told
                .iter()
                .any(|t| len(sub(t.0, o)) < 10.0 && (t.1 - r).abs() < 10.0)
            {
                continue;
            }
            told.push((o, r));
            let (h, text) = (TEXT * 0.7, format!("R {r:.0}"));
            let line = Track::bow(arc.a, arc.b, arc.rise());
            let mut at = Vec::new();
            for (k, share) in [0.5, 0.35, 0.65, 0.2, 0.8].into_iter().enumerate() {
                for off in [1.5, -1.5, 2.5, -2.5, 4.0, -4.0] {
                    let q = line.at(line.length() * share, off * size(h)).0;
                    at.push((q, k as f64 + f64::abs(off)));
                }
            }
            let places: Vec<_> = at
                .iter()
                .map(|(c, own)| (vec![labels::text_box(*c, h, &text, n)], *own))
                .collect();
            let at = at[field.take(&places, margin)].0;
            d.push("A-ANNO", Some(&it.id.to_string()), Shape::Text(at, h, text));
        }
    }
    // door and window tags: the type name beside the opening
    let mid = {
        let v: Vec<Point2> = cut_walls.iter().flatten().copied().collect();
        let n = v.len().max(1) as f64;
        Point2::new(
            v.iter().map(|q| q.x).sum::<f64>() / n,
            v.iter().map(|q| q.y).sum::<f64>() / n,
        )
    };
    // cars side by side have the same doors: the first one says it
    let first = |name: &str| {
        let shaft = name.rsplit_once('.').filter(|n| n.1 != "1");
        shaft.is_none_or(|n| {
            let mut lifts = p.elements.iter();
            !lifts.any(
                |e| matches!(&e.data, ElementData::Lift(x) if x.shaft == n.0 && e.name == name),
            )
        })
    };
    for (i, it) in on {
        let ty = match &p.elements[*i].data {
            ElementData::Door(_) if !first(&p.elements[*i].name) => continue,
            ElementData::Door(x) => &x.door_type,
            ElementData::Window(x) => &x.window_type,
            _ => continue,
        };
        let Some(f) = it
            .solids
            .first()
            .and_then(|s| outline(&s.profile))
            .and_then(|o| Frame::round(o, &it.arcs))
        else {
            continue;
        };
        let h = TEXT * 0.7;
        // inside the building first (the side nearer the middle of the plan), then slid along
        // the wall, further off, or on the other side
        let m = (f.u.0 + f.u.1) / 2.0;
        let b0 = labels::text_box(mid, h, ty, n);
        let half = if f.d.x.abs() > f.d.y.abs() {
            (b0.3 - b0.1) / 2.0
        } else {
            (b0.2 - b0.0) / 2.0
        };
        let near = |v: f64| len(sub(f.at(m, v), mid));
        let (v0, v1) = (f.v.0 - half, f.v.1 + half);
        let sides = if near(v0) <= near(v1) {
            [(v0, -1.0), (v1, 1.0)]
        } else {
            [(v1, 1.0), (v0, -1.0)]
        };
        let s = size(h);
        let mut at = Vec::new();
        for (k, (v, out)) in sides.into_iter().enumerate() {
            for off in [0.8, 1.5, 2.5, 3.5] {
                for x in [0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.0, -4.0] {
                    let own = 4.0 * k as f64 + 1.5 * (off - 0.8) + f64::abs(x);
                    at.push((f.at(m + x * s, v + out * off * s), own));
                }
            }
        }
        let places: Vec<_> = at
            .iter()
            .map(|(c, own)| (vec![labels::text_box(*c, h, ty, n)], *own))
            .collect();
        let at = at[field.take(&places, margin)].0;
        d.push(
            "A-ANNO",
            Some(&it.id.to_string()),
            Shape::Text(at, h, ty.clone()),
        );
    }
}

fn square(c: Point2, r: Mm) -> [Point2; 4] {
    [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| Point2::new(c.x + x, c.y + y))
}

/// What each run is, once: on its longest piece where that is wide enough, or beside one.
fn run_tags(p: &Project, on: &[(usize, &Item)], (field, n): (&mut Field, f64), d: &mut Drawing) {
    let h = TEXT * 0.7;
    let s = svg::text_size(h, n) * n;
    for (i, it) in on {
        let (Some(text), Some(layer)) = (run_text(p, *i, it), section::line_layer(it.kind)) else {
            continue;
        };
        let mut pieces: Vec<Frame> = (it.solids.iter())
            .filter_map(|x| match x.profile {
                Profile::Circle { center: c, radius } => Frame::of(&square(c, radius)),
                _ => outline(&x.profile).and_then(Frame::of),
            })
            .collect();
        if it.kind == Kind::Drain {
            pieces.truncate(1);
        }
        let long = |f: &Frame| f.u.1 - f.u.0;
        pieces.sort_by(|a, b| long(b).total_cmp(&long(a)));
        let zero = Point2::new(0.0, 0.0);
        let b = labels::text_box(zero, h, &text, n);
        let (w, t) = ((b.2 - b.0) / 2.0, (b.3 - b.1) / 2.0);
        let mut at: Vec<(Point2, f64)> = Vec::new();
        for (k, f) in pieces.iter().take(4).enumerate() {
            let mid = (f.v.0 + f.v.1) / 2.0;
            // half the label across the piece
            let half = w * f.n.x.abs() + t * f.n.y.abs();
            let beside = (f.v.1 - f.v.0) / 2.0 + half + 0.4 * s;
            for share in [0.5, 0.35, 0.65, 0.2, 0.8] {
                let u = f.u.0 + long(f) * share;
                let own = 2.0 * k as f64 + 4.0 * f64::abs(share - 0.5);
                at.push((f.at(u, mid), own));
                for (side, more) in [(1.0, 0.0), (-1.0, 0.1), (1.0, 1.5), (-1.0, 1.6)] {
                    let off = side * (beside + f64::floor(more) * s);
                    at.push((f.at(u, mid + off), own + 1.0 + 2.0 * more));
                }
            }
        }
        if at.is_empty() {
            continue;
        }
        let places: Vec<_> = at
            .iter()
            .map(|(c, own)| (vec![labels::text_box(*c, h, &text, n)], *own))
            .collect();
        let c = at[field.take(&places, 0.0)].0;
        d.push(layer, Some(&it.id.to_string()), Shape::Text(c, h, text));
    }
}

/// Places for a label in an outline: the centroid, then a lattice over its box, near ones first;
/// each with what its distance costs.
fn spots(o: &[Point2], step: f64) -> Vec<(Point2, f64)> {
    let c = centroid(o);
    let ext = |g: &dyn Fn(&Point2) -> f64| {
        o.iter()
            .map(g)
            .fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
    };
    let ((x0, x1), (y0, y1)) = (ext(&|q| q.x), ext(&|q| q.y));
    // no more than 30 steps to a side, however large the space
    let step = step.max((x1 - x0).max(y1 - y0) / 60.0);
    let k = |a: f64| (a / step).floor() as i64;
    let mut v = vec![(c, 0.0)];
    for i in -k(c.x - x0)..=k(x1 - c.x) {
        for j in -k(c.y - y0)..=k(y1 - c.y) {
            let q = Point2::new(c.x + i as f64 * step, c.y + j as f64 * step);
            v.push((q, 0.5 * ((i * i + j * j) as f64).sqrt()));
        }
    }
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v
}

/// Corners of the balconies on `level`.
fn balcony_points(p: &Project, level: &str) -> Vec<Point2> {
    p.elements_on(level)
        .filter_map(|e| match &e.data {
            ElementData::Slab(s) if s.balcony => Some(&s.boundary),
            _ => None,
        })
        .flatten()
        .filter_map(|a| p.grid.resolve(a))
        .collect()
}

/// Where the bubbles of axes at `at` stand: over their axes, and those of near ones just far enough
/// apart, moved as little as possible (runs that would meet share the way).
fn apart(at: &[Mm]) -> Vec<Mm> {
    let gap = 2.0 * BUBBLE + 50.0;
    let mut order: Vec<usize> = (0..at.len()).collect();
    order.sort_by(|a, b| at[*a].total_cmp(&at[*b]));
    // less their own places in the row they only have to rise
    let mut runs: Vec<(Mm, usize)> = Vec::new();
    for (k, i) in order.iter().enumerate() {
        runs.push((at[*i] - k as f64 * gap, 1));
        while let [.., (a, n), (b, m)] = runs[..]
            && a > b
        {
            runs.truncate(runs.len() - 2);
            runs.push(((a * n as f64 + b * m as f64) / (n + m) as f64, n + m));
        }
    }
    let mut out = at.to_vec();
    let rise = runs.iter().flat_map(|(v, n)| std::iter::repeat_n(*v, *n));
    for ((k, i), v) in order.iter().enumerate().zip(rise) {
        out[*i] = v + k as f64 * gap;
    }
    out
}

/// An axis from `lo` to `hi` along the drawing and the bubble at `hi`, `moved` aside with a bent line.
fn axis(
    (lo, hi): (Mm, Mm),
    (at, moved): (Mm, Mm),
    place: &dyn Fn(Mm, Mm) -> Point2,
    name: &str,
    d: &mut Drawing,
) {
    let mut line = |a, b| d.push("S-GRID", None, Shape::Line(a, b));
    let toward = if hi > lo { 1.0 } else { -1.0 };
    if (moved - at).abs() < 1.0 {
        line(place(at, lo), place(at, hi));
    } else {
        let bend = hi - toward * BUBBLE;
        line(place(at, lo), place(at, bend));
        line(place(at, bend), place(moved, hi));
    }
    let c = place(moved, hi + toward * BUBBLE);
    d.push("S-GRID", None, Shape::Circle(c, BUBBLE));
    d.push("S-GRID", None, Shape::Text(c, TEXT * 1.4, name.into()));
}

/// The axes of one set, their bubbles apart.
fn axes(
    set: &[bimowl_core::model::Axis],
    ends: (Mm, Mm),
    place: &dyn Fn(Mm, Mm) -> Point2,
    d: &mut Drawing,
) {
    let at: Vec<Mm> = set.iter().map(|a| a.position).collect();
    for (a, moved) in set.iter().zip(apart(&at)) {
        axis(ends, (a.position, moved), place, &a.name, d);
    }
}

/// Grid lines past the outer axes with a named bubble at the top / left end, outside `out`.
fn grid(p: &Project, out: &[Point2], d: &mut Drawing) {
    let ext = |v: &[bimowl_core::model::Axis]| {
        v.iter().fold((f64::MAX, f64::MIN), |(a, b), x| {
            (a.min(x.position), b.max(x.position))
        })
    };
    let ((x0, x1), (y0, y1)) = (ext(&p.grid.x), ext(&p.grid.y));
    if p.grid.x.is_empty() || p.grid.y.is_empty() {
        return;
    }
    let x0 = out.iter().fold(x0, |v, q| v.min(q.x));
    let y1 = out.iter().fold(y1, |v, q| v.max(q.y));
    let up = |a, b| Point2::new(a, b);
    let beside = |a, b| Point2::new(b, a);
    axes(&p.grid.x, (y0 - GRID_EXT, y1 + GRID_EXT), &up, d);
    axes(&p.grid.y, (x1 + GRID_EXT, x0 - GRID_EXT), &beside, d);
    // a part at an angle: bubbles at its far ends, away from the building
    for t in &p.grid.turned {
        let ((x0, x1), (y0, y1)) = (ext(&t.x), ext(&t.y));
        let up = |a, b| t.place(Point2::new(a, b));
        let beside = |a, b| t.place(Point2::new(b, a));
        axes(&t.x, (y0, y1 + GRID_EXT), &up, d);
        axes(&t.y, (x0, x1 + GRID_EXT), &beside, d);
    }
}

/// The middle of each car of a lift.
fn cars(p: &Project) -> Vec<Point2> {
    let of = |e: &bimowl_core::model::Element| {
        let ElementData::Lift(x) = &e.data else {
            return None;
        };
        let (a, c) = (
            p.grid.resolve(x.car.first()?)?,
            p.grid.resolve(x.car.get(2)?)?,
        );
        Some(Point2::new((a.x + c.x) / 2.0, (a.y + c.y) / 2.0))
    };
    p.elements.iter().filter_map(of).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubbles_stand_apart() {
        assert_eq!(apart(&[0.0, 5000.0, 6000.0]), [0.0, 5000.0, 6000.0]);
        // two near ones share the way, whatever their order
        assert_eq!(apart(&[5400.0, 0.0, 5000.0]), [5625.0, 0.0, 4775.0]);
        // a run that would push the next one takes it along
        assert_eq!(apart(&[9000.0, 9300.0, 9600.0]), [8450.0, 9300.0, 10150.0]);
    }

    #[test]
    fn an_arc_is_as_big_as_what_is_drawn_of_it() {
        // 53 to 127 degrees of a circle of 10 m: 12 m wide, 2 m high
        let arc = |from, to| Shape::Arc(Point2::new(0.0, 0.0), 10_000.0, from, to);
        let of = |shape| {
            let mut d = Drawing::default();
            d.push("A-WALL", None, shape);
            let b = d.bounds();
            [b.0, b.1, b.2, b.3].map(|v| v.round() as i64)
        };
        assert_eq!(of(arc(53.1301, 126.8699)), [-6000, 8000, 6000, 10000]);
        assert_eq!(of(arc(270.0, 90.0)), [0, -10000, 10000, 10000]);
    }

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
