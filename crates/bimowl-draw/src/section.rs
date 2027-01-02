// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Vertical sections along a declared `section` line (D-044) and elevations (D-045).
//!
//! Drawing coordinates: x = distance along the cut, left to right as the viewer sees it
//! (looking towards `look`), y = height above project zero. Elements the plane crosses are
//! cut (outline plus fill, voids left out); elements behind the plane up to the next grid
//! axis of the cut's set are drawn in projection as outlines. Level lines with elevations,
//! a level dimension chain and the crossing grid axes complete the sheet.

use super::hide::{Side, Sides};
use super::{Drawing, Labels, Paper, Shape, TEXT, circle_points};
use crate::say;
use bimowl_core::math::Exact;
use bimowl_core::model::{
    AxisDir, ElementData, Joints, Kind, Look, Mm, Point2, Project, Section, SectionCut, Track,
};
use bimowl_geom::leans::less;
use bimowl_geom::poly::covers as covers_all;
use bimowl_geom::roof::Face;
use bimowl_geom::{Geometry, Item, Prism, Profile, Rake, Slope};

/// Distance the drawing extends past the section ends (catches walls centred on the end axes).
const END_MARGIN: Mm = 1000.0;
/// How deep a section shows the ground, and paving on it.
const SOIL: Mm = 300.0;
const PAVING: Mm = 100.0;
/// Balconies and eaves come out so far at most: with more beyond the end of a section it ends in the building.
const ROUND: Mm = 2500.0;
/// Depth of projection when no grid axis lies behind the cut.
const DEFAULT_DEPTH: Mm = 8000.0;

/// Rectangle in section coordinates: (s0, z0, s1, z1).
pub(crate) type Rect = (f64, f64, f64, f64);

fn rings(p: &Profile) -> Vec<Vec<Point2>> {
    match p {
        Profile::Polygon { outer, holes } => std::iter::once(outer.clone())
            .chain(holes.iter().cloned())
            .collect(),
        Profile::Circle { center, radius } => vec![circle_points(*center, *radius)],
    }
}

/// The plane: origin, look direction (depth) and right direction (drawing x).
struct Plane {
    o: Point2,
    look: Point2,
    right: Point2,
}

impl Plane {
    fn depth(&self, q: Point2) -> f64 {
        (q.x - self.o.x) * self.look.x + (q.y - self.o.y) * self.look.y
    }
    fn s(&self, q: Point2) -> f64 {
        q.x * self.right.x + q.y * self.right.y
    }
    /// The point of the plane at `s`, in plan.
    fn at(&self, s: f64) -> Point2 {
        let s = s - self.s(self.o);
        Point2::new(self.o.x + self.right.x * s, self.o.y + self.right.y * s)
    }
    /// A ramp as it is seen: the hull of its corners; a curved one as its two sides.
    fn seen(&self, r: &Slope) -> Vec<Vec<Point2>> {
        if r.line.arc.is_some() || !r.breaks().is_empty() {
            return r
                .sides()
                .iter()
                .map(|side| {
                    let up = side.iter().map(|q| Point2::new(self.s(*q), r.top(*q)));
                    let down = side.iter().rev();
                    let down = down.map(|q| Point2::new(self.s(*q), r.top(*q) - r.thickness));
                    up.chain(down).collect()
                })
                .collect();
        }
        let ends = |q: &Point2| {
            let z = r.top(*q);
            [z - r.thickness, z].map(|z| Point2::new(self.s(*q), z))
        };
        vec![hull(r.outline().iter().flat_map(ends).collect())]
    }
    /// The exact body of a ramp, a leaning column or a roof as it is seen; `None` for upright
    /// ones.
    fn exact(&self, it: &Item) -> Option<Vec<Vec<Point2>>> {
        if let Some(r) = &it.slope {
            return Some(self.seen(r));
        }
        if let Some(r) = &it.pitched {
            let ends = |f: &Face| -> Vec<Point2> {
                let at = |q: &Point2| [f.bottom(*q), f.top(*q)].map(|z| Point2::new(self.s(*q), z));
                f.ring.iter().flat_map(at).collect()
            };
            let faces = r.whole().iter().map(ends);
            // the eaves of a dormer go on in the plane of its roof
            let mut planes: Vec<(Point2, Vec<Point2>)> = Vec::new();
            for f in r.whole().iter().filter(|_| it.kind == Kind::Slab) {
                match planes.iter_mut().find(|x| x.0 == f.climb) {
                    Some(x) => x.1.extend(ends(f)),
                    None => planes.push((f.climb, ends(f))),
                }
            }
            // the top of a wall under a roof never goes in; a round roof has no edges
            return Some(match it.kind {
                _ if r.curved => vec![hull(faces.flatten().collect())],
                Kind::Wall => vec![hull(faces.flatten().collect())],
                Kind::Slab => {
                    let all = planes.into_iter().map(|x| hull(x.1));
                    all.filter(|h| h.len() > 2).collect()
                }
                _ => faces.map(hull).filter(|h| h.len() > 2).collect(),
            });
        }
        let r = it.rake.as_ref()?;
        let ends =
            |(a, b): (Point2, Point2)| [Point2::new(self.s(a), r.z0), Point2::new(self.s(b), r.z1)];
        Some(vec![hull(r.edges().into_iter().flat_map(ends).collect())])
    }
    /// What of a stair is cut, and what stands behind: its steps, its slab or its strings.
    fn stair(&self, it: &Item, depth: f64) -> [Vec<Vec<Point2>>; 2] {
        let mut out = [Vec::new(), Vec::new()];
        let quad = |(a, b): (f64, f64), z0: Mm, (c, e): (f64, f64), z1: Mm| {
            vec![
                Point2::new(a, z0),
                Point2::new(b, z0),
                Point2::new(e, z1),
                Point2::new(c, z1),
            ]
        };
        let seen = |d: (f64, f64)| d.1 > 0.0 && d.0 <= depth;
        for s in it.parts.iter().flat_map(|x| &x.solids) {
            let hit = self.cut(&s.profile);
            out[0].extend(hit.iter().map(|x| quad(*x, s.z0, *x, s.z1)));
            let (d, x) = self.extent(&s.profile);
            if hit.is_empty() && seen(d) {
                out[1].push(quad(x, s.z0, x, s.z1));
            }
        }
        for r in it.parts.iter().flat_map(|x| &x.rakes) {
            let (foot, head) = (r.at(r.z0), r.at(r.z1));
            let hit = (self.cut(&foot), self.cut(&head));
            if let ([a], [b]) = (&hit.0[..], &hit.1[..]) {
                out[0].push(quad(*a, r.z0, *b, r.z1));
                continue;
            }
            let ((d, a), (_, b)) = (self.extent(&foot), self.extent(&head));
            if seen(d) {
                out[1].push(quad(a, r.z0, b, r.z1));
            }
        }
        out
    }
    /// Where the plane cuts a leaning column.
    fn through(&self, r: &Rake) -> Vec<Point2> {
        let edges = r.edges();
        let n = edges.len();
        let ring = |up: bool| -> Vec<(Point2, Mm)> {
            let at = |e: &(Point2, Point2)| if up { (e.1, r.z1) } else { (e.0, r.z0) };
            edges.iter().map(at).collect()
        };
        let (low, high) = (ring(false), ring(true));
        let sides = (0..n).flat_map(|i| {
            let j = (i + 1) % n;
            [(low[i], high[i]), (low[i], low[j]), (high[i], high[j])]
        });
        let hits = sides.filter_map(|((a, za), (b, zb))| {
            let (da, db) = (self.depth(a), self.depth(b));
            if (da > 0.0) == (db > 0.0) {
                return None;
            }
            let t = da / (da - db);
            let (sa, sb) = (self.s(a), self.s(b));
            Some(Point2::new(sa + (sb - sa) * t, za + (zb - za) * t))
        });
        hull(hits.collect())
    }
    /// Intervals of `s` where the plane crosses the profile (even-odd over all rings).
    fn cut(&self, p: &Profile) -> Vec<(f64, f64)> {
        let mut xs = Vec::new();
        for ring in rings(p) {
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                let (da, db) = (self.depth(a), self.depth(b));
                // half-open rule: a vertex on the plane counts on the positive side
                // (or within a hair of it, so that the foot and the head of a round wall agree)
                if (da > -1e-6) != (db > -1e-6) {
                    let t = da / (da - db);
                    xs.push(self.s(a) + (self.s(b) - self.s(a)) * t);
                }
            }
        }
        xs.sort_by(f64::total_cmp);
        xs.chunks(2)
            .filter(|c| c.len() == 2 && c[1] - c[0] > 1e-6)
            .map(|c| (c[0], c[1]))
            .collect()
    }
    /// Depth range and `s` range of a profile.
    fn extent(&self, p: &Profile) -> ((f64, f64), (f64, f64)) {
        let mut d = (f64::MAX, f64::MIN);
        let mut s = (f64::MAX, f64::MIN);
        for q in rings(p).into_iter().flatten() {
            let (a, b) = (self.depth(q), self.s(q));
            d = (d.0.min(a), d.1.max(a));
            s = (s.0.min(b), s.1.max(b));
        }
        (d, s)
    }
}

impl Plane {
    /// Depth range and `s` range of a ramp or a leaning column.
    fn whole(&self, it: &Item) -> ((f64, f64), (f64, f64)) {
        let ring = match (&it.slope, &it.rake) {
            (Some(r), _) => r.outline(),
            (_, Some(r)) => r.edges().into_iter().flat_map(|e| [e.0, e.1]).collect(),
            _ => it
                .pitched
                .iter()
                .flat_map(|r| rings(&r.plan))
                .flatten()
                .collect(),
        };
        self.extent(&Profile::Polygon {
            outer: ring,
            holes: Vec::new(),
        })
    }
}

impl Plane {
    /// The sides of a body that look at us. `opaque` says of upright ones whether they hide what
    /// is behind them; a wall, a column or a roof that slopes does.
    fn sides(&self, of: usize, it: &Item, (_, z0, _, z1): Rect, opaque: bool) -> Vec<Side> {
        let mut out = Vec::new();
        let hides = matches!(it.kind, Kind::Wall | Kind::Column | Kind::Slab);
        let seen = |q: Point2, z: f64| (Point2::new(self.s(q), z), self.depth(q));
        // counter-clockwise in plan: what is outside is to the right of an edge
        let looks = |a: Point2, b: Point2| {
            let out = Point2::new(b.y - a.y, a.x - b.x);
            out.x * self.look.x + out.y * self.look.y < -1e-6
        };
        if let Some(r) = &it.pitched {
            for f in &r.faces {
                let n = f.ring.len();
                let climb = f.climb.x * self.look.x + f.climb.y * self.look.y;
                let whole = |z: &dyn Fn(Point2) -> f64| -> Vec<_> {
                    f.ring.iter().map(|q| seen(*q, z(*q))).collect()
                };
                if climb > 1e-6 && it.kind == Kind::Slab {
                    out.extend(Side::new(of, &whole(&|q| f.top(q))));
                }
                if climb < -1e-6 && it.kind == Kind::Slab {
                    out.extend(Side::new(of, &whole(&|q| f.bottom(q))));
                }
                for (a, b) in (0..n).map(|i| (f.ring[i], f.ring[(i + 1) % n])) {
                    if looks(a, b) {
                        let quad = [
                            (a, f.bottom(a)),
                            (b, f.bottom(b)),
                            (b, f.top(b)),
                            (a, f.top(a)),
                        ];
                        out.extend(Side::new(of, &quad.map(|(q, z)| seen(q, z))));
                    }
                }
            }
        } else if let Some(r) = &it.rake {
            let e = r.edges();
            let n = e.len();
            for i in 0..n {
                let ((a, c), (b, d)) = (e[i], e[(i + 1) % n]);
                let quad = [(a, r.z0), (b, r.z0), (d, r.z1), (c, r.z1)];
                out.extend(Side::new(of, &quad.map(|(q, z)| seen(q, z))).filter(|_| looks(a, b)));
            }
        } else if it.slope.is_none() {
            let level = |s: &&Prism| (s.z0 - z0).abs() < 1e-6 && (s.z1 - z1).abs() < 1e-6;
            for s in it.solids.iter().filter(level) {
                for ring in rings(&s.profile) {
                    let n = ring.len();
                    for (a, b) in (0..n).map(|i| (ring[i], ring[(i + 1) % n])) {
                        if looks(a, b) {
                            let quad = [(a, z0), (b, z0), (b, z1), (a, z1)];
                            out.extend(Side::new(of, &quad.map(|(q, z)| seen(q, z))));
                        }
                    }
                }
            }
        }
        let hides = match it.pitched.is_some() || it.rake.is_some() {
            true => hides,
            false => opaque,
        };
        for side in &mut out {
            side.hides = hides;
        }
        out
    }
}

/// Convex outline around points, counter-clockwise (monotone chain).
pub(crate) fn hull(mut p: Vec<Point2>) -> Vec<Point2> {
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |it: &mut dyn Iterator<Item = &Point2>| {
        let mut h: Vec<Point2> = Vec::new();
        for &q in it {
            while let [.., a, b] = h[..] {
                if (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x) > 1e-3 {
                    break;
                }
                h.pop();
            }
            h.push(q);
        }
        h.pop();
        h
    };
    let mut out = half(&mut p.iter());
    out.extend(half(&mut p.iter().rev()));
    out
}

/// `r` minus every rectangle in `holes`, as disjoint rectangles.
fn rect_minus(r: Rect, holes: &[Rect]) -> Vec<Rect> {
    let Some((h, rest)) = holes.split_first() else {
        return vec![r];
    };
    let (s0, z0, s1, z1) = (r.0.max(h.0), r.1.max(h.1), r.2.min(h.2), r.3.min(h.3));
    if s1 - s0 < 1e-6 || z1 - z0 < 1e-6 {
        return rect_minus(r, rest);
    }
    let mut parts = Vec::new();
    if s0 > r.0 {
        parts.push((r.0, r.1, s0, r.3));
    }
    if s1 < r.2 {
        parts.push((s1, r.1, r.2, r.3));
    }
    if z0 > r.1 {
        parts.push((s0, r.1, s1, z0));
    }
    if z1 < r.3 {
        parts.push((s0, z1, s1, r.3));
    }
    parts
        .into_iter()
        .flat_map(|p| rect_minus(p, rest))
        .collect()
}

fn rect_pts(r: Rect) -> Vec<Point2> {
    vec![
        Point2::new(r.0, r.1),
        Point2::new(r.2, r.1),
        Point2::new(r.2, r.3),
        Point2::new(r.0, r.3),
    ]
}

/// The underside and the top of a cut piece, both from left to right.
type Piece = (Vec<Point2>, Vec<Point2>);

fn near(a: Point2, b: Point2) -> bool {
    (a.x - b.x).abs() < 0.01 && (a.y - b.y).abs() < 0.01
}

/// Puts pieces together where one ends at the full height at which another begins.
fn chain(mut pieces: Vec<Piece>) -> Vec<Piece> {
    let ends = |p: &Piece| (p.0[p.0.len() - 1], p.1[p.1.len() - 1]);
    pieces.sort_by(|a, b| {
        let (p, q) = (a.0[0], b.0[0]);
        p.x.total_cmp(&q.x).then(p.y.total_cmp(&q.y))
    });
    let mut out: Vec<Piece> = Vec::new();
    for p in pieces {
        let left = out.iter_mut().find(|o| {
            let (low, high) = ends(o);
            near(low, p.0[0]) && near(high, p.1[0]) && !near(low, high)
        });
        match left {
            Some(o) => {
                o.0.extend(&p.0[1..]);
                o.1.extend(&p.1[1..]);
            }
            None => out.push(p),
        }
    }
    out
}

/// A piece under a plane that falls, cut between `a` and `b`, less the holes in it.
fn under_plane(pl: &Plane, f: &Face, (a, b): (f64, f64), holes: &[Rect]) -> Vec<Piece> {
    let mut stops = vec![a, b];
    let here = holes.iter().filter(|h| h.2 > a && h.0 < b);
    stops.extend(here.flat_map(|h| [h.0.max(a), h.2.min(b)]));
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|x, y| (*x - *y).abs() < 1e-6);
    let mut out = Vec::new();
    for w in stops.windows(2) {
        let (p, q) = (pl.at(w[0]), pl.at(w[1]));
        let level = |z0: f64, z1: f64| vec![Point2::new(w[0], z0), Point2::new(w[1], z1)];
        let mid = (w[0] + w[1]) / 2.0;
        let mut z = (f.bottom(p), f.bottom(q));
        let mut gaps: Vec<&Rect> = holes.iter().filter(|h| h.0 < mid && h.2 > mid).collect();
        gaps.sort_by(|x, y| x.1.total_cmp(&y.1));
        for h in gaps {
            if h.1 > z.0 {
                out.push((level(z.0, z.1), level(h.1, h.1)));
            }
            z = (z.0.max(h.3), z.1.max(h.3));
        }
        let top = (f.top(p), f.top(q));
        if top.0 >= z.0 && top.1 >= z.1 {
            out.push((level(z.0, z.1), level(top.0, top.1)));
        }
    }
    out
}

/// The outline of a piece from its underside and its top; sides may close to a tip.
fn closed((mut shape, mut top): Piece) -> Vec<Point2> {
    top.reverse();
    shape.extend(top);
    shape.dedup_by(|a, b| near(*a, *b));
    if shape.len() > 1 && near(shape[0], shape[shape.len() - 1]) {
        shape.pop();
    }
    shape
}

/// Layers for a cut element: outline and fill.
fn cut_layers(kind: Kind) -> Option<(&'static str, &'static str)> {
    match kind {
        Kind::Wall => Some(("A-WALL", "A-WALL-HATCH")),
        Kind::Column | Kind::Beam => Some(("S-COLS", "S-COLS-HATCH")),
        Kind::Slab => Some(("S-SLAB", "S-SLAB-HATCH")),
        Kind::Footing => Some(("S-FNDN", "S-FNDN-HATCH")),
        Kind::Stair => Some(("A-STAIR", "A-STAIR")),
        Kind::Ramp => Some(("S-SLAB", "S-SLAB-HATCH")),
        _ => None,
    }
}

/// Whether the plane cuts a round run square: a circle as wide and high as `size`.
fn round(p: &Project, i: usize, size: (f64, f64)) -> bool {
    let ElementData::Run(r) = &p.elements[i].data else {
        return false;
    };
    let t = p.types.run.get(&(r.kind, r.run_type.clone()));
    let round = t.is_some_and(|t| matches!(t.section, Section::Circle { .. }));
    round && (size.0 - size.1).abs() < 1.0
}

/// Layer for an element seen in projection or cut without fill.
pub(crate) fn line_layer(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Door => Some("A-DOOR"),
        Kind::Window => Some("A-GLAZ"),
        Kind::Railing => Some("A-HRAL"),
        Kind::Duct => Some("M-DUCT"),
        Kind::Pipe => Some("P-PIPE"),
        Kind::Tray => Some("E-TRAY"),
        Kind::Piece => Some("A-FURN"),
        Kind::Lift => Some("A-LIFT"),
        Kind::Drain => Some("P-STRM"),
        Kind::Wall | Kind::Column | Kind::Beam | Kind::Stair | Kind::Ramp => Some("A-WALL-PRJ"),
        _ => None,
    }
}

/// The section named `name`, or `None` if the project declares no such section.
pub fn section(p: &Project, g: &Geometry, name: &str) -> Option<Drawing> {
    section_on(p, g, name, &Paper::default())
}

pub(crate) fn section_on(p: &Project, g: &Geometry, name: &str, paper: &Paper) -> Option<Drawing> {
    let c = p.sections.iter().find(|c| c.name == name)?;
    Some(cut_on(p, g, c, &Reach::of(p, g, c), paper).0)
}

/// How far a section goes: along the cut, behind it, and from where to where at least in height.
pub(crate) struct Reach {
    pub range: (f64, f64),
    look: Point2,
    depth: f64,
    pub heights: (f64, f64),
}

impl Reach {
    pub fn of(p: &Project, g: &Geometry, c: &SectionCut) -> Reach {
        // `look east` on turned axes is their east
        let part = p.grid.part(&c.axis);
        let look = part.map_or(c.look.dir(), |t| t.turn(c.look.dir()));
        let mut out = Reach {
            range: (0.0, 0.0),
            look,
            depth: depth_limit(p, c),
            heights: (f64::MAX, f64::MIN),
        };
        let pl = out.plane(c);
        let (sa, sb) = (pl.s(c.line.0), pl.s(c.line.1));
        let ends = (sa.min(sb) - END_MARGIN, sa.max(sb) + END_MARGIN);
        out.range = out_to_pools(p, g, &pl, ends);
        out
    }

    fn plane(&self, c: &SectionCut) -> Plane {
        Plane {
            o: c.line.0,
            look: self.look,
            right: Point2::new(self.look.y, -self.look.x),
        }
    }
}

/// What a plane through `at` with `look` before the viewer cuts between two places on it, without the levels,
/// axes and runs round it.
pub(crate) fn strip(
    p: &Project,
    g: &Geometry,
    (at, look): (Point2, Point2),
    range: (f64, f64),
) -> Vec<super::Prim> {
    let c = SectionCut {
        name: String::new(),
        axis: String::new(),
        from: String::new(),
        to: String::new(),
        look: Look::North,
        offset: 0.0,
        line: (at, at),
    };
    let reach = Reach {
        range,
        look,
        depth: 0.0,
        heights: (f64::MAX, f64::MIN),
    };
    let own = ["A-WALL", "A-GLAZ", "A-DOOR", "A-HRAL", "A-CLNG", "A-STAIR"];
    let all = cut_on(p, g, &c, &reach, &Paper::default()).0.prims;
    let keep = |x: &super::Prim| {
        let earth = x.id.is_none() && x.layer.starts_with("S-SLAB");
        let built = x.layer.starts_with("S-") || own.iter().any(|l| x.layer.starts_with(l));
        earth || x.id.is_some() && built
    };
    all.into_iter().filter(keep).collect()
}

/// The section `c`, which may be that of another state of the building, and the heights it reaches.
pub(crate) fn cut_on(
    p: &Project,
    g: &Geometry,
    c: &SectionCut,
    reach: &Reach,
    paper: &Paper,
) -> (Drawing, (f64, f64)) {
    let (pl, (lo, hi), depth) = (reach.plane(c), reach.range, reach.depth);
    let mut d = Drawing {
        title: say::say(
            &p.language,
            &format!("{{0}} section {{1}} along {{2}} (look {})", c.look.name()),
            &[&p.name, &c.name, &c.axis],
        ),
        prims: Vec::new(),
        arcs: Vec::new(),
        within: false,
        free: false,
        paper: *paper,
        language: p.language.clone(),
    };
    let clip = |a: f64, b: f64| (a.max(lo), b.min(hi));
    let (mut zmin, mut zmax) = reach.heights;
    // cut elements first; their pieces hide what lies behind them
    let mut solid: Vec<Rect> = Vec::new();
    let mut cut = vec![false; g.items.len()];
    let mut names: Vec<(&'static str, usize, Point2)> = Vec::new();
    for (k, it) in g.items.iter().enumerate() {
        let id = it.id.to_string();
        let voids: Vec<Rect> = it
            .voids
            .iter()
            .flat_map(|v| {
                pl.cut(&v.profile)
                    .into_iter()
                    .map(|(a, b)| (a, v.z0, b, v.z1))
            })
            .collect();
        if let (Some(ramp), None) = (&it.slope, &it.pitched) {
            for (a, b) in pl.cut(&Profile::Polygon {
                outer: ramp.outline(),
                holes: Vec::new(),
            }) {
                let (a, b) = clip(a, b);
                if b - a < 1e-6 {
                    continue;
                }
                cut[k] = true;
                let top = |s: f64| ramp.top(pl.at(s));
                let (ta, tb, t) = (top(a), top(b), ramp.thickness);
                zmin = zmin.min(ta.min(tb) - t);
                zmax = zmax.max(ta.max(tb));
                let shape = vec![
                    Point2::new(a, ta - t),
                    Point2::new(b, tb - t),
                    Point2::new(b, tb),
                    Point2::new(a, ta),
                ];
                let fill = Shape::Hatch(shape.clone(), "concrete".into());
                d.push("S-SLAB-HATCH", Some(&id), fill);
                d.push("S-SLAB", Some(&id), Shape::Polygon(shape));
            }
            continue;
        }
        if it.kind == Kind::Stair && !it.parts.is_empty() {
            let inside = |q: &Point2| q.x > lo - 1e-6 && q.x < hi + 1e-6;
            for (i, mut all) in pl.stair(it, depth).into_iter().enumerate() {
                all.retain(|r| r.iter().all(inside));
                for r in &all {
                    for q in r {
                        (zmin, zmax) = (zmin.min(q.y), zmax.max(q.y));
                    }
                    if i == 0 {
                        let fill = Shape::Hatch(r.clone(), it.material.clone());
                        d.push("S-SLAB-HATCH", Some(&id), fill);
                    }
                }
                let line = ["S-SLAB", "A-WALL-PRJ"][i];
                for (a, b) in super::strings::outline(&all) {
                    d.push(line, Some(&id), Shape::Line(a, b));
                }
            }
            cut[k] = true;
            continue;
        }
        // a skylight: its frame and its panes
        if let (Kind::Window, Some(_)) = (it.kind, &it.pitched) {
            for f in it.parts.iter().flat_map(|x| &x.faces) {
                let ring = Profile::poly(f.ring.clone());
                for (a, b) in pl.cut(&ring) {
                    let (a, b) = clip(a, b);
                    if b - a > 1e-6 {
                        cut[k] = true;
                        let (p, q) = (pl.at(a), pl.at(b));
                        let shape = vec![
                            Point2::new(a, f.bottom(p)),
                            Point2::new(b, f.bottom(q)),
                            Point2::new(b, f.top(q)),
                            Point2::new(a, f.top(p)),
                        ];
                        d.push("A-GLAZ", Some(&id), Shape::Polygon(shape));
                    }
                }
            }
            continue;
        }
        if let (Some(r), Some((line, fill))) = (&it.pitched, cut_layers(it.kind)) {
            let track = match &p.elements[k].data {
                ElementData::Wall(w) if !it.layers.is_empty() => p.wall_track(&w.path),
                _ => None,
            };
            let straight = track.filter(|t| t.arc.is_none());
            for l in it.layers.iter().filter(|_| straight.is_some()) {
                let mut pieces: Vec<Piece> = Vec::new();
                for f in r
                    .faces
                    .iter()
                    .filter_map(|f| f.strip(straight.as_ref()?, l.at))
                {
                    for (a, b) in pl.cut(&Profile::poly(f.ring.clone())) {
                        let (a, b) = clip(a, b);
                        if b - a > 1e-6 {
                            pieces.extend(under_plane(&pl, &f, (a, b), &voids));
                        }
                    }
                }
                for shape in chain(pieces).into_iter().map(closed) {
                    let filled = Shape::Hatch(shape.clone(), l.material.clone());
                    d.push(fill, Some(&id), filled);
                    d.push("A-WALL-LAYR", Some(&id), Shape::Polygon(shape));
                }
            }
            let mut pieces: Vec<Piece> = Vec::new();
            for f in &r.faces {
                let ring = Profile::Polygon {
                    outer: f.ring.clone(),
                    holes: Vec::new(),
                };
                for (a, b) in pl.cut(&ring) {
                    let (a, b) = clip(a, b);
                    if b - a > 1e-6 {
                        cut[k] = true;
                        pieces.extend(under_plane(&pl, f, (a, b), &voids));
                    }
                }
            }
            let material = match it.material.as_str() {
                "" => "concrete".to_string(),
                m => m.to_string(),
            };
            for shape in chain(pieces).into_iter().map(closed) {
                zmin = shape.iter().map(|q| q.y).fold(zmin, f64::min);
                zmax = shape.iter().map(|q| q.y).fold(zmax, f64::max);
                if straight.is_none() {
                    let filled = Shape::Hatch(shape.clone(), material.clone());
                    d.push(fill, Some(&id), filled);
                }
                d.push(line, Some(&id), Shape::Polygon(shape));
            }
            continue;
        }
        if let (Some(r), Some((line, fill))) = (&it.rake, cut_layers(it.kind)) {
            let pieces = less(r, &it.holes);
            // the foot and the head cut the plane as often: a round wall twice
            let both = pieces.iter().flat_map(|r| {
                let (foot, head) = (pl.cut(&r.at(r.z0)), pl.cut(&r.at(r.z1)));
                let same = foot.len() == head.len();
                let all: Vec<_> = foot.into_iter().zip(head).filter(|_| same).collect();
                all.into_iter().map(move |(a, b)| (r, a, b))
            });
            for (r, a, b) in both {
                let inside = |s: f64| s > lo - 1e-6 && s < hi + 1e-6;
                if ![a.0, a.1, b.0, b.1].into_iter().all(inside) {
                    continue;
                }
                cut[k] = true;
                zmin = zmin.min(r.z0);
                zmax = zmax.max(r.z1);
                let shape = vec![
                    Point2::new(a.0, r.z0),
                    Point2::new(a.1, r.z0),
                    Point2::new(b.1, r.z1),
                    Point2::new(b.0, r.z1),
                ];
                let filled = Shape::Hatch(shape.clone(), it.material.clone());
                d.push(fill, Some(&id), filled);
                d.push(line, Some(&id), Shape::Polygon(shape));
            }
            continue;
        }
        if let Some(r) = &it.rake {
            let shape = pl.through(r);
            let s = |q: &Point2| q.x > lo - 1e-6 && q.x < hi + 1e-6;
            if shape.len() > 2 && shape.iter().all(s) {
                cut[k] = true;
                zmin = zmin.min(r.z0);
                zmax = zmax.max(r.z1);
                // a window or a door in a leaning wall is no more than its outline
                if let Some((line, layer)) = cut_layers(it.kind) {
                    let fill = Shape::Hatch(shape.clone(), it.material.clone());
                    d.push(layer, Some(&id), fill);
                    d.push(line, Some(&id), Shape::Polygon(shape));
                } else if let Some(l) = line_layer(it.kind) {
                    d.push(l, Some(&id), Shape::Polygon(shape));
                }
            }
            continue;
        }
        let track = match &p.elements[k].data {
            ElementData::Wall(w) if !it.layers.is_empty() => p.wall_track(&w.path),
            _ => None,
        };
        for (l, s) in it.layer_bodies(track.as_ref()) {
            let Some((_, fill)) = cut_layers(it.kind) else {
                continue;
            };
            for (a, b) in pl.cut(&s.profile) {
                let (a, b) = clip(a, b);
                if b - a < 1e-6 {
                    continue;
                }
                for q in rect_minus((a, s.z0, b, s.z1), &voids) {
                    let shape = Shape::Hatch(rect_pts(q), l.material.clone());
                    d.push(fill, Some(&id), shape);
                    d.push("A-WALL-LAYR", Some(&id), Shape::Polygon(rect_pts(q)));
                }
            }
        }
        for s in &it.solids {
            for (a, b) in pl.cut(&s.profile) {
                let (a, b) = clip(a, b);
                if b - a < 1e-6 {
                    continue;
                }
                cut[k] = true;
                zmin = zmin.min(s.z0);
                zmax = zmax.max(s.z1);
                let r = (a, s.z0, b, s.z1);
                match cut_layers(it.kind) {
                    Some((line, fill)) => {
                        for q in rect_minus(r, &voids) {
                            if it.layers.is_empty() {
                                let shape = Shape::Hatch(rect_pts(q), it.material.clone());
                                d.push(fill, Some(&id), shape);
                            }
                            d.push(line, Some(&id), Shape::Polygon(rect_pts(q)));
                            solid.push(q);
                        }
                    }
                    None => {
                        if let Some(l) = line_layer(it.kind) {
                            let round = round(p, k, (b - a, s.z1 - s.z0));
                            let mid = Point2::new((a + b) / 2.0, (s.z0 + s.z1) / 2.0);
                            let shape = match round {
                                true => Shape::Circle(mid, (b - a) / 2.0),
                                false => Shape::Polygon(rect_pts(r)),
                            };
                            d.push(l, Some(&id), shape);
                            if it.kind.is_run() {
                                names.push((l, k, Point2::new(mid.x, s.z0)));
                            }
                        }
                    }
                }
            }
        }
    }
    // ceilings go from wall to wall
    for it in g.items.iter().filter(|it| it.kind == Kind::Space) {
        for f in it.parts.iter().flat_map(|x| &x.faces) {
            for (a, b) in pl.cut(&Profile::poly(f.ring.clone())) {
                let (a, b) = clip(a, b);
                if b - a > 1e-6 {
                    let (p, q) = (pl.at(a), pl.at(b));
                    let shape = vec![
                        Point2::new(a, f.bottom(p)),
                        Point2::new(b, f.bottom(q)),
                        Point2::new(b, f.top(q)),
                        Point2::new(a, f.top(p)),
                    ];
                    d.push("A-CLNG", Some(&it.id.to_string()), Shape::Polygon(shape));
                }
            }
        }
        for s in it.parts.iter().flat_map(|x| &x.solids) {
            for (a, b) in pl.cut(&s.profile) {
                let (a, b) = clip(a, b);
                if b - a > 1e-6 {
                    for q in rect_minus((a, s.z0, b, s.z1), &solid) {
                        let shape = Shape::Polygon(rect_pts(q));
                        d.push("A-CLNG", Some(&it.id.to_string()), shape);
                    }
                }
            }
        }
    }
    let garden = bimowl_geom::furniture::garden(p, &g.items);
    for (k, it) in g.items.iter().enumerate() {
        // what is over the ceiling farther back would only hide what is cut
        if !cut[k] && !garden.contains(&k) && !it.kind.is_run() {
            let ctx = Behind {
                pl: &pl,
                depth,
                range: (lo, hi),
                solid: &solid,
            };
            ctx.project(it, &mut d, &mut zmin, &mut zmax);
        }
    }
    if let Some((a, b)) = soil(p, g, &pl, (lo, hi), &solid, &mut d) {
        (zmin, zmax) = (zmin.min(a), zmax.max(b));
    }
    if zmin > zmax {
        (zmin, zmax) = (0.0, 3000.0);
    }
    // sheet scale estimate (same extents the sheet will see), so annotations keep their
    // paper size
    let heights = (zmin, zmax);
    let (zmin, zmax) = with_levels(p, zmin, zmax);
    let n = d.paper.fit(hi - lo + 6000.0, zmax - zmin + 4000.0);
    // under each run its type
    let mut labels = Labels::default();
    for x in d.prims.iter().filter(|x| x.layer == "A-CLNG") {
        if let Shape::Polygon(v) = &x.shape {
            labels.boxes.push((v[0].x, v[0].y, v[2].x, v[2].y));
        }
    }
    for (layer, k, at) in names {
        let t = p.elements[k].type_name().unwrap_or_default().to_string();
        let h = super::svg::text_size(TEXT * 0.6, n) * n;
        let w = t.chars().count() as f64 * 0.7 * h;
        let at = labels.place(Point2::new(at.x, at.y - 1.3 * h), w, h, 1);
        let id = g.items[k].id.to_string();
        d.push(layer, Some(&id), Shape::Text(at, TEXT * 0.6, t));
    }
    levels(p, (lo, hi), n, &mut d);
    let family = match p.grid.axis(&c.axis) {
        Some((AxisDir::X, _)) => AxisDir::Y,
        _ => AxisDir::X,
    };
    axes(p, (family, &c.axis), &pl, (lo, hi), (zmin, zmax), &mut d);
    (d, heights)
}

/// The ends of a section that goes to the end of the building: as far as the pools that show their depth
/// and the walls that hold earth.
fn out_to_pools(p: &Project, g: &Geometry, pl: &Plane, (lo, hi): (f64, f64)) -> (f64, f64) {
    if p.site
        .patches
        .iter()
        .all(|x| x.depth.is_none() && x.wall.is_none())
    {
        return (lo, hi);
    }
    let cut = |s: &Prism| pl.cut(&s.profile);
    let built = g.items.iter().flat_map(|i| &i.solids).flat_map(cut);
    let ends = |all: &mut dyn Iterator<Item = (f64, f64)>| {
        all.fold((f64::MAX, f64::MIN), |e, x| (e.0.min(x.0), e.1.max(x.1)))
    };
    let (a, b) = ends(&mut { built });
    let basins = bimowl_geom::site::site(p, g).into_iter();
    let basins = basins.filter(|x| x.name.ends_with("basin") || x.name.starts_with("terrace"));
    let (c, e) = ends(&mut basins.flat_map(|x| pl.cut(&x.solid.profile)));
    let left = if a > lo - ROUND && c < lo {
        c - END_MARGIN
    } else {
        lo
    };
    let right = if b < hi + ROUND && e > hi {
        e + END_MARGIN
    } else {
        hi
    };
    (left, right)
}

/// Ground that falls, or that a pool with a depth is in, where the plane cuts it, with paving and
/// pools: its top, and a band of it below. The lowest and the highest of it.
fn soil(
    p: &Project,
    g: &Geometry,
    pl: &Plane,
    (lo, hi): (f64, f64),
    solid: &[Rect],
    d: &mut Drawing,
) -> Option<(f64, f64)> {
    if p.lie().is_none()
        && p.site
            .patches
            .iter()
            .all(|x| x.depth.is_none() && x.level.is_none())
    {
        return None;
    }
    let (lo, hi) = (lo - END_MARGIN, hi + END_MARGIN);
    let mut ends: Option<(f64, f64)> = None;
    let bodies = bimowl_geom::site::site(p, g);
    let held: Vec<String> = bodies
        .iter()
        .filter_map(|x| x.name.strip_prefix("terrace.")?.split('.').next())
        .map(|n| format!("paving.{n}"))
        .collect();
    for body in bodies {
        let walled = held.contains(&body.name);
        let ground = body.name == "ground";
        if !ground
            && !["paving", "pool", "terrace", "steps", "drive", "ramp"]
                .iter()
                .any(|k| body.name.starts_with(k))
        {
            continue;
        }
        let level = bimowl_geom::site::Piece {
            solid: body.solid.clone(),
            lean: None,
            band: false,
        };
        let pieces = match body.pieces.is_empty() {
            true => std::slice::from_ref(&level),
            false => &body.pieces,
        };
        let (water, basin) = (
            body.look == bimowl_geom::site::WATER,
            body.name.ends_with("basin"),
        );
        let wall = body.name.starts_with("terrace") && !body.name.ends_with("guard");
        for x in pieces {
            // what is under the edge of a rim
            if body.name.ends_with("rim") && x.solid.z1 < body.solid.z1 {
                continue;
            }
            for (a, b) in pl.cut(&x.solid.profile) {
                let (mut a, mut b) = (a.max(lo), b.min(hi));
                let top = |s: f64| x.top(pl.at(s));
                // up to the face of the wall that stands in it
                for c in solid {
                    let at = |s: f64| c.0 <= s && s <= c.2 && c.1 <= top(s) && top(s) <= c.3;
                    if at(a + 1.0) {
                        a = c.2;
                    }
                    if at(b - 1.0) {
                        b = c.0;
                    }
                }
                if b - a < 1.0 {
                    continue;
                }
                let (za, zb) = (top(a), top(b));
                let deep = match (ground, water || basin) {
                    (true, _) => SOIL,
                    (_, true) => x.solid.z1 - x.solid.z0,
                    _ => PAVING,
                };
                // walls and guards go down to a foot of their own
                let own = body.name.starts_with("terrace");
                let foot = |s: f64, z: f64| if own { x.foot(pl.at(s)) } else { z - deep };
                let (fa, fb) = (foot(a, za), foot(b, zb));
                let shape = vec![
                    Point2::new(a, fa),
                    Point2::new(b, fb),
                    Point2::new(b, zb),
                    Point2::new(a, za),
                ];
                if ground {
                    d.push("S-SLAB-HATCH", None, Shape::Hatch(shape, "earth".into()));
                    let line = Shape::Line(Point2::new(a, za), Point2::new(b, zb));
                    d.push("S-SLAB", None, line);
                } else if basin || wall {
                    let fill = Shape::Hatch(shape.clone(), "concrete".into());
                    d.push("S-SLAB-HATCH", None, fill);
                    d.push("S-SLAB", None, Shape::Polygon(shape));
                } else if body.name.ends_with("guard") {
                    d.push("L-WALL", None, Shape::Polygon(shape));
                } else if water {
                    d.push("L-POOL", None, Shape::Polygon(shape));
                } else {
                    // on earth between its walls
                    if walled {
                        let q = |s: f64, z: f64| Point2::new(s, z - PAVING);
                        let band = vec![q(a, za - SOIL), q(b, zb - SOIL), q(b, zb), q(a, za)];
                        d.push("S-SLAB-HATCH", None, Shape::Hatch(band, "earth".into()));
                    }
                    d.push("L-PVMT", None, Shape::Polygon(shape));
                }
                let (l, h) = ends.unwrap_or((f64::MAX, f64::MIN));
                ends = Some((l.min(fa).min(fb), h.max(za).max(zb)));
            }
        }
    }
    ends
}

/// The part of a convex ring where `keep`, a linear function, is not below 0.
fn above(ring: &[Point2], keep: impl Fn(Point2) -> f64) -> Vec<Point2> {
    let mut out = Vec::new();
    for (i, a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let (ka, kb) = (keep(*a), keep(b));
        if ka >= 0.0 {
            out.push(*a);
        }
        if (ka > 0.0 && kb < 0.0) || (ka < 0.0 && kb > 0.0) {
            let t = ka / (ka - kb);
            out.push(Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t));
        }
    }
    out
}

/// What lies behind the plane: up to `depth`, inside `range`, not hidden by `solid` cut pieces.
struct Behind<'a> {
    pl: &'a Plane,
    depth: f64,
    range: (f64, f64),
    solid: &'a [Rect],
}

impl Behind<'_> {
    /// An element behind the plane as outlines of its extent.
    fn project(&self, it: &Item, d: &mut Drawing, zmin: &mut f64, zmax: &mut f64) {
        let Some(layer) = line_layer(it.kind) else {
            return;
        };
        // a skylight edge-on is behind the slope it lies in
        if let (Kind::Window, Some(f)) = (it.kind, it.pitched.as_ref().map(|r| &r.faces[0]))
            && (f.climb.x * self.pl.look.x + f.climb.y * self.pl.look.y).abs() < 0.05
        {
            return;
        }
        let id = it.id.to_string();
        if let Some(shapes) = self.pl.exact(it) {
            let ((d0, d1), s) = self.pl.whole(it);
            if d1 > 0.0 && d0 <= self.depth && s.0 >= self.range.0 && s.1 <= self.range.1 {
                for shape in shapes {
                    for q in &shape {
                        *zmin = zmin.min(q.y);
                        *zmax = zmax.max(q.y);
                    }
                    d.push(layer, Some(&id), Shape::Polygon(shape));
                }
            }
            return;
        }
        for Prism { profile, z0, z1 } in &it.solids {
            let ((d0, d1), (s0, s1)) = self.pl.extent(profile);
            if d1 <= 0.0 || d0 > self.depth {
                continue;
            }
            let (s0, s1) = (s0.max(self.range.0), s1.min(self.range.1));
            if s1 - s0 < 1e-6 {
                continue;
            }
            let hidden = self.solid.iter().any(|c| {
                c.0 <= s0 + 1e-6 && s1 <= c.2 + 1e-6 && c.1 <= z0 + 1e-6 && *z1 <= c.3 + 1e-6
            });
            if hidden {
                continue;
            }
            *zmin = zmin.min(*z0);
            *zmax = zmax.max(*z1);
            d.push(
                layer,
                Some(&id),
                Shape::Polygon(rect_pts((s0, *z0, s1, *z1))),
            );
        }
    }
}

/// Distance from the cut to the next axis of its set in the look direction.
fn depth_limit(p: &Project, c: &SectionCut) -> f64 {
    let (dir, at) = match p.grid.axis(&c.axis) {
        Some((dir, a)) => (dir, a.position + c.offset),
        None => return DEFAULT_DEPTH,
    };
    let axes = p.grid.beside(&c.axis, dir);
    let sign = c.look.dir().x + c.look.dir().y;
    axes.iter()
        .map(|a| (a.position - at) * sign)
        .filter(|&t| t > 1.0)
        .fold(None, |m: Option<f64>, t| Some(m.map_or(t, |m| m.min(t))))
        .unwrap_or(DEFAULT_DEPTH)
}

/// The height range with every level line in it: a cut may miss the top floors.
fn with_levels(p: &Project, zmin: f64, zmax: f64) -> (f64, f64) {
    p.levels.iter().fold((zmin, zmax), |(a, b), l| {
        (a.min(l.elevation), b.max(l.elevation))
    })
}

/// The heights to write between levels at 1:`n`: each storey, or where that has no room for its number
/// equal ones in one, and none where that has not either (the level lines say it).
fn storeys(at: &[f64], n: f64) -> Vec<(f64, f64)> {
    let each: Vec<(f64, f64)> = at.windows(2).map(|w| (w[0], w[1])).collect();
    let fits = |x: &(f64, f64)| {
        let text = super::dim_text(Point2::new(0.0, x.0), Point2::new(0.0, x.1));
        super::labels::dim_width(&text) * n < x.1 - x.0
    };
    if each.iter().all(fits) {
        return each;
    }
    let mut runs: Vec<(f64, (f64, f64))> = Vec::new();
    for (a, b) in each {
        match runs.last_mut() {
            Some((h, run)) if (b - a - *h).abs() < 1.0 => run.1 = b,
            _ => runs.push((b - a, (a, b))),
        }
    }
    runs.into_iter().map(|r| r.1).filter(fits).collect()
}

/// Level lines across the section with name and elevation, and a level dimension chain.
fn levels(p: &Project, (lo, hi): (f64, f64), n: f64, d: &mut Drawing) {
    let k = (n / 100.0).max(1.0);
    let (x0, x1) = (lo - 1500.0 * k, hi + 1500.0 * k);
    let mut labels = Labels::default();
    for lv in &p.levels {
        let e = lv.elevation;
        d.push(
            "A-LEVEL",
            None,
            Shape::Line(Point2::new(x0, e), Point2::new(x1, e)),
        );
        let t = format!("{} {}", lv.name, say::height(&p.language, e));
        let w = t.chars().count() as f64 * 0.6 * super::svg::text_size(TEXT, n) * n;
        let at = labels.place(Point2::new(x1 + w / 2.0 + 200.0 * k, e), w, TEXT, 1);
        d.push("A-LEVEL", None, Shape::Text(at, TEXT, t));
    }
    let main: Vec<_> = p.levels.iter().filter(|l| l.part.is_none()).collect();
    let all: Vec<_> = p.levels.iter().collect();
    let at: Vec<f64> = if main.len() > 1 { main } else { all }
        .iter()
        .map(|l| l.elevation)
        .collect();
    for (a, b) in storeys(&at, n) {
        d.push(
            "A-DIMS",
            None,
            Shape::Dim(
                Point2::new(lo, a),
                Point2::new(lo, b),
                700.0 * k,
                Point2::new(0.0, 0.0),
            ),
        );
    }
}

/// Grid axes of one set, those that go with the axis `of`, that cross the drawing, with bubbles
/// on top.
fn axes(
    p: &Project,
    (family, of): (AxisDir, &str),
    pl: &Plane,
    (lo, hi): (f64, f64),
    (zmin, zmax): (f64, f64),
    d: &mut Drawing,
) {
    let (list, part) = (p.grid.beside(of, family), p.grid.part(of));
    let mut v: Vec<(f64, &str)> = list
        .iter()
        .map(|a| {
            let q = match family {
                AxisDir::X => Point2::new(a.position, 0.0),
                AxisDir::Y => Point2::new(0.0, a.position),
            };
            let q = part.map_or(q, |t| t.place(q));
            (pl.s(q), a.name.as_str())
        })
        .filter(|(s, _)| *s >= lo && *s <= hi)
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (z0, z1) = (zmin - 1000.0, zmax + 1500.0);
    let at: Vec<f64> = v.iter().map(|a| a.0).collect();
    for ((s, name), moved) in v.into_iter().zip(super::apart(&at)) {
        super::axis((z0, z1), (s, moved), &Point2::new, name, d);
    }
}

/// A railing that climbs.
fn flight(it: &Item) -> bool {
    it.kind == Kind::Railing && it.pitched.is_some()
}

/// Whether the rectangles hide `r` together.
fn hidden(r: Rect, covers: &[Rect]) -> bool {
    if r.2 - r.0 < 1.0 || r.3 - r.1 < 1.0 {
        return true;
    }
    let meets = |c: &Rect| c.0 < r.2 && c.2 > r.0 && c.1 < r.3 && c.3 > r.1;
    let Some(k) = covers.iter().position(meets) else {
        return false;
    };
    let (c, rest) = (covers[k], &covers[k + 1..]);
    let (z0, z1) = (r.1.max(c.1), r.3.min(c.3));
    let left = [
        (r.0, r.1, r.2, z0),
        (r.0, z1, r.2, r.3),
        (r.0, z0, r.0.max(c.0), z1),
        (r.2.min(c.2), z0, r.2, z1),
    ];
    left.into_iter().all(|x| hidden(x, rest))
}

/// Joints nearer to each other than this on paper (mm) run into one grey.
const DENSE: f64 = 0.7;

/// What divides the outer face of a wall or a roof, by its look.
fn joints_of(p: &Project, it: &Item) -> Option<Joints> {
    let word = it.worn.outside.as_ref().or(it.worn.look.as_ref());
    let sloped = || it.pitched.as_ref().is_some_and(|r| !r.curved);
    let word = word.filter(|_| it.kind == Kind::Wall || it.kind == Kind::Slab && sloped())?;
    p.types.finish(word).joints
}

/// The joints of a face of a roof that comes down towards us: upright ones run up the slope, level ones
/// lie at multiples of their distance along it.
fn on_slope(pl: &Plane, f: &Face, j: Joints, scale: f64) -> Vec<(Point2, Point2)> {
    let steep = f.climb.x.hypotenuse(f.climb.y);
    let up = Point2::new(f.climb.x / steep, f.climb.y / steep);
    if steep < 1e-6 || up.x * pl.look.x + up.y * pl.look.y < 0.05 {
        return Vec::new();
    }
    let level = Point2::new(up.y, -up.x);
    let dot = |a: Point2, b: Point2| a.x * b.x + a.y * b.y;
    // the plan turned so that y goes up the slope
    let ring: Vec<Point2> = (f.ring.iter())
        .map(|q| Point2::new(dot(*q, level), dot(*q, up)))
        .collect();
    let seen = |x: f64, y: f64| {
        let q = Point2::new(level.x * x + up.x * y, level.y * x + up.y * y);
        Point2::new(pl.s(q), f.top(q))
    };
    let long = steep.hypotenuse(1.0);
    let (cos, sin) = (1.0 / long, steep / long);
    // the way up of a point is y cos + z sin, and z goes with y
    let z0 = f.top(Point2::new(0.0, 0.0));
    let plan = |way: f64| (way - z0 * sin) / (cos + steep * sin);
    let mut out = Vec::new();
    for (upright, step, apart) in [
        (true, j.wide, dot(level, pl.right).abs()),
        (false, j.high, sin),
    ] {
        if step <= 0.0 || step * apart < 1.0 {
            continue;
        }
        let every = step * (DENSE * scale / (step * apart)).ceil().max(1.0);
        let of = |q: &Point2| if upright { q.x } else { q.y * long + z0 * sin };
        let (a, b) =
            (ring.iter().map(of)).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
        for k in ((a + 1.0) / every).ceil() as i64..=((b - 1.0) / every).floor() as i64 {
            let way = every * k as f64;
            let at = if upright { way } else { plan(way) };
            for (s, e) in chords(&ring, &[], upright, at) {
                out.push(match upright {
                    true => (seen(at, s), seen(at, e)),
                    false => (seen(s, at), seen(e, at)),
                });
            }
        }
    }
    out
}

/// The joints of a face as it is seen, less its holes. They stand at multiples of their distance along the
/// wall from the origin and over level 0, so that they meet over windows and round storeys; on a
/// sheet where they would run together only every second, third … is drawn.
fn joint_lines(
    pl: &Plane,
    way: Option<&Track>,
    shape: &[Point2],
    holes: &[Rect],
    j: Joints,
    scale: f64,
) -> Vec<(Point2, Point2)> {
    let (mut lo, mut hi) = (shape[0], shape[0]);
    for q in shape {
        lo = Point2::new(lo.x.min(q.x), lo.y.min(q.y));
        hi = Point2::new(hi.x.max(q.x), hi.y.max(q.y));
    }
    let mut out = Vec::new();
    let mut run = |upright: bool, from: f64, step: f64| {
        let every = step * (DENSE * scale / step).ceil().max(1.0);
        let (a, b) = if upright { (lo.x, hi.x) } else { (lo.y, hi.y) };
        let first = ((a + 1.0 - from) / every).ceil() as i64;
        let last = ((b - 1.0 - from) / every).floor() as i64;
        for k in first..=last {
            let at = from + every * k as f64;
            for (s, e) in chords(shape, holes, upright, at) {
                out.push(match upright {
                    true => (Point2::new(at, s), Point2::new(at, e)),
                    false => (Point2::new(s, at), Point2::new(e, at)),
                });
            }
        }
    };
    if j.high > 0.0 {
        run(false, 0.0, j.high);
    }
    // a wall that bends or turns away from us shows its upright joints closer together
    if let Some(t) = way.filter(|t| j.wide > 0.0 && t.arc.is_none()) {
        let long = t.length().max(1.0);
        let on = Point2::new((t.b.x - t.a.x) / long, (t.b.y - t.a.y) / long);
        let turned = on.x * pl.right.x + on.y * pl.right.y;
        if turned.abs() > 0.2 {
            let along = t.a.x * on.x + t.a.y * on.y;
            let from = pl.s(t.a) - along * turned;
            run(true, from, j.wide * turned.abs());
        } else {
            // its end: the boards go round the corner
            run(true, 0.0, j.wide);
        }
    }
    out
}

/// Where a line at `at` runs inside a ring and outside of rectangles.
fn chords(ring: &[Point2], holes: &[Rect], upright: bool, at: f64) -> Vec<(f64, f64)> {
    let turn = |q: Point2| if upright { (q.x, q.y) } else { (q.y, q.x) };
    let n = ring.len();
    let mut cuts: Vec<f64> = (0..n)
        .map(|k| (turn(ring[k]), turn(ring[(k + 1) % n])))
        .filter(|(a, b)| (a.0 > at) != (b.0 > at))
        .map(|(a, b)| a.1 + (b.1 - a.1) * (at - a.0) / (b.0 - a.0))
        .collect();
    cuts.sort_by(f64::total_cmp);
    let mut out: Vec<(f64, f64)> = cuts
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| (c[0], c[1]))
        .collect();
    for h in holes {
        let (l, r, s, e) = match upright {
            true => (h.0, h.2, h.1, h.3),
            false => (h.1, h.3, h.0, h.2),
        };
        if at <= l || at >= r {
            continue;
        }
        let left = |(a, b): (f64, f64)| [(a, b.min(s)), (a.max(e), b)];
        out = out.into_iter().flat_map(left).collect();
        out.retain(|x| x.1 - x.0 > 1.0);
    }
    out
}

/// Elevation of the facade facing `facing` (the viewer stands on that side and looks back
/// at the building). Every wall, column, beam, door, window and stair is projected onto the
/// view plane, and its lines are drawn as far as no nearer wall, column, slab or roof hides them
/// (D-045, D-219). Slab edges, level lines, the ground line and the grid axes along the facade
/// complete the sheet.
pub fn elevation(p: &Project, g: &Geometry, facing: Look) -> Option<Drawing> {
    elevation_on(p, g, facing, &Paper::default())
}

pub(crate) fn elevation_on(
    p: &Project,
    g: &Geometry,
    facing: Look,
    paper: &Paper,
) -> Option<Drawing> {
    facade(p, g, facing, paper, None, false).map(|x| x.0)
}

/// The same with what stands beside and behind the building in its garden, and somebody for the scale.
pub(crate) fn garden_on(p: &Project, g: &Geometry, facing: Look, paper: &Paper) -> Option<Drawing> {
    facade(p, g, facing, paper, None, true).map(|x| x.0)
}

/// So much of the plot is drawn on both sides of the building.
const GARDEN: f64 = 7000.0;

/// Something in the garden as an elevation shows it: layer, outline and how far off it is.
type Beside = (&'static str, Vec<Point2>, f64);

/// What stands in the garden within `GARDEN` of a building that goes from `lo` to `hi` along the sheet and
/// begins at `face`. What is before it stays away: one would not see the front.
fn beside(p: &Project, pl: &Plane, (lo, hi): (f64, f64), face: f64) -> Vec<Beside> {
    let mut out: Vec<Beside> = Vec::new();
    let (from, to) = (lo - GARDEN, hi + GARDEN);
    let before = |s0: f64, s1: f64, far: f64| far < face && s1 > lo && s0 < hi;
    let mut trees = bimowl_geom::site::trees(p);
    trees.sort_by(|a, b| pl.depth(a.at).total_cmp(&pl.depth(b.at)));
    for t in trees {
        let (s, far) = (pl.s(t.at), pl.depth(t.at));
        let r = t.crown();
        if s < from || s > to || before(s - r, s + r, far) {
            continue;
        }
        let (w, foot, top) = (t.trunk(), t.stem(), t.z + t.height);
        let (mid, half) = (f64::midpoint(foot, top), (top - foot) / 2.0);
        // a crown with a few lobes, turned a little from tree to tree
        let turn = s / 1000.0;
        let crown = (0..36).map(|i| {
            let a = f64::from(i) * std::f64::consts::TAU / 36.0;
            let k = 1.0 - 0.07 * (1.0 + (5.0 * a + turn).sine()) / 2.0;
            Point2::new(s + r * k * a.cosine(), mid + half * k * a.sine())
        });
        let crown: Vec<Point2> = crown.collect();
        // in a row that leads away from us one sees the first
        let same = |x: &Beside| x.1.len() == crown.len() && near(x.1[0], crown[0]);
        if out.iter().any(same) {
            continue;
        }
        out.push(("L-TREE", crown, far));
        let stem = (s - w, t.z, s + w, foot + half * 0.07);
        out.push(("L-TREE", rect_pts(stem), far + 1.0));
    }
    let hedges = bimowl_geom::borders::hedges(p);
    for b in bimowl_geom::borders::blocks(p) {
        let (c, d) = (Point2::new(b.0[0], b.0[1]), Point2::new(b.1[0], b.1[1]));
        let (s0, s1) = (pl.s(c).min(pl.s(d)), pl.s(c).max(pl.s(d)));
        let far = pl.depth(c).min(pl.depth(d));
        let (a, e) = (s0.max(from), s1.min(to));
        if a >= e || before(s0, s1, far) {
            continue;
        }
        let layer = if hedges.contains(&b) {
            "L-TREE"
        } else {
            "L-WALL"
        };
        out.push((layer, rect_pts((a, b.0[2], e, b.1[2])), far));
    }
    // somebody 1750 tall, as far off as the front
    let s = hi + 1400.0;
    let at = pl.at(s);
    let z = p.earth(Point2::new(
        at.x + pl.look.x * face,
        at.y + pl.look.y * face,
    ));
    let body = [
        (-90.0, 0.0),
        (-20.0, 0.0),
        (0.0, 780.0),
        (20.0, 0.0),
        (90.0, 0.0),
        (150.0, 820.0),
        (215.0, 860.0),
        (200.0, 1380.0),
        (60.0, 1470.0),
        (-60.0, 1470.0),
        (-200.0, 1380.0),
        (-215.0, 860.0),
        (-150.0, 820.0),
    ];
    let body = body.iter().map(|q| Point2::new(s + q.0, z + q.1));
    out.push(("L-FURN", body.collect(), face - 500.0));
    let head = (0..12).map(|i| {
        let a = f64::from(i) * std::f64::consts::TAU / 12.0;
        Point2::new(s + 95.0 * a.cosine(), z + 1625.0 + 125.0 * a.sine())
    });
    out.push(("L-FURN", head.collect(), face - 500.0));
    out
}

/// What one sees of an element from the front: its outline, the holes in it, and how far off it is.
pub(crate) struct Front {
    pub id: String,
    pub kind: Kind,
    pub shape: Vec<Point2>,
    pub holes: Vec<Vec<Point2>>,
    pub near: f64,
    pub opaque: bool,
}

/// An elevation with what is seen in it and the box round all of it; the box holds `least` too.
pub(crate) fn facade(
    p: &Project,
    g: &Geometry,
    facing: Look,
    paper: &Paper,
    least: Option<Rect>,
    garden: bool,
) -> Option<(Drawing, Vec<Front>, Rect)> {
    if g.items.is_empty() {
        return None;
    }
    let look = Point2::new(-facing.dir().x, -facing.dir().y);
    // the plane sits far outside the building on the facing side; depths are then positive
    let far = 1e7;
    let pl = Plane {
        o: Point2::new(-look.x * far, -look.y * far),
        look,
        right: Point2::new(look.y, -look.x),
    };
    struct Seen<'a> {
        it: &'a Item,
        rect: Rect,
        near: f64,
        opaque: bool,
        pane: bool,
    }
    let mut seen: Vec<Seen> = Vec::new();
    let outs = super::dormers::Outs::of(p, g);
    // what stands in the garden would only hide the front
    let outside = bimowl_geom::furniture::garden(p, &g.items);
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        if outside.contains(&i) {
            continue;
        }
        let opaque = matches!(it.kind, Kind::Wall | Kind::Column | Kind::Slab);
        if line_layer(it.kind).is_none() && it.kind != Kind::Slab {
            continue;
        }
        if let (Some(ramp), None) = (&it.slope, &it.pitched) {
            let ((near, _), (s0, s1)) = pl.whole(it);
            let (z0, z1) = (ramp.za - ramp.thickness, ramp.zb);
            seen.push(Seen {
                it,
                rect: (s0, z0, s1, z1),
                near,
                opaque,
                pane: false,
            });
            continue;
        }
        let heights = match (&it.rake, &it.pitched) {
            (Some(r), _) => Some((r.z0, r.z1)),
            (_, Some(r)) => {
                let low = |f: &Face| f.ring.iter().map(|q| f.bottom(*q)).fold(f64::MAX, f64::min);
                Some((
                    r.faces.iter().map(low).fold(f64::MAX, f64::min),
                    r.highest(),
                ))
            }
            _ => None,
        };
        if let Some((z0, z1)) = heights {
            let ((mut near, _), (s0, s1)) = pl.whole(it);
            if let Some(out) = outs.get(e).filter(|o| o.faces(look)) {
                // its cheeks are edge-on behind its front
                if it.kind == Kind::Wall && out.cheek {
                    continue;
                }
                near = out.before(pl.whole(out.host).0.0, near);
            }
            if it.kind == Kind::Window {
                // a skylight is seen in a slope that comes down towards us, in front of its roof
                let f = it.pitched.as_ref().and_then(|r| r.faces.first());
                let climb = f.map_or(0.0, |f| f.climb.x * look.x + f.climb.y * look.y);
                if climb < 0.05 {
                    continue;
                }
                let of = p.elements.iter().zip(&g.items);
                let mut roof = of.filter(|(x, _)| match &e.data {
                    ElementData::Window(w) => w.lies.as_ref().is_some_and(|l| {
                        x.kind() == Kind::Slab && x.level == e.level && x.name == l.slab
                    }),
                    _ => false,
                });
                if let Some((_, roof)) = roof.next() {
                    near = pl.whole(roof).0.0 - 2.0;
                }
            }
            seen.push(Seen {
                it,
                rect: (s0, z0, s1, z1),
                near,
                // its box is more than what it hides
                opaque: false,
                pane: false,
            });
            for r in it.parts.iter().filter(|q| q.pane).flat_map(|q| &q.rakes) {
                let ends = r.edges().into_iter().flat_map(|e| [e.0, e.1]);
                let s = ends.map(|q| pl.s(q));
                let (s0, s1) = s.fold((f64::MAX, f64::MIN), |(a, b), s| (a.min(s), b.max(s)));
                // seen from the front
                let (a, b) = r.edges()[0];
                if (pl.s(b) - pl.s(a)).abs() < 1.0 && s1 - s0 > 50.0 {
                    seen.push(Seen {
                        it,
                        rect: (s0, r.z0, s1, r.z1),
                        near,
                        opaque: false,
                        pane: true,
                    });
                }
            }
            continue;
        }
        for Prism { profile, z0, z1 } in &it.solids {
            let ((mut d0, _), (s0, s1)) = pl.extent(profile);
            if s1 - s0 < 1e-6 || z1 - z0 < 1e-6 {
                continue;
            }
            if let Some(out) = outs.get(e).filter(|o| o.faces(look)) {
                d0 = out.before(pl.whole(out.host).0.0, d0);
            }
            seen.push(Seen {
                it,
                rect: (s0, *z0, s1, *z1),
                near: d0,
                opaque,
                pane: false,
            });
        }
        // panes, as far as the hole they stand in is seen
        let Some(near) = seen.last().map(|v| v.near).filter(|_| !it.parts.is_empty()) else {
            continue;
        };
        for Prism { profile, z0, z1 } in it.parts.iter().filter(|q| q.pane).flat_map(|q| &q.solids)
        {
            let (_, (s0, s1)) = pl.extent(profile);
            // not edge-on
            if s1 - s0 > 50.0 {
                seen.push(Seen {
                    it,
                    rect: (s0, *z0, s1, *z1),
                    near,
                    opaque: false,
                    pane: true,
                });
            }
        }
    }
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    let (mut zmin, mut zmax) = (f64::MAX, f64::MIN);
    for v in &seen {
        lo = lo.min(v.rect.0);
        hi = hi.max(v.rect.2);
        zmin = zmin.min(v.rect.1);
        zmax = zmax.max(v.rect.3);
    }
    // nearest first, so a cover test only looks at earlier entries
    let mut order: Vec<usize> = (0..seen.len()).collect();
    order.sort_by(|&a, &b| seen[a].near.total_cmp(&seen[b].near).then(a.cmp(&b)));
    let mut covers: Vec<Rect> = Vec::new();
    let mut hulls: Vec<Vec<Point2>> = Vec::new();
    let mut shown = vec![false; seen.len()];
    // cover rects grouped by near depth: an element is hidden only by strictly nearer ones
    let mut k = 0;
    while k < order.len() {
        let mut j = k;
        while j < order.len() && seen[order[j]].near - seen[order[k]].near < 1.0 {
            j += 1;
        }
        for &i in &order[k..j] {
            let r = seen[i].rect;
            shown[i] = !covers.iter().any(|c| {
                c.0 <= r.0 + 1e-6 && r.2 <= c.2 + 1e-6 && c.1 <= r.1 + 1e-6 && r.3 <= c.3 + 1e-6
            });
            // a guard up a flight reaches over two storeys: their walls hide it together
            if shown[i] && flight(seen[i].it) {
                shown[i] = !hidden(r, &covers);
            }
            if shown[i] && !hulls.is_empty() {
                let corners = match pl.exact(seen[i].it).filter(|_| !seen[i].pane) {
                    Some(shapes) => shapes.concat(),
                    None => rect_pts(r),
                };
                shown[i] = !hulls.iter().any(|h| covers_all(h, &corners));
            }
        }
        for &i in &order[k..j] {
            if seen[i].opaque && shown[i] {
                covers.push(seen[i].rect);
            }
            let body = seen[i].it.pitched.is_some() && !flight(seen[i].it);
            if shown[i] && body && seen[i].it.slope.is_none() {
                hulls.extend(pl.exact(seen[i].it).into_iter().flatten());
            }
        }
        k = j;
    }
    let mut d = Drawing {
        title: say::say(
            &p.language,
            &format!("{{0}} elevation {}", facing.name()),
            &[&p.name],
        ),
        prims: Vec::new(),
        arcs: Vec::new(),
        within: false,
        free: false,
        paper: *paper,
        language: p.language.clone(),
    };
    // the ground at a face of the building
    let earth = |s: f64, near: f64| {
        let q = pl.at(s);
        p.earth(Point2::new(q.x + look.x * near, q.y + look.y * near))
    };
    // what is behind something is not drawn, line by line
    let mut sides = Sides::default();
    for (i, v) in seen
        .iter()
        .enumerate()
        .filter(|(i, v)| shown[*i] && !v.pane)
    {
        for side in pl.sides(i, v.it, v.rect, v.opaque) {
            sides.push(side);
        }
    }
    let mut low = f64::MAX;
    let mut fronts = Vec::new();
    // faces with boards or panels: their lines wait for the scale
    let mut clad: Vec<(usize, Vec<Point2>, Joints)> = Vec::new();
    for (i, v) in seen.iter().enumerate() {
        if !shown[i] {
            continue;
        }
        let layer = match v.it.kind {
            Kind::Slab if v.it.pitched.is_some() => "S-SLAB",
            Kind::Slab => "S-SLAB-EDGE",
            Kind::Wall if v.pane => "A-GLAZ",
            Kind::Wall => "A-WALL",
            Kind::Column | Kind::Beam => "S-COLS",
            k => line_layer(k).unwrap_or("A-WALL-PRJ"),
        };
        let exact = pl.exact(v.it).filter(|_| !v.pane);
        for mut shape in exact.unwrap_or_else(|| vec![rect_pts(v.rect)]) {
            // of a dormer, what stands out of the roof
            if let (Kind::Wall, Some(roof)) = (v.it.kind, outs.under(v.it)) {
                let near = pl.whole(v.it).0.0;
                shape = above(&shape, |q| {
                    let at = pl.at(q.x);
                    let at = Point2::new(at.x + look.x * near, at.y + look.y * near);
                    q.y - roof.top(at).unwrap_or(q.y)
                });
                if shape.len() < 3 {
                    continue;
                }
            }
            // only what stands out of ground that falls is seen
            if p.lie().is_some() {
                shape = above(&shape, |q| q.y - earth(q.x, v.near));
                if shape.len() < 3 {
                    continue;
                }
                low = shape.iter().map(|q| q.y).fold(low, f64::min);
            }
            let far = |q: Point2| {
                let own = sides.at(i, q).unwrap_or(v.near);
                // the parts of a dormer are before the roof they come out of
                if v.it.kind == Kind::Window {
                    v.near
                } else {
                    own
                }
            };
            let n = shape.len();
            let edges: Vec<_> = (0..n).map(|k| (shape[k], shape[(k + 1) % n])).collect();
            let free: Vec<Vec<_>> = edges.iter().map(|e| sides.free(i, *e, &far)).collect();
            if free.iter().all(Vec::is_empty) {
                continue;
            }
            if !v.pane {
                let holes = v.it.voids.iter().map(|h| {
                    let (_, (a, b)) = pl.extent(&h.profile);
                    rect_pts((a, h.z0, b, h.z1))
                });
                fronts.push(Front {
                    id: v.it.id.to_string(),
                    kind: v.it.kind,
                    shape: shape.clone(),
                    holes: holes.filter(|_| v.it.kind == Kind::Wall).collect(),
                    near: v.near,
                    opaque: v.opaque,
                });
            }
            if let Some(j) = joints_of(p, v.it).filter(|_| !v.pane) {
                // a roof once, with all of its faces
                if v.it.kind == Kind::Wall || clad.iter().all(|c| c.0 != i) {
                    clad.push((i, shape.clone(), j));
                }
            }
            let id = v.it.id.to_string();
            if free.iter().zip(&edges).all(|(f, e)| f[..] == [*e]) {
                d.push(layer, Some(&id), Shape::Polygon(shape));
                continue;
            }
            for (a, b) in free.into_iter().flatten() {
                d.push(layer, Some(&id), Shape::Line(a, b));
            }
        }
    }
    if low < f64::MAX {
        zmin = low;
    }
    if let Some(r) = least {
        (lo, zmin, hi, zmax) = (lo.min(r.0), zmin.min(r.1), hi.max(r.2), zmax.max(r.3));
    }
    let all = (lo, zmin, hi, zmax);
    if garden && p.site.ground.is_some() {
        let faces = seen.iter().filter(|v| v.opaque).map(|v| v.near);
        let face = faces.fold(f64::MAX, f64::min);
        let things = beside(p, &pl, (lo, hi), face);
        // nor does one look under its walls, where they stand over the ground
        let foot = rect_pts((lo, zmin - 2000.0, hi, zmin + 1.0));
        let foot: Vec<_> = foot.into_iter().map(|q| (q, face)).collect();
        if let Some(side) = Side::new(seen.len() + things.len(), &foot) {
            sides.push(side);
        }
        for (k, (_, ring, far)) in things.iter().enumerate() {
            let corners: Vec<_> = ring.iter().map(|q| (*q, *far)).collect();
            if let Some(side) = Side::new(seen.len() + k, &corners) {
                sides.push(side);
            }
        }
        for (k, (layer, ring, far)) in things.iter().enumerate() {
            let next = ring.iter().cycle().skip(1);
            for e in ring.iter().copied().zip(next.copied()) {
                for (a, b) in sides.free(seen.len() + k, e, &|_| *far) {
                    d.push(layer, None, Shape::Line(a, b));
                }
            }
            for q in ring {
                (lo, hi) = (lo.min(q.x), hi.max(q.x));
                zmax = zmax.max(q.y);
            }
        }
    }
    let (zmin, zmax) = with_levels(p, zmin, zmax);
    let n = d.paper.fit(hi - lo + 6000.0, zmax - zmin + 4000.0);
    for (i, shape, j) in clad {
        let v = &seen[i];
        let id = v.it.id.to_string();
        let far = |q: Point2| sides.at(i, q).unwrap_or(v.near);
        let holes: Vec<Rect> = (v.it.voids.iter())
            .map(|h| {
                let (_, (a, b)) = pl.extent(&h.profile);
                (a, h.z0, b, h.z1)
            })
            .collect();
        let e = p.elements.iter().find(|e| e.id() == v.it.id);
        let way = e.and_then(|e| match &e.data {
            ElementData::Wall(w) => p.wall_track(&w.path),
            _ => None,
        });
        let roof = v.it.pitched.as_ref().filter(|_| v.it.kind == Kind::Slab);
        let lines = match roof {
            Some(r) => (r.faces.iter().flat_map(|f| on_slope(&pl, f, j, n))).collect(),
            None => joint_lines(&pl, way.as_ref(), &shape, &holes, j, n),
        };
        for l in lines {
            for (a, b) in sides.free(i, l, &far) {
                d.push(crate::room::JOINTS, Some(&id), Shape::Line(a, b));
            }
        }
    }
    levels(p, (lo, hi), n, &mut d);
    let k = (n / 100.0).max(1.0);
    let (a, b) = (lo - 1000.0 * k, hi + 1000.0 * k);
    let (za, zb) = match p.lie() {
        Some(_) => {
            // at the face of the building nearest to us
            let faces = seen.iter().filter(|v| v.opaque).map(|v| v.near);
            let face = faces.fold(f64::MAX, f64::min);
            (earth(a, face), earth(b, face))
        }
        None => {
            let floor = || p.level("L00").map_or(zmin, |l| l.elevation);
            let z = (p.site.ground.as_ref()).map_or_else(floor, |g| g.elevation);
            (z, z)
        }
    };
    let line = Shape::Line(Point2::new(a, za), Point2::new(b, zb));
    d.push("S-SLAB", None, line);
    let family = if look.x == 0.0 {
        AxisDir::X
    } else {
        AxisDir::Y
    };
    axes(p, (family, ""), &pl, (lo, hi), (zmin, zmax), &mut d);
    Some((d, fronts, all))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_storeys_share_a_number_where_each_has_no_room() {
        let at = [-3600.0, 0.0, 4500.0, 7600.0, 10700.0, 13800.0];
        assert_eq!(storeys(&at, 100.0).len(), 5);
        assert_eq!(storeys(&at, 1000.0), [(4500.0, 13800.0)]);
    }

    /// The garden stands beside and behind the front, never before it.
    #[test]
    fn a_garden_leaves_the_front_free() {
        let src = "grid x A..B every 8000\ngrid y 1..2 every 6000\nlevel L at 0 use t\nlevel R at 3000\n\
                   site ground 6000 at -150\nsite trees south every 4000 height 5000 gap 2000\n\
                   site trees north every 4000 height 9000 gap 2000\nsite hedge west\nsite hedge south\n\
                   type wall W thickness 200 material masonry\ntemplate t\n  wall W along *\n";
        let l = bimowl_core::resolve::MemLoader([("t.bimowl".to_string(), src.to_string())].into());
        let p = bimowl_core::resolve::load_sources("t.bimowl", &l)
            .project
            .unwrap();
        let g = bimowl_geom::build(&p);
        let plain = elevation(&p, &g, Look::South).unwrap();
        let green = garden_on(&p, &g, Look::South, &Paper::default()).unwrap();
        let on = |d: &Drawing, layer: &str| -> Vec<(Point2, Point2)> {
            let all = d.prims.iter().filter(|q| q.layer == layer);
            let line = all.filter_map(|q| match &q.shape {
                Shape::Line(a, b) => Some((*a, *b)),
                _ => None,
            });
            line.collect()
        };
        assert!(on(&plain, "L-TREE").is_empty());
        let trees = on(&green, "L-TREE");
        assert!(trees.iter().any(|l| l.0.y > 3000.0), "none behind");
        assert!(trees.iter().any(|l| l.0.x < -3000.0), "no hedge beside");
        let before = |l: &&(Point2, Point2)| {
            let mid = Point2::new((l.0.x + l.1.x) / 2.0, (l.0.y + l.1.y) / 2.0);
            (0.0..8000.0).contains(&mid.x) && mid.y < 2900.0
        };
        assert_eq!(trees.iter().find(before), None);
        assert!(!on(&green, "L-FURN").is_empty(), "nobody");
    }
}
