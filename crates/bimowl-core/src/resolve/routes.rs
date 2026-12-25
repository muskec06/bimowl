// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `duct SUP from shaft riser through corridor to office-1, office-2 under beams as sup`: the
//! straight pieces of a run from the rooms it passes. It leaves the shaft square to it, follows
//! the middle lines of the rooms of `through`, and a branch square to them ends in the middle of
//! each room of `to`. Runs in one place lie side by side in file order, the first on the left as
//! one walks away from the shaft (D-103). Branches that would meet a column of their level stand
//! beside it, all of one room together (D-109).

use super::Loc;
use super::elements::{B, Body, Draft, RUN_GAP, kind_of};
use crate::lang::ast::Name;
use crate::math::Exact;
use crate::model::{
    Anchor, ElementData, GridRef, Hang, Mm, Point2, Project, Run, Section, Shaft, WallPath,
};
use std::collections::BTreeMap;

/// More than a wall between two rooms, or a room and a shaft: they are no neighbours.
const WALL: Mm = 600.0;

/// Between a branch and the column it stands beside.
const CLEAR: Mm = 50.0;

pub(super) struct Route {
    pub(super) shaft: Name,
    pub(super) through: Vec<Name>,
    pub(super) to: Vec<Name>,
    pub(super) hang: Hang,
    pub(super) gap: Mm,
}

type Span = (Mm, Mm);

/// Extents along x and y.
type Rect = [Span; 2];

fn mid(s: Span) -> Mm {
    (s.0 + s.1) / 2.0
}

/// What two extents share; negative: how far apart they are.
fn common(a: Span, b: Span) -> Mm {
    a.1.min(b.1) - a.0.max(b.0)
}

fn shared_mid(a: Span, b: Span) -> Mm {
    (a.1.min(b.1) + a.0.max(b.0)) / 2.0
}

fn rect(ring: &[Point2]) -> Rect {
    let of = |f: fn(&Point2) -> Mm| {
        let all = ring.iter().map(f);
        all.fold((Mm::MAX, Mm::MIN), |s, v| (s.0.min(v), s.1.max(v)))
    };
    [of(|p| p.x), of(|p| p.y)]
}

/// The point at `u` along axis `a` (0: x, 1: y) and `v` across it.
fn point(a: usize, u: Mm, v: Mm) -> Point2 {
    match a {
        0 => Point2::new(u, v),
        _ => Point2::new(v, u),
    }
}

/// The axis a room is longer along.
fn long(r: &Rect) -> usize {
    usize::from(r[1].1 - r[1].0 > r[0].1 - r[0].0)
}

fn sign(v: Mm) -> f64 {
    if v < 0.0 { -1.0 } else { 1.0 }
}

/// What is on the right of someone who walks along axis `a` in direction `way`.
fn right(a: usize, way: f64) -> f64 {
    if a == 0 { -way } else { way }
}

/// Where a route goes.
pub(super) struct Place {
    shaft: Rect,
    halls: Vec<Rect>,
    /// Outlines of the rooms of `to`.
    ends: Vec<Vec<Point2>>,
    /// The way one walks through each hall along its axis: 1 or -1.
    ways: Vec<f64>,
}

/// Axis and direction in which one leaves a shaft.
type Side = (usize, f64);

/// The side of a shaft with the most of a room beside or around it before it, and how much.
fn leaves(shaft: &Rect, room: &Rect) -> Option<(Mm, Side)> {
    let mut best: Option<(Mm, Side)> = None;
    for a in [0, 1] {
        let (s, t) = (shaft[a], room[a]);
        let near = -common(s, t) <= WALL && common(shaft[1 - a], room[1 - a]) > 0.0;
        for (free, way) in [(t.1 - s.1, 1.0), (s.0 - t.0, -1.0)] {
            if near && free > 1.0 && best.is_none_or(|b| free > b.0) {
                best = Some((free, (a, way)));
            }
        }
    }
    best
}

impl Place {
    /// The sides of its shaft that a route leaves by.
    fn sides(&self) -> Vec<Side> {
        let Some(h) = self.halls.first() else {
            let rooms = self.ends.iter().map(|e| rect(e));
            return rooms
                .filter_map(|r| leaves(&self.shaft, &r))
                .map(|b| b.1)
                .collect();
        };
        let b = 1 - long(h);
        let way = sign(mid(h[b]) - mid(self.shaft[b]));
        vec![(b, way)]
    }
}

/// By draft.
pub(super) type Places = BTreeMap<usize, Place>;

/// The place of a route that a lane is asked for.
#[derive(Clone, Copy)]
enum At<'a> {
    /// One side of a shaft.
    Shaft(&'a str, Side),
    Through(&'a str),
    To(&'a str),
}

/// The full name and `flat.room` or `room` name the same room.
fn same(a: &str, b: &str) -> bool {
    let ends = |a: &str, b: &str| a.strip_suffix(b).is_some_and(|x| x.ends_with('.'));
    a == b || ends(a, b) || ends(b, a)
}

impl B<'_, '_> {
    /// How far draft `i` lies to the right of the middle of all runs in the same place, and the
    /// draft that comes first there.
    fn lane(&self, drafts: &[Draft], placed: &Places, i: usize, at: At) -> (Mm, usize) {
        let (off, first, _) = self.row(drafts, placed, i, at);
        (off, first)
    }

    /// The same, and how wide all of them are.
    fn row(&self, drafts: &[Draft], placed: &Places, i: usize, at: At) -> (Mm, usize, Mm) {
        let here = drafts.iter().enumerate().filter(|(k, d)| {
            let Body::Route(r) = &d.body else {
                return false;
            };
            let among = |v: &[Name], n: &str| v.iter().any(|x| same(&x.text, n));
            d.level == drafts[i].level
                && match at {
                    At::Shaft(n, side) => {
                        let by = |x: &Place| x.sides().contains(&side);
                        r.shaft.text == n && (*k == i || placed.get(k).is_some_and(by))
                    }
                    At::Through(n) => among(&r.through, n),
                    At::To(n) => among(&r.to, n),
                }
        });
        let row: Vec<(usize, Mm)> = here.map(|(k, d)| (k, self.run_width(d))).collect();
        let total: Mm = row.iter().map(|x| x.1 + RUN_GAP).sum::<Mm>() - RUN_GAP;
        let before = row.iter().take_while(|x| x.0 != i);
        let left: Mm = before.map(|x| x.1 + RUN_GAP).sum();
        let own = self.run_width(&drafts[i]);
        let first = row.first().map_or(i, |x| x.0);
        (left + own / 2.0 - total / 2.0, first, total)
    }

    /// Extents of the columns on the level of draft `i`.
    fn columns(&self, grid: &Project, drafts: &[Draft], i: usize) -> Vec<Rect> {
        let on = drafts.iter().filter(|d| d.level == drafts[i].level);
        let of = |d: &Draft| {
            let Body::Ready(ElementData::Column(c)) = &d.body else {
                return None;
            };
            let t = self.cx.types.column.get(d.type_name.as_ref()?)?;
            let (w, h) = match t.section {
                Section::Rect { width, depth } => (width / 2.0, depth / 2.0),
                Section::Circle { diameter } => (diameter / 2.0, diameter / 2.0),
            };
            let (sin, cos) = c.rotation.to_radians().sine_cosine();
            let x = w * cos.abs() + h * sin.abs();
            let y = w * sin.abs() + h * cos.abs();
            let p = grid.grid.resolve(&c.at)?;
            Some([(p.x - x, p.x + x), (p.y - y, p.y + y)])
        };
        on.filter_map(of).collect()
    }

    fn run_width(&self, d: &Draft) -> Mm {
        let name = d.type_name.clone().unwrap_or_default();
        let t = self.cx.types.run.get(&(kind_of(d.ek), name));
        t.map_or(0.0, |t| t.size().0)
    }

    /// The outline of the shaft of a route on its level, once it is known to fit.
    fn route_shaft(
        &mut self,
        grid: &Project,
        shafts: &[Shaft],
        d: &Draft,
        level: &str,
    ) -> Option<Rect> {
        let Body::Route(r) = &d.body else {
            return None;
        };
        let loc = Loc {
            file: d.loc.file,
            span: r.shaft.span,
        };
        let n = &r.shaft.text;
        let on = |s: &&Shaft| s.levels.iter().any(|l| l == level);
        let Some(s) = shafts.iter().filter(on).find(|s| s.name == *n) else {
            let all: Vec<&str> = shafts.iter().filter(on).map(|s| s.name.as_str()).collect();
            let hint = match all.is_empty() {
                true => {
                    "e.g. shaft riser within C/2 .. C/2+(1000,1000) levels L00..RF for air".into()
                }
                false => format!("shafts there: {}", all.join(", ")),
            };
            let msg = format!("no shaft \"{n}\" on {level}");
            self.cx.error(loc, "E0133", msg, Some(hint));
            return None;
        };
        let turned = s.boundary.first().and_then(|a| grid.grid.part(&a.grid.x));
        if turned.is_some() {
            let msg = format!("shaft {n} stands at an angle: no runs from it yet");
            let hint = "a shaft on the grid of the building; `needs` works with both";
            self.cx.error(loc, "E0133", msg, Some(hint.into()));
            return None;
        }
        let name = d.type_name.clone().unwrap_or_default();
        let t = self.cx.types.run.get(&(kind_of(d.ek), name.clone()))?;
        if !s.media.contains(&t.medium) {
            let of = match s.media.is_empty() {
                true => "for nothing: a lift or stair".to_string(),
                false => format!("for {}", s.media.join(", ")),
            };
            let msg = format!(
                "{} {name} is for {}, shaft {n} is {of}",
                d.ek.as_str(),
                t.medium
            );
            let hint = format!("name another shaft, or add {} to its `for`", t.medium);
            self.cx.error(loc, "E0133", msg, Some(hint));
            return None;
        }
        Some(rect(&s.outline(grid)))
    }

    pub(super) fn route(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        placed: &Places,
        i: usize,
    ) -> Option<ElementData> {
        let d = &drafts[i];
        let Body::Route(r) = &d.body else {
            return None;
        };
        let at = placed.get(&i)?;
        let legs = match at.halls.is_empty() {
            true => self.straight(drafts, i, placed)?,
            false => {
                let columns = self.columns(grid, drafts, i);
                self.halls(drafts, i, placed, &columns)?
            }
        };
        let pieces = legs.into_iter().filter(|(a, b)| far(*a, *b) > 1.0);
        let pieces: Option<Vec<WallPath>> = pieces
            .map(|(a, b)| {
                Some(WallPath::Between {
                    start: anchor(grid, a)?,
                    end: anchor(grid, b)?,
                })
            })
            .collect();
        Some(ElementData::Run(Run {
            kind: kind_of(d.ek),
            run_type: String::new(),
            pieces: pieces?,
            shaft: Some(r.shaft.text.clone()),
            hang: r.hang,
            gap: r.gap,
        }))
    }

    /// The shafts and rooms of all routes, by draft. Reports what does not fit.
    pub(super) fn places(&mut self, grid: &Project, drafts: &[Draft], shafts: &[Shaft]) -> Places {
        let mut out = Places::new();
        for (i, d) in drafts.iter().enumerate() {
            if let Body::Route(r) = &d.body
                && let Some(x) = self.place(grid, drafts, shafts, d, r)
            {
                out.insert(i, x);
            }
        }
        out
    }

    fn place(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        shafts: &[Shaft],
        d: &Draft,
        r: &Route,
    ) -> Option<Place> {
        let level = &self.cx.levels[d.level].0.name.clone();
        let shaft = self.route_shaft(grid, shafts, d, level)?;
        let mut rings = Vec::new();
        for n in r.through.iter().chain(&r.to) {
            rings.push(self.room_ring(grid, drafts, d, n, level)?);
        }
        let ends = rings.split_off(r.through.len());
        let halls: Vec<Rect> = rings.iter().map(|v| rect(v)).collect();
        for ((ring, x), n) in rings.iter().zip(&halls).zip(&r.through) {
            let whole = (x[0].1 - x[0].0) * (x[1].1 - x[1].0);
            if area(ring) < 0.99 * whole {
                let msg = format!(
                    "{} is no rectangle along the axes: it has no middle line",
                    n.text
                );
                let hint = "write it as rectangles and name them in turn: through hall-1, hall-2";
                return self.astray(d, n, msg, hint);
            }
        }
        let mut from = shaft;
        let mut ways = Vec::new();
        for h in &halls {
            let a = long(h);
            // in the middle counts as before it
            ways.push(sign(mid(h[a]) - mid(from[a]) + 1e-3));
            from = *h;
        }
        Some(Place {
            shaft,
            halls,
            ends,
            ways,
        })
    }

    fn astray<T>(&mut self, d: &Draft, n: &Name, msg: String, hint: &str) -> Option<T> {
        let loc = Loc {
            file: d.loc.file,
            span: n.span,
        };
        self.cx.error(loc, "E0133", msg, Some(hint.into()));
        None
    }

    /// From the shaft straight into each room beside or around it.
    fn straight(
        &mut self,
        drafts: &[Draft],
        i: usize,
        placed: &Places,
    ) -> Option<Vec<(Point2, Point2)>> {
        let Body::Route(r) = &drafts[i].body else {
            return None;
        };
        let Place { shaft, ends, .. } = placed.get(&i)?;
        let mut out = Vec::new();
        for (ring, n) in ends.iter().zip(&r.to) {
            let room = rect(ring);
            let Some((free, side)) = leaves(shaft, &room) else {
                let msg = format!("{} is not beside shaft {}", n.text, r.shaft.text);
                let hint = "name the rooms on the way: from shaft X through corridor to Y";
                return self.astray(&drafts[i], n, msg, hint);
            };
            let (a, way) = side;
            let lane = self
                .lane(drafts, placed, i, At::Shaft(&r.shaft.text, side))
                .0;
            let v = shared_mid(shaft[1 - a], room[1 - a]) + lane * right(a, way);
            let from = if way > 0.0 { shaft[a].1 } else { shaft[a].0 };
            let to = middle(ring, a, v, from, way).unwrap_or(from + way * free / 2.0);
            out.push((point(a, from, v), point(a, to, v)));
        }
        Some(out)
    }

    /// Along the middle lines of `halls`, with the branches.
    fn halls(
        &mut self,
        drafts: &[Draft],
        i: usize,
        placed: &Places,
        columns: &[Rect],
    ) -> Option<Vec<(Point2, Point2)>> {
        let d = &drafts[i];
        let width = self.run_width(d);
        let Place {
            shaft, halls, ends, ..
        } = placed.get(&i)?;
        let Body::Route(r) = &d.body else {
            return None;
        };
        let mut lines = Vec::new();
        for (k, h) in halls.iter().enumerate() {
            let a = long(h);
            let name = &r.through[k].text;
            let (lane, first) = self.lane(drafts, placed, i, At::Through(name));
            // all in the hall count from the same side: that of the first
            let own = (i, name.as_str());
            let way = [(first, name.as_str()), own].iter().find_map(|(f, n)| {
                let Body::Route(r) = &drafts[*f].body else {
                    return None;
                };
                let k = r.through.iter().position(|x| same(&x.text, n))?;
                Some(placed.get(f)?.ways[k])
            });
            let way = way.unwrap_or(1.0);
            lines.push(mid(h[1 - a]) + lane * right(a, way));
        }
        // the places along each hall that the run must reach
        let mut reach: Vec<Vec<Mm>> = vec![Vec::new(); halls.len()];
        let mut legs = Vec::new();
        let (h, a) = (&halls[0], long(&halls[0]));
        let mut block = None;
        let away = |a: Span, b: Span| -common(a, b) > WALL;
        if away(shaft[0], h[0]) || away(shaft[1], h[1]) {
            let (n, s) = (&r.through[0], &r.shaft.text);
            let msg = format!("{} is not beside shaft {s}", n.text);
            let hint = "`through` starts with the room beside the shaft";
            return self.astray(d, n, msg, hint);
        }
        if shaft[1 - a].0 <= lines[0] && lines[0] <= shaft[1 - a].1 {
            block = Some(shaft[a]);
        } else {
            let v = shaft[1 - a];
            let (edge, way) = match lines[0] > v.1 {
                true => (v.1, 1.0),
                false => (v.0, -1.0),
            };
            let at = At::Shaft(&r.shaft.text, (1 - a, way));
            let lane = self.lane(drafts, placed, i, at).0;
            let u = shared_mid(shaft[a], h[a]) + lane * right(1 - a, way);
            legs.push((point(a, u, edge), point(a, u, lines[0])));
            reach[0].push(u);
        }
        let mut joints = Vec::new();
        for k in 1..halls.len() {
            let (p, q) = (&halls[k - 1], &halls[k]);
            if away(p[0], q[0]) || away(p[1], q[1]) {
                let n = &r.through[k];
                let msg = format!("{} is not beside {}", n.text, r.through[k - 1].text);
                return self.astray(d, n, msg, "name the rooms in the order the run passes them");
            }
            let (a, b) = (long(p), long(q));
            let (v, w) = (lines[k - 1], lines[k]);
            if a == b {
                let u = shared_mid(p[a], q[a]);
                reach[k - 1].push(u);
                reach[k].push(u);
                joints.push(Some((point(a, u, v), point(a, u, w))));
            } else {
                reach[k - 1].push(w);
                reach[k].push(v);
                joints.push(None);
            }
        }
        let mut branches = Vec::new();
        for (ring, n) in ends.iter().zip(&r.to) {
            let room = rect(ring);
            let mut found = None;
            for (k, h) in halls.iter().enumerate() {
                let a = long(h);
                let (along, across) = (common(h[a], room[a]), common(h[1 - a], room[1 - a]));
                if along >= width && (-WALL..=1.0).contains(&across) {
                    let way = sign(mid(room[1 - a]) - lines[k]);
                    let (lane, _, wide) = self.row(drafts, placed, i, At::To(&n.text));
                    // the ground that branches to this room may cross
                    let over = (h[1 - a].0.min(room[1 - a].0), h[1 - a].1.max(room[1 - a].1));
                    let near = |c: &&Rect| common(c[1 - a], over) > 0.0;
                    let taken: Vec<Span> = columns.iter().filter(near).map(|c| c[a]).collect();
                    let both = (h[a].0.max(room[a].0), h[a].1.min(room[a].1));
                    let u = beside(both, wide, &taken) + lane * right(1 - a, way);
                    let edge = if way > 0.0 { h[1 - a].1 } else { h[1 - a].0 };
                    let to = middle(ring, 1 - a, u, edge, way).unwrap_or(mid(room[1 - a]));
                    found = Some((k, u, Some((point(a, u, lines[k]), point(a, u, to)))));
                    break;
                }
                // the hall runs into it
                if across >= width && (-WALL..=1.0).contains(&along) {
                    let way = sign(mid(room[a]) - mid(h[a]));
                    let edge = if way > 0.0 { h[a].1 } else { h[a].0 };
                    let to = middle(ring, a, lines[k], edge, way).unwrap_or(mid(room[a]));
                    found = Some((k, to, None));
                    break;
                }
            }
            let Some((k, u, leg)) = found else {
                let all: Vec<&str> = r.through.iter().map(|x| x.text.as_str()).collect();
                let msg = format!("{} is not beside {}", n.text, all.join(" or "));
                let hint = "name the room before it in `through` as well";
                return self.astray(d, n, msg, hint);
            };
            reach[k].push(u);
            branches.extend(leg);
        }
        if ends.is_empty() {
            // on to the far end
            let k = halls.len() - 1;
            let h = halls[k][long(&halls[k])];
            let u = reach[k].first().copied();
            let u = u.unwrap_or_else(|| block.map_or(h.0, mid));
            reach[k].push(if h.1 - u >= u - h.0 { h.1 } else { h.0 });
        }
        for (k, us) in reach.iter().enumerate() {
            let a = long(&halls[k]);
            let lo = us.iter().copied().fold(Mm::MAX, Mm::min);
            let hi = us.iter().copied().fold(Mm::MIN, Mm::max);
            let mut parts = vec![(lo, hi)];
            if let (0, Some(s)) = (k, block) {
                // from the shaft that stands in the way, to either side
                parts = vec![(lo.min(s.0), s.0), (s.1, hi.max(s.1))];
            }
            // in the direction one walks
            if (k > 0 || block.is_none()) && hi - us[0] < us[0] - lo {
                parts = vec![(hi, lo)];
            }
            legs.extend(
                parts
                    .iter()
                    .map(|x| (point(a, x.0, lines[k]), point(a, x.1, lines[k]))),
            );
            legs.extend(joints.get(k).copied().flatten());
        }
        legs.extend(branches);
        Some(legs)
    }
}

/// The place nearest the middle of `s` for something `wide` that keeps clear of what is
/// `taken`; the middle if there is none.
fn beside(s: Span, wide: Mm, taken: &[Span]) -> Mm {
    let half = wide / 2.0 + CLEAR;
    let fits = |u: Mm| {
        let free = |t: &Span| u + half <= t.0 + 1e-6 || u - half >= t.1 - 1e-6;
        taken.iter().all(free)
    };
    let inside = |u: &Mm| *u - half >= s.0 && *u + half <= s.1;
    let sides = taken.iter().flat_map(|t| [t.0 - half, t.1 + half]);
    let far = |u: &Mm| (u - mid(s)).abs();
    let found = sides.filter(|u| inside(u) && fits(*u));
    match fits(mid(s)) {
        true => mid(s),
        false => found
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .unwrap_or(mid(s)),
    }
}

fn far(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).hypotenuse(a.y - b.y)
}

fn area(ring: &[Point2]) -> Mm {
    let next = ring.iter().cycle().skip(1);
    let twice: Mm = ring
        .iter()
        .zip(next)
        .map(|(p, q)| p.x * q.y - q.x * p.y)
        .sum();
    twice.abs() / 2.0
}

/// The middle of the first stretch of a room on the line at `v` along axis `a`, from `from` on.
fn middle(ring: &[Point2], a: usize, v: Mm, from: Mm, way: f64) -> Option<Mm> {
    let on = |p: &Point2| if a == 0 { (p.x, p.y) } else { (p.y, p.x) };
    let mut hits = Vec::new();
    for (p, q) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let ((pu, pv), (qu, qv)) = (on(p), on(q));
        if (pv > v) != (qv > v) {
            hits.push((pu + (qu - pu) * (v - pv) / (qv - pv)) * way);
        }
    }
    hits.sort_by(f64::total_cmp);
    let from = from * way;
    let ends = hits.as_chunks::<2>().0.iter().find(|x| x[1] > from + 1.0)?;
    Some((ends[0].max(from) + ends[1]) / 2.0 * way)
}

/// A point as its distance from the nearest grid crossing.
pub(super) fn anchor(p: &Project, at: Point2) -> Option<Anchor> {
    let near = |all: &[crate::model::Axis], v: Mm| {
        let d = |x: &&crate::model::Axis| (x.position - v).abs();
        let one = all.iter().min_by(|x, y| d(x).total_cmp(&d(y)))?;
        Some((one.name.clone(), v - one.position))
    };
    let (x, dx) = near(&p.grid.x, at.x)?;
    let (y, dy) = near(&p.grid.y, at.y)?;
    Some(Anchor::at(GridRef::new(&x, &y)).offset(dx, dy))
}
