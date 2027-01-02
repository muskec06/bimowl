// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A room by its walls: its plan and what one sees of each wall from inside, at 1:20 or 1:25 (D-192).
//!
//! A view shows the wall between the corners of the room, from the floor to the ceiling: its doors,
//! windows and holes, the joints of its tiles, and what stands at it. The far half of the room is
//! not in it, nor is a table in the middle: only what is within [`BESIDE`] of the wall.

use crate::fitters;
use crate::labels::{Rect, inside, settle_dims};
use crate::lists::{self, Room};
use crate::{Drawing, Paper, Prim, Shape, TEXT, circle_points, len, plan_on, r1, say, sub};
use bimowl_core::math::Exact;
use bimowl_core::model::{Element, ElementData, Kind, Look, Mm, OpeningHost, Point2, Project};
use bimowl_geom::furniture::clear;
use bimowl_geom::{Geometry, Item, Part, Profile, finishes};
use bimowl_points::Point;
use std::collections::{BTreeMap, BTreeSet};

/// From where to where, along and across.
type Spans = ((Mm, Mm), (Mm, Mm));

/// Joints of tiles; drawn first, under everything else.
pub const JOINTS: &str = "A-WALL-PATT";
/// Tiles as the pictures lay them, from the left corner and the floor.
const TILE: Mm = 600.0;
/// What is so near a wall belongs to the view of it.
const BESIDE: Mm = 600.0;
/// A side shorter than this has no view of its own.
const SHORT: Mm = 300.0;
/// How far the plan goes beyond the walls' faces.
const ROUND: Mm = 330.0;
/// What one hangs up or moves: no sizes of it in the plan.
const LOOSE: [&str; 12] = [
    "lounger",
    "parasol",
    "bench",
    "rug",
    "pendant",
    "art",
    "mirror",
    "curtain",
    "plant",
    "floor-lamp",
    "chair",
    "office-chair",
];
/// Scales tried in order.
const SCALES: [f64; 5] = [20.0, 25.0, 50.0, 100.0, 200.0];
/// No room has more sheets than this, but smaller walls.
const SHEETS: usize = 8;
/// On paper: between two rows of dimensions, between two pictures, of the circle of a mark.
const ROW: Mm = 7.0;
const GAP: Mm = 10.0;
const MARK: Mm = 2.7;

/// The sheets of the rooms some words name, by the names of their files. Rooms that look the same are
/// drawn once and name each other.
pub fn sheets(
    p: &Project,
    g: &Geometry,
    words: &[String],
    largest: &Paper,
) -> Vec<(String, Drawing)> {
    let mut which: Vec<usize> = Vec::new();
    for i in words.iter().flat_map(|w| p.rooms_called(w)) {
        if !which.contains(&i) {
            which.push(i);
        }
    }
    if which.is_empty() {
        return Vec::new();
    }
    let facts = lists::facts(p, g);
    let coats: BTreeMap<usize, Vec<Part>> = finishes::coats(p, g).into_iter().collect();
    let points = bimowl_points::points(p, g).points;
    let mut plans: BTreeMap<&str, Drawing> = BTreeMap::new();
    let mut all: Vec<(View, String, Vec<usize>)> = Vec::new();
    for i in which {
        let level = p.elements[i].level.as_str();
        let Some(fact) = facts.iter().find(|r| r.at == i) else {
            continue;
        };
        if !plans.contains_key(level) {
            let Some(d) = plan_on(p, g, level, crate::CUT, &Paper::default()) else {
                continue;
            };
            plans.insert(level, d);
        }
        let none = Vec::new();
        let coats = coats.get(&i).unwrap_or(&none);
        let Some(mut v) = View::of(p, g, i, (fact.height * 1000.0, coats), &plans[level]) else {
            continue;
        };
        v.fit(points.iter().filter(|x| x.room == i));
        let look = v.look() + &lists::wears(p, fact).concat();
        match all.iter_mut().find(|x| x.1 == look) {
            Some(x) => x.2.push(i),
            None => all.push((v, look, vec![i])),
        }
    }
    let mut out = Vec::new();
    for (v, _, same) in &all {
        let fact = facts.iter().find(|r| r.at == same[0]);
        let e = &p.elements[same[0]];
        // by its use, if it has no name and is the only one
        let name = match &e.data {
            ElementData::Space(s)
                if by_axes(p, &e.name)
                    && p.rooms_called(&format!("{}/{}", e.level, s.usage)).len() == 1 =>
            {
                &s.usage
            }
            _ => &e.name,
        };
        let file = format!("room-{}-{name}", e.level);
        let pages = fact.map_or(Vec::new(), |f| v.pages(p, f, same, largest));
        for (k, d) in pages.into_iter().enumerate() {
            let name = match k {
                0 => file.clone(),
                _ => format!("{file}-{}", k + 1),
            };
            out.push((name, d));
        }
    }
    out
}

/// The walls of the room `i` with their letters on the sheet, and its corners.
pub(crate) fn told(p: &Project, g: &Geometry, i: usize, height: Mm) -> (Vec<Told>, Vec<Point2>) {
    let Some(mut v) = View::of(p, g, i, (height, &[]), &Drawing::default()) else {
        return (Vec::new(), Vec::new());
    };
    let points = bimowl_points::points(p, g).points;
    v.fit(points.iter().filter(|x| x.room == i));
    let walls = v.walls.into_iter().enumerate().map(|(k, w)| Told {
        letter: letter(k),
        look: w.side.look(),
        round: !w.side.way.is_empty(),
        long: w.side.l,
        high: w.top,
        things: w.things,
        points: w.points,
    });
    (walls.collect(), v.ring)
}

/// Whether a name was made from axes: `A-1.H-3`, or `B-5` for a circle.
pub(crate) fn by_axes(p: &Project, name: &str) -> bool {
    let turned = p.grid.turned.iter().flat_map(|t| t.x.iter().chain(&t.y));
    let axes: Vec<&str> = (p.grid.x.iter().chain(&p.grid.y).chain(turned))
        .map(|a| a.name.as_str())
        .collect();
    let axis = |n: &str| axes.contains(&n);
    let round = name
        .split_once('-')
        .is_some_and(|(x, y)| axis(x) && axis(y));
    round || crate::auto_name(name)
}

/// `L00 kitchen`, or its use where the name is made of corners.
fn called(p: &Project, i: usize) -> String {
    let e = &p.elements[i];
    let name = match &e.data {
        ElementData::Space(s) if by_axes(p, &e.name) => say::usage(p, &s.usage),
        _ => say::name(p, &e.name),
    };
    format!("{} {name}", e.level)
}

/// A side of the room: from `a` to `b` with the room to the left.
#[derive(Clone)]
struct Side {
    a: Point2,
    b: Point2,
    l: Mm,
    /// The corners of a round one, from `a` to `b`; empty if it is straight.
    way: Vec<Point2>,
}

impl Side {
    fn straight(a: Point2, b: Point2) -> Side {
        let l = len(sub(b, a));
        let way = Vec::new();
        Side { a, b, l, way }
    }
    /// A round one, as long as the curve its corners are on.
    fn round(way: Vec<Point2>) -> Side {
        let chords: Mm = way.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
        let mid = way.len() / 2;
        let (u, v) = (
            sub(way[mid], way[mid - 1]),
            way.get(mid + 1)
                .map_or(sub(way[mid], way[mid - 1]), |q| sub(*q, way[mid])),
        );
        // the corners lie a little outside the curve, so that chords and curve hold the same area
        let turn = bend(u, v).abs().to_radians();
        let more = match turn > 1e-6 {
            true => turn * (turn.sine() / turn).sqrt() / (2.0 * (turn / 2.0).sine()),
            false => 1.0,
        };
        Side {
            a: way[0],
            b: way[way.len() - 1],
            l: chords * more,
            way,
        }
    }
    /// A round wall all the way round.
    fn closed(&self) -> bool {
        !self.way.is_empty() && len(sub(self.a, self.b)) < 1.0
    }
    /// The straight piece in the middle of its view.
    fn middle(&self) -> (Point2, Point2) {
        match self.way.len() {
            0 => (self.a, self.b),
            n => (self.way[n / 2 - 1], self.way[n / 2]),
        }
    }
    fn along(&self) -> Point2 {
        if !self.way.is_empty() {
            let (a, b) = self.middle();
            let l = len(sub(b, a));
            return Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
        }
        Point2::new(
            (self.b.x - self.a.x) / self.l,
            (self.b.y - self.a.y) / self.l,
        )
    }
    /// The way one looks at it.
    fn look(&self) -> Point2 {
        let u = self.along();
        Point2::new(u.y, -u.x)
    }
    /// From the corner to the left of who looks at it, and how far in front of it.
    fn local(&self, q: Point2) -> (Mm, Mm) {
        if !self.way.is_empty() {
            let pieces = self.way.windows(2);
            let chords: Mm = pieces.clone().map(|w| len(sub(w[1], w[0]))).sum();
            let (mut best, mut gone) = ((Mm::MAX, 0.0, 0.0), 0.0);
            let n = self.way.len() - 1;
            for (i, w) in pieces.enumerate() {
                let (v, d) = (sub(w[1], w[0]), sub(q, w[0]));
                let l = len(v);
                let (s, y) = ((d.x * v.x + d.y * v.y) / l, (d.y * v.x - d.x * v.y) / l);
                // past the ends it goes straight on
                let low = if i == 0 && !self.closed() {
                    Mm::MIN
                } else {
                    0.0
                };
                let high = if i + 1 == n && !self.closed() {
                    Mm::MAX
                } else {
                    l
                };
                let t = s.clamp(low, high);
                let far = (s - t).hypotenuse(y);
                if far < best.0 - 1e-6 {
                    best = (far, gone + t, if y < 0.0 { -far } else { far });
                }
                gone += l;
            }
            return (self.l * (1.0 - best.1 / chords), best.2);
        }
        let (u, n, d) = (self.along(), self.look(), sub(q, self.a));
        (self.l - (d.x * u.x + d.y * u.y), -(d.x * n.x + d.y * n.y))
    }
    /// The point so far from its left corner.
    fn place(&self, x: Mm) -> Point2 {
        if self.way.is_empty() {
            return at(self.b, self.a, x / self.l);
        }
        let chords: Mm = self.way.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
        let mut left = (1.0 - x / self.l) * chords;
        for w in self.way.windows(2) {
            let l = len(sub(w[1], w[0]));
            if left <= l {
                return at(w[0], w[1], (left / l).max(0.0));
            }
            left -= l;
        }
        self.b
    }
    /// From where to where a profile goes along it, and in front of it.
    fn spans(&self, q: &Profile) -> Spans {
        let ring = outline_of(q);
        let mut out = ((Mm::MAX, Mm::MIN), (Mm::MAX, Mm::MIN));
        let mut all: Vec<(Mm, Mm)> = ring.iter().map(|q| self.local(*q)).collect();
        // what stands over the ends of a wall all round, not all the way round: the larger part of it
        let wide = all.iter().map(|q| q.0).fold(Mm::MIN, Mm::max)
            - all.iter().map(|q| q.0).fold(Mm::MAX, Mm::min);
        let around = |all: &[(Mm, Mm)]| {
            all.iter()
                .filter(|q| (q.0 / self.l - 0.5).abs() < 0.25)
                .count()
                > 0
        };
        if self.closed() && wide > self.l / 2.0 && !around(&all) {
            let low = all.iter().filter(|q| q.0 < self.l / 2.0).count() * 2 >= all.len();
            all.retain(|q| (q.0 < self.l / 2.0) == low);
            let end = if low { 0.0 } else { self.l };
            all.push((end, all[0].1));
        }
        for (x, y) in all {
            out.0 = (out.0.0.min(x), out.0.1.max(x));
            out.1 = (out.1.0.min(y), out.1.1.max(y));
        }
        out
    }
}

/// Its corners; of a round one, some of its points.
fn outline_of(q: &Profile) -> Vec<Point2> {
    match q {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => circle_points(*center, *radius),
    }
}

/// How far to the left one turns from one way to another, in degrees.
fn bend(a: Point2, b: Point2) -> f64 {
    (crate::deg(b) - crate::deg(a) + 180.0).rem_euclid(360.0) - 180.0
}

/// The straight sides of a room and its round ones, each as one: three chords or more that turn a little
/// each. One all the way round begins where nothing is: at the corner furthest from `marks`.
fn sides(ring: &[Point2], marks: &[Point2]) -> Vec<Side> {
    let n = ring.len();
    let at = |k: usize| ring[k % n];
    let way = |k: usize| sub(at(k + 1), at(k));
    // whether the chords before and after corner `k` are pieces of one round wall
    let joined = |k: usize| {
        let (a, b) = (way(k + n - 1), way(k));
        let (l, m) = (len(a), len(b));
        // the last chord may be cut off by the wall it ends at
        let same = |x: Mm, y: Mm| (x - y).abs() < 0.05 * x.max(y);
        let next = |k: usize, j: usize, l: Mm| {
            same(len(way(k)), l) && bend(way(j.min(k)), way(j.max(k))).abs() < 31.0
        };
        let cut = (m < l && next(k + n - 2, k + n - 1, l)) || (l < m && next(k + 1, k, m));
        (0.5..31.0).contains(&bend(a, b).abs()) && (same(l, m) || cut)
    };
    let joined: Vec<bool> = (0..n).map(joined).collect();
    if joined.iter().all(|x| *x) {
        let free = |k: &usize| {
            marks
                .iter()
                .map(|q| len(sub(*q, ring[*k])))
                .fold(Mm::MAX, f64::min)
        };
        let first = (0..n)
            .rev()
            .max_by(|a, b| free(a).total_cmp(&free(b)))
            .unwrap_or(0);
        return vec![Side::round((0..=n).map(|k| at(first + k)).collect())];
    }
    let first = joined.iter().position(|x| !x).unwrap_or(0);
    let mut out = Vec::new();
    let mut k = 0;
    while k < n {
        let mut more = 1;
        while k + more < n && joined[(first + k + more) % n] {
            more += 1;
        }
        let all: Vec<Point2> = (0..=more).map(|j| at(first + k + j)).collect();
        match more {
            1 => out.push(Side::straight(all[0], all[1])),
            // two are a wall with a corner in it
            2 => out.extend(all.windows(2).map(|w| Side::straight(w[0], w[1]))),
            _ => out.push(Side::round(all)),
        }
        k += more;
    }
    out
}

/// Something in the view of a wall: its outline over the floor and how near it comes.
struct Seen {
    ring: Vec<Point2>,
    front: Mm,
    /// Hides what is behind it.
    solid: bool,
    layer: &'static str,
    id: Option<String>,
}

fn boxed(x: (Mm, Mm), z: (Mm, Mm)) -> Vec<Point2> {
    [(x.0, z.0), (x.1, z.0), (x.1, z.1), (x.0, z.1)]
        .map(|(x, z)| Point2::new(x, z))
        .to_vec()
}

/// A wall as one sees it, in mm from its left corner and over the floor.
struct Wall {
    side: Side,
    prims: Vec<Prim>,
    top: Mm,
    /// Its height at both ends.
    ends: [Mm; 2],
    /// What stands at it, and its holes: along it and upwards.
    stands: Vec<Spans>,
    holes: Vec<Spans>,
    /// What a plan has sizes of: from where to where along it, and how far it comes into the room.
    deep: Vec<((Mm, Mm), Mm)>,
    /// Doors, windows, holes and what stands at it, from left to right.
    things: Vec<Thing>,
    /// Points for fitters: how far along it and which.
    points: Vec<(Mm, Point)>,
}

/// Something at a wall, for the sheet in words.
pub(crate) struct Thing {
    /// Its element; a hole for a pipe or duct has none.
    pub of: Option<usize>,
    /// From where to where along the wall and over the floor.
    pub x: (Mm, Mm),
    pub z: (Mm, Mm),
}

/// A wall for the sheet in words.
pub(crate) struct Told {
    pub letter: String,
    pub look: Point2,
    pub round: bool,
    pub long: Mm,
    pub high: Mm,
    pub things: Vec<Thing>,
    pub points: Vec<(Mm, Point)>,
}

/// A room as it is drawn, whatever the paper.
struct View {
    ring: Vec<Point2>,
    /// So much round it is in the plan: walls that lean are further out there than at the floor.
    edge: Mm,
    plan: Vec<Prim>,
    walls: Vec<Wall>,
    points: Vec<Point>,
}

impl View {
    fn of(
        p: &Project,
        g: &Geometry,
        i: usize,
        (height, coats): (Mm, &[Part]),
        plan: &Drawing,
    ) -> Option<View> {
        let ring = clear(p, &g.items, &g.items[i]);
        if ring.len() < 3 {
            return None;
        }
        let room = &p.elements[i];
        let marks = p.numbered_on(&room.level).filter_map(|(k, e)| {
            let it = g.items.get(k)?;
            let holes = it
                .voids
                .iter()
                .chain(it.solids.iter().filter(|_| e.kind() == Kind::Piece));
            Some(holes.flat_map(|s| outline_of(&s.profile)))
        });
        let marks: Vec<Point2> = marks.flatten().collect();
        let mut sides = sides(&ring, &marks);
        sides.retain(|s| s.l >= SHORT);
        // clockwise from the north, as one turns
        let turn = |s: &Side| {
            let n = s.look();
            ((90.0 - crate::deg(n)).rem_euclid(360.0) * 10.0).round() as i64 % 3600
        };
        sides.sort_by_key(turn);
        let walls = sides
            .into_iter()
            .filter_map(|s| wall(p, g, i, s, height, coats))
            .collect();
        let lean = p.numbered_on(&room.level).filter_map(|(k, _)| {
            let r = g.items.get(k)?.rake.as_ref()?;
            let (a, b) = (outline_of(&r.at(r.z0)), outline_of(&r.at(r.z1)));
            let from = |q: &Point2| {
                let sides = (0..ring.len()).map(|i| from(*q, ring[i], ring[(i + 1) % ring.len()]));
                sides.fold(Mm::MAX, f64::min)
            };
            let near = a.iter().any(|q| from(q) < ROUND);
            let way = a.iter().zip(&b).map(|(q, r)| len(sub(*q, *r)));
            near.then(|| way.fold(0.0, f64::max))
        });
        let edge = ROUND + lean.fold(0.0, f64::max).min(4.0 * ROUND);
        let walls: Vec<Wall> = walls;
        let doors = walls
            .iter()
            .flat_map(|w| w.things.iter().filter_map(|t| t.of));
        let doors: BTreeSet<String> = doors.map(|k| p.elements[k].id().to_string()).collect();
        let plan = around(p, i, &ring, plan, (edge, &doors));
        Some(View {
            ring,
            edge,
            plan,
            walls,
            points: Vec::new(),
        })
    }

    /// Its points for fitters, each at its wall if that has a view.
    fn fit<'a>(&mut self, all: impl Iterator<Item = &'a Point>) {
        self.points = all.cloned().collect();
        for x in &self.points {
            let Some(out) = x.out else { continue };
            let near = self.walls.iter().enumerate().filter_map(|(k, w)| {
                let look = w.side.look();
                let faces = !w.side.way.is_empty() || look.x * out.x + look.y * out.y < -0.9;
                let (along, far) = w.side.local(x.at);
                let on = (-1.0..=w.side.l + 1.0).contains(&along) && far.abs() < 60.0;
                (faces && on).then_some((k, along, far.abs()))
            });
            if let Some((k, along, _)) = near.min_by(|a, b| a.2.total_cmp(&b.2)) {
                self.walls[k].points.push((along, x.clone()));
            }
        }
        for w in &mut self.walls {
            w.points.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }

    /// Signs of its points in the plan: before their walls, one behind the other where they are at one
    /// place.
    fn signs(&self, low: Point2, n: f64) -> Vec<(Point2, &'static str, Vec<Shape>)> {
        let mut out: Vec<(Point2, &'static str, Vec<Shape>)> = Vec::new();
        for x in &self.points {
            let at = sub(x.at, low);
            let way = x.out.unwrap_or(Point2::new(0.0, 1.0));
            let u = Point2::new(way.y, -way.x);
            let from = if x.out.is_some() { 1.7 } else { 0.0 };
            let spots = (0..8).map(|k| {
                let far = (from + f64::from(k) * fitters::STEP) * n;
                let at = Point2::new(at.x + way.x * far, at.y + way.y * far);
                fitters::signs(x.sort, x.count, at, u, n)
            });
            let spots: Vec<_> = spots.collect();
            let free = |all: &&Vec<(Point2, Vec<Shape>)>| {
                let near = |a: Point2| {
                    out.iter()
                        .any(|o| len(sub(o.0, a)) < 2.0 * fitters::SIGN * n)
                };
                !all.iter().any(|s| near(s.0))
            };
            let all = spots.iter().find(free).unwrap_or(&spots[0]);
            let all = all
                .iter()
                .map(|(at, s)| (*at, fitters::layer(x.sort), s.clone()));
            out.extend(all.collect::<Vec<_>>());
        }
        out
    }

    /// What the signs mean.
    fn legend(&self, language: &str, n: f64) -> Option<Block> {
        let sorts = bimowl_core::model::POINTS.into_iter();
        let sorts: Vec<&str> = sorts
            .filter(|s| self.points.iter().any(|x| x.sort == *s))
            .collect();
        if sorts.is_empty() {
            return None;
        }
        let (all, wide, high) = fitters::legend(language, &sorts, n);
        let mut b = Block {
            scale: n,
            prims: Vec::new(),
            low: Point2::new(0.0, -high),
            high: Point2::new(wide, 0.0),
        };
        for (layer, shape) in all {
            b.push(layer, shape);
        }
        Some(b)
    }

    /// What it looks like, without names: the same for rooms that are the same.
    fn look(&self) -> String {
        let low = low(&self.ring);
        let mut out = String::new();
        let point = |q: &Point2| format!("{} {};", r1(q.x), r1(q.y));
        let all = self.walls.iter().flat_map(|w| &w.prims);
        for x in self.plan.iter().chain(all) {
            out += x.layer;
            out += &match &x.shape {
                Shape::Line(a, b) => point(a) + &point(b),
                Shape::Polygon(v) => v.iter().map(point).collect(),
                Shape::Hatch(v, m) => v.iter().map(point).collect::<String>() + m,
                Shape::Circle(c, r) => point(c) + &r1(*r),
                Shape::Arc(c, r, a, b) => point(c) + &[*r, *a, *b].map(r1).join(" "),
                Shape::Text(..) | Shape::Dim(..) => String::new(),
            };
        }
        for x in &self.points {
            out += &format!("{} {} {:.0} ", x.sort, x.count, x.z);
            out += &point(&sub(x.at, low));
        }
        let corners = self.ring.iter().map(|q| point(&sub(*q, low)));
        out + &corners.collect::<String>()
    }

    /// On the smallest paper up to `largest` that holds all of it at 1:20 or 1:25, else on several sheets:
    /// the walls at 1:25, in parts where they are too long for one, and the plan as large as it can be.
    fn pages(&self, p: &Project, fact: &Room, same: &[usize], largest: &Paper) -> Vec<Drawing> {
        let papers = || {
            let all = Paper::ALL.into_iter();
            all.filter(|x| x.size.0 <= largest.size.0)
        };
        let title = say::say(
            &p.language,
            "{0} walls of {1}",
            &[&p.name, &called(p, same[0])],
        );
        let sheets = |blocks: Vec<Block>, n: f64, paper: Paper| -> Option<Vec<Drawing>> {
            let one = Paper {
                scale: Some(n),
                ..paper
            };
            let sheet = |prims| {
                let mut d = Drawing {
                    title: title.clone(),
                    prims,
                    paper: one,
                    language: p.language.clone(),
                    ..Drawing::default()
                };
                settle_dims(&mut d, n);
                d
            };
            let pages = packed(blocks, paper.room())?;
            Some(pages.into_iter().map(sheet).collect())
        };
        let first = |n: f64| {
            let mut v = vec![self.plan(n), View::words(p, fact, same, n)];
            v.extend(self.legend(&p.language, n));
            v
        };
        let walls = |n: f64, wide: Mm| -> Vec<Block> {
            let all = (0..self.walls.len()).flat_map(|k| self.parts(k, n, wide));
            all.collect()
        };
        for paper in papers() {
            for n in &SCALES[..2] {
                let mut all = first(*n);
                all.extend(walls(*n, Mm::MAX));
                if let Some(d) = sheets(all, *n, paper).filter(|d| d.len() == 1) {
                    return d;
                }
            }
        }
        let last = papers().next_back().unwrap_or_default();
        let wide = last.room().0;
        let most = SCALES[1..].iter().find_map(|n| {
            let mut all = first(*n);
            all.extend(walls(*n, wide));
            let mut out = sheets(all, *n, last);
            if out.is_none() {
                let mut plan = SCALES[1..].iter();
                out = plan.find_map(|n| sheets(first(*n), *n, last));
                let more = sheets(walls(*n, wide), *n, last);
                out = out.zip(more).map(|(a, b)| [a, b].concat());
            }
            out.filter(|d| d.len() <= SHEETS || *n > 100.0)
        });
        most.unwrap_or_default()
    }

    /// The rows of sizes round the plan of a room square to the paper: what stands at the walls and how
    /// deep it is, doors and windows, the corners, and all of it.
    fn rows(&self, b: &mut Block, ring: &[Point2], high: Point2, n: f64) {
        let low = low(&self.ring);
        let order = [Look::South, Look::West, Look::North, Look::East];
        let mut stands: [Vec<Mm>; 4] = Default::default();
        let mut holes: [Vec<Mm>; 4] = Default::default();
        for w in self.walls.iter().filter(|w| w.side.way.is_empty()) {
            let look = w.side.look();
            let k = order.iter().position(|o| {
                let d = o.dir();
                d.x * look.x + d.y * look.y > 0.9
            });
            let Some(k) = k else { continue };
            // sizes along x on the sides below and above, along y left and right
            let of = |q: Point2, k: usize| if k.is_multiple_of(2) { q.x } else { q.y };
            let at = |x: Mm| of(sub(w.side.place(x.clamp(0.0, w.side.l)), low), k);
            for (x, _) in &w.holes {
                holes[k].extend([at(x.0), at(x.1)]);
            }
            for (x, far) in &w.deep {
                stands[k].extend([at(x.0), at(x.1)]);
                let mid = f64::midpoint(at(x.0), at(x.1));
                let half = f64::midpoint(0.0, if k.is_multiple_of(2) { high.x } else { high.y });
                // on the nearer of the sides across
                let side = match (k.is_multiple_of(2), mid < half) {
                    (true, true) => 1,
                    (true, false) => 3,
                    (false, true) => 0,
                    (false, false) => 2,
                };
                let face = sub(w.side.a, low);
                let front = Point2::new(face.x - look.x * far, face.y - look.y * far);
                stands[side].extend([of(face, side), of(front, side)]);
            }
        }
        for k in 0..4 {
            let end = if k % 2 == 0 { high.x } else { high.y };
            let corners = ring.iter().map(|q| if k % 2 == 0 { q.x } else { q.y });
            let mut rows: Vec<Vec<Mm>> = Vec::new();
            let mut add = |v: Vec<Mm>, least: usize| {
                let v = v.into_iter().filter(|x| *x > -1.0 && *x < end + 1.0);
                let v = stops(v.chain([0.0, end]).collect());
                if v.len() > least && !rows.contains(&v) {
                    rows.push(v);
                }
            };
            add(std::mem::take(&mut stands[k]), 2);
            add(std::mem::take(&mut holes[k]), 2);
            if k < 2 {
                // a drain in the floor, a light at the ceiling: from the walls
                let inner = self.points.iter().filter(|x| x.out.is_none());
                let inner = inner.map(|x| sub(x.at, low));
                add(inner.map(|q| if k == 0 { q.x } else { q.y }).collect(), 2);
                add(corners.collect(), 2);
                add(Vec::new(), 1);
            }
            for (i, v) in rows.iter().enumerate() {
                match k {
                    0 => b.across(v, -self.edge, i, n),
                    1 => b.up(v, -self.edge, i, true, n),
                    2 => b.above(v, high.y + self.edge, i, n),
                    _ => b.up(v, high.x + self.edge, i, false, n),
                }
            }
        }
    }

    /// The plan with its marks and sizes.
    fn plan(&self, n: f64) -> Block {
        let low = low(&self.ring);
        let ring: Vec<Point2> = self.ring.iter().map(|q| sub(*q, low)).collect();
        let high = ring.iter().fold(Point2::new(0.0, 0.0), |a, q| {
            Point2::new(a.x.max(q.x), a.y.max(q.y))
        });
        let mut b = Block {
            scale: n,
            prims: self.plan.clone(),
            low: Point2::new(-self.edge, -self.edge),
            high: Point2::new(high.x + self.edge, high.y + self.edge),
        };
        // square to the paper: its corners from left to right and from below; else each of its sides
        let square = (0..ring.len()).all(|k| {
            let v = sub(ring[(k + 1) % ring.len()], ring[k]);
            v.x.abs() < 1.0 || v.y.abs() < 1.0
        });
        if square {
            self.rows(&mut b, &ring, high, n);
        } else {
            let mut most = 0;
            for w in self.walls.iter().filter(|w| w.side.way.is_empty()) {
                let deep = w.deep.iter().flat_map(|x| [x.0.0, x.0.1]);
                let holes = w.holes.iter().flat_map(|x| [x.0.0, x.0.1]);
                let mut rows: Vec<Vec<Mm>> = Vec::new();
                for (v, least) in [(deep.collect(), 2), (holes.collect(), 2), (Vec::new(), 1)] {
                    let v: Vec<Mm> = v;
                    let v = v.into_iter().filter(|x| *x > 0.0 && *x < w.side.l);
                    let v = stops(v.chain([0.0, w.side.l]).collect());
                    if v.len() > least && !rows.contains(&v) {
                        rows.push(v);
                    }
                }
                most = most.max(rows.len());
                for (i, v) in rows.iter().enumerate() {
                    let off = self.edge + (4.0 + ROW * i as f64) * n;
                    for x in v.windows(2) {
                        let (p, q) = (w.side.place(x[0]), w.side.place(x[1]));
                        b.dim(sub(p, low), sub(q, low), off);
                    }
                }
            }
            let more = Point2::new(ROW * n * most as f64, ROW * n * most as f64);
            b.low = Point2::new(
                b.low.x.min(-self.edge - more.x),
                b.low.y.min(-self.edge - more.y),
            );
            b.high = Point2::new(b.high.x + more.x, b.high.y + more.y);
            // round: how wide and how deep
            if self.walls.iter().any(|w| !w.side.way.is_empty()) || self.walls.is_empty() {
                b.across(&[0.0, high.x], -self.edge, most, n);
                b.up(&[0.0, high.y], -self.edge, most, true, n);
            }
        }
        let signs = self.signs(low, n);
        let taken: Vec<Point2> = signs.iter().map(|s| s.0).collect();
        for (_, layer, shapes) in signs {
            shapes.into_iter().for_each(|s| b.push(layer, s));
        }
        for (k, (at, look)) in self.marks(&ring, &taken, low, n).into_iter().enumerate() {
            let r = MARK * n;
            let on = |x: Mm, y: Mm| {
                Point2::new(
                    at.x + look.x * x * r - look.y * y * r,
                    at.y + look.y * x * r + look.x * y * r,
                )
            };
            for side in [0.66, -0.66] {
                b.push("A-ANNO", Shape::Line(on(0.75, side), on(1.7, 0.0)));
            }
            b.push("A-ANNO", Shape::Circle(at, r));
            b.push("A-ANNO", Shape::Text(at, TEXT, letter(k)));
        }
        b
    }

    /// What the room is and what it is made of.
    fn words(p: &Project, fact: &Room, same: &[usize], n: f64) -> Block {
        let mut b = Block {
            scale: n,
            prims: Vec::new(),
            low: Point2::new(0.0, 0.0),
            high: Point2::new(0.0, 0.0),
        };
        // what it is made of
        let [floor, walls, ceiling, skirting] = lists::wears(p, fact);
        let number = |v: f64| say::decimal(&p.language, format!("{v:.2}"));
        let word = |w| say::word(&p.language, w);
        let high = match fact.top {
            Some(top) => format!("{}-{}", number(fact.height), number(top)),
            None => number(fact.height),
        };
        let mut lines = vec![
            called(p, same[0]),
            say::say(
                &p.language,
                "{0} m2, {1} m high",
                &[&number(fact.area), &high],
            ),
        ];
        for (what, stuff) in [
            ("floor", floor),
            ("walls", walls),
            ("skirting", skirting),
            ("ceiling", ceiling),
        ] {
            if !stuff.is_empty() {
                lines.push(format!("{}: {stuff}", word(what)));
            }
        }
        if same.len() > 1 {
            let names: Vec<String> = same[1..].iter().take(4).map(|i| called(p, *i)).collect();
            lines.push(format!("{}: {}", word("the same"), names.join(", ")));
            if same.len() > 5 {
                let more = (same.len() - 5).to_string();
                lines.push(say::say(&p.language, "and {0} more", &[&more]));
            }
        }
        let mid = 0.0;
        for (k, t) in lines.into_iter().enumerate() {
            let h = if k == 0 { 1.4 * TEXT } else { TEXT };
            let wide = 0.6 * h / 100.0 * n * t.chars().count() as f64;
            b.low.y -= if k < 2 { 5.5 } else { 4.5 } * n;
            b.low.x = b.low.x.min(mid - wide / 2.0);
            b.high.x = b.high.x.max(mid + wide / 2.0);
            b.push("A-ANNO", Shape::Text(Point2::new(mid, b.low.y), h, t));
        }
        b.low.y -= 2.0 * n;
        b
    }

    /// Where the marks stand and the way they point: together where there is room, if each looks another
    /// way; else each before its wall.
    fn marks(
        &self,
        ring: &[Point2],
        taken: &[Point2],
        low: Point2,
        n: f64,
    ) -> Vec<(Point2, Point2)> {
        let looks: Vec<Point2> = self.walls.iter().map(|w| w.side.look()).collect();
        let apart = |k: usize| {
            let square = |a: &Point2, b: &Point2| a.x * b.x + a.y * b.y < 0.1;
            looks[..k].iter().all(|l| square(l, &looks[k]))
        };
        let mut stands: Vec<(Point2, Point2)> = Vec::new();
        for x in &self.plan {
            if ["A-FURN", "P-FIXT", "A-DOOR", "S-COLS", "A-STAIR"].contains(&x.layer) {
                let ends = match &x.shape {
                    Shape::Line(a, b) => vec![(*a, *b)],
                    Shape::Polygon(v) => {
                        (0..v.len()).map(|i| (v[i], v[(i + 1) % v.len()])).collect()
                    }
                    Shape::Circle(c, r) => {
                        let v = circle_points(*c, *r);
                        (0..v.len()).map(|i| (v[i], v[(i + 1) % v.len()])).collect()
                    }
                    _ => Vec::new(),
                };
                stands.extend(ends);
            }
        }
        let sides = (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()]));
        stands.extend(sides);
        let pieces = self.plan.iter().filter_map(|x| match &x.shape {
            Shape::Polygon(v) if ["A-FURN", "P-FIXT"].contains(&x.layer) => Some(v),
            _ => None,
        });
        let pieces: Vec<&Vec<Point2>> = pieces.collect();
        let free = |q: Point2| {
            if pieces.iter().any(|v| inside(v, q)) {
                return 0.0;
            }
            let each = stands.iter().map(|(a, b)| from(q, *a, *b));
            let signs = taken
                .iter()
                .map(|s| (len(sub(q, *s)) - fitters::SIGN * n).max(0.0));
            each.chain(signs).fold(Mm::MAX, f64::min)
        };
        let high = ring.iter().fold(Point2::new(0.0, 0.0), |a, q| {
            Point2::new(a.x.max(q.x), a.y.max(q.y))
        });
        let best = |spots: Vec<Point2>, need: Mm| {
            let middle = Point2::new(high.x / 2.0, high.y / 2.0);
            let score = |q: &Point2| free(*q).min(need) - 0.02 * len(sub(*q, middle));
            let spots = spots.into_iter().filter(|q| inside(ring, *q));
            spots.max_by(|a, b| score(a).total_cmp(&score(b)))
        };
        if looks.len() <= 4 && (0..looks.len()).all(apart) {
            let grid = (1..24).flat_map(|i| {
                (1..24).map(move |j| (f64::from(i) / 24.0 * high.x, f64::from(j) / 24.0 * high.y))
            });
            let grid = grid.map(|(x, y)| Point2::new(x, y)).collect();
            let at = best(grid, 3.6 * MARK * n).unwrap_or(ring[0]);
            let out = 1.5 * MARK * n;
            let each = looks.iter().map(|l| {
                let at = Point2::new(at.x + l.x * out, at.y + l.y * out);
                (at, *l)
            });
            return each.collect();
        }
        let each = self.walls.iter().zip(looks).map(|(w, l)| {
            let spots = (1..10)
                .flat_map(|i| (0..6).map(move |j| (f64::from(i) / 10.0, 3.0 + f64::from(j) * 2.0)));
            let (a, b) = w.side.middle();
            let (a, b) = (sub(a, low), sub(b, low));
            let spots = spots.map(|(t, k)| {
                let q = Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                Point2::new(q.x - l.x * k * MARK * n, q.y - l.y * k * MARK * n)
            });
            let spots: Vec<Point2> = spots.collect();
            let mid = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            (best(spots, 1.8 * MARK * n).unwrap_or(mid), l)
        });
        each.collect()
    }

    /// The view of one wall with its sizes, in parts no wider than the paper. It is parted beside what
    /// stands there and beside doors and windows, not in the middle of them, where that can be.
    fn parts(&self, k: usize, n: f64, wide: Mm) -> Vec<Block> {
        let w = &self.walls[k];
        // beside the view are at most two rows of heights to the left and one to the right
        let most = (wide - 32.0) * n;
        let mut cuts = vec![0.0];
        loop {
            let from = cuts[cuts.len() - 1];
            if w.side.l - from <= most {
                break;
            }
            // as long as each other, not a sliver at the end
            let left = w.side.l - from;
            let end = from + left / (left / most).ceil();
            let all = || w.stands.iter().chain(&w.holes).map(|x| x.0);
            let whole = |c: &Mm| all().all(|x| *c <= x.0 + 1.0 || *c >= x.1 - 1.0);
            let near = all().flat_map(|x| [x.0, x.1]).chain([end]);
            let near = near.filter(|c| *c > from + 0.3 * most && *c <= end);
            cuts.push(near.filter(whole).fold(0.0, f64::max).max(0.0));
            let last = cuts.len() - 1;
            if cuts[last] == 0.0 {
                cuts[last] = end;
            }
        }
        cuts.push(w.side.l);
        let count = cuts.len() - 1;
        let each = cuts.windows(2).enumerate();
        let each = each.map(|(i, c)| self.elevation(k, n, (c[0], c[1]), (i + 1, count)));
        each.collect()
    }

    /// A wall from one place to another, part `i` of `count`.
    fn elevation(
        &self,
        k: usize,
        n: f64,
        (from, to): (Mm, Mm),
        (i, count): (usize, usize),
    ) -> Block {
        let w = &self.walls[k];
        let l = to - from;
        let window = [from - 0.01, -1.0, to + 0.01, w.top + 1.0];
        let prims = w.prims.iter().flat_map(|x| {
            let shapes = match count {
                1 => vec![x.shape.clone()],
                _ => clipped(&x.shape, &window),
            };
            let by = Point2::new(-from, 0.0);
            shapes.into_iter().map(move |s| Prim {
                shape: moved(&s, by),
                ..x.clone()
            })
        });
        let mut b = Block {
            scale: n,
            prims: prims.collect(),
            low: Point2::new(0.0, 0.0),
            high: Point2::new(l, w.top),
        };
        let here = |x: &&Spans| x.0.1 > from + 1.0 && x.0.0 < to - 1.0;
        let mut row = 0;
        for all in [&w.stands, &w.holes] {
            let x = all
                .iter()
                .filter(here)
                .flat_map(|v| [v.0.0 - from, v.0.1 - from]);
            let x = x.filter(|x| *x > 5.0 && *x < l - 5.0);
            let all = stops(x.chain([0.0, l]).collect());
            if all.len() > 2 {
                b.across(&all, 0.0, row, n);
                row += 1;
            }
        }
        // of taps and the drain between them only the drain
        let end = if to < w.side.l - 1.0 { to } else { Mm::MAX };
        let points: Vec<&(Mm, Point)> = w
            .points
            .iter()
            .filter(|x| x.0 >= from && x.0 < end)
            .collect();
        let tap = |x: &Point| ["water", "hot"].contains(&x.sort);
        let drained = |x: &(Mm, Point)| {
            let mut all = points.iter();
            tap(&x.1)
                && all.any(|y| y.1.sort == "waste" && y.1.of == x.1.of && (x.0 - y.0).abs() < 100.0)
        };
        let along = points.iter().filter(|x| !drained(x)).map(|x| x.0 - from);
        let along = stops(along.chain([0.0, l]).collect());
        if along.len() > 2 {
            b.across(&along, 0.0, row, n);
            row += 1;
        }
        b.across(&[0.0, l], 0.0, row, n);
        let level = Point2::new(1.0, 0.0);
        let mut taken: Vec<Rect> = Vec::new();
        let mut lines: Vec<(Point2, Point2)> = Vec::new();
        for x in b.prims.iter().filter(|x| x.layer != JOINTS) {
            match &x.shape {
                Shape::Line(p, q) => lines.push((*p, *q)),
                Shape::Polygon(v) => {
                    lines.extend((0..v.len()).map(|i| (v[i], v[(i + 1) % v.len()])));
                }
                _ => {}
            }
        }
        let mut said: Vec<(Point2, Mm)> = Vec::new();
        for (x, q) in &points {
            let at = Point2::new(x - from, q.z);
            for (at, shapes) in fitters::signs(q.sort, q.count, at, level, n) {
                taken.push(Rect::round(at, fitters::SIGN * n));
                shapes
                    .into_iter()
                    .for_each(|s| b.push(fitters::layer(q.sort), s));
            }
        }
        for (x, q) in points.iter().rev() {
            let at = Point2::new(x - from, q.z);
            // the same height just beside it is said once
            if said
                .iter()
                .any(|s| (s.1 - q.z).abs() < 1.0 && (s.0.x - at.x).abs() < 160.0)
            {
                continue;
            }
            said.push((at, q.z));
            let side = Point2::new(
                at.x + f64::from(q.count - 1) * fitters::SIGN * 1.1 * n,
                at.y,
            );
            let text = fitters::height(side, q.z, &mut taken, &lines, n);
            b.push(fitters::layer(q.sort), text);
        }
        let up = |all: &[Spans], more: &[Mm]| {
            let z = all.iter().filter(here).flat_map(|v| [v.1.0, v.1.1]);
            let z = z
                .chain(more.iter().copied())
                .filter(|z| *z > 5.0 && *z < w.top - 5.0);
            stops(z.chain([0.0, w.top]).collect())
        };
        let holes = up(&w.holes, &w.ends);
        if holes.len() > 2 {
            b.up(&holes, 0.0, 0, true, n);
        }
        b.up(&[0.0, w.top], 0.0, usize::from(holes.len() > 2), true, n);
        let pieces = up(&w.stands, &[]);
        if pieces.len() > 2 {
            b.up(&pieces, l, 0, false, n);
        }
        let at = Point2::new(l / 2.0, b.low.y - (MARK + 2.0) * n);
        b.push("A-ANNO", Shape::Circle(at, MARK * n));
        b.push("A-ANNO", Shape::Text(at, TEXT, letter(k)));
        if count > 1 {
            let beside = Point2::new(at.x + (MARK + 5.0) * n, at.y);
            b.push("A-ANNO", Shape::Text(beside, TEXT, format!("{i}/{count}")));
        }
        b.low.y -= (2.0 * MARK + 2.5) * n;
        b
    }
}

/// A, B, … Z, A1, B1, …
fn letter(k: usize) -> String {
    let c = char::from(b'A' + (k % 26) as u8);
    match k / 26 {
        0 => c.to_string(),
        r => format!("{c}{r}"),
    }
}

fn low(ring: &[Point2]) -> Point2 {
    let first = Point2::new(f64::MAX, f64::MAX);
    ring.iter()
        .fold(first, |a, q| Point2::new(a.x.min(q.x), a.y.min(q.y)))
}

/// How far a point is from a line between two others.
fn from(q: Point2, a: Point2, b: Point2) -> Mm {
    let (v, w) = (sub(b, a), sub(q, a));
    let l = v.x * v.x + v.y * v.y;
    let t = if l > 0.0 {
        ((w.x * v.x + w.y * v.y) / l).clamp(0.0, 1.0)
    } else {
        0.0
    };
    len(sub(w, Point2::new(v.x * t, v.y * t)))
}

/// In order, without those that say the same.
fn stops(mut v: Vec<Mm>) -> Vec<Mm> {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < 5.0);
    v
}

/// A picture with its sizes, and the room it takes.
struct Block {
    scale: f64,
    prims: Vec<Prim>,
    low: Point2,
    high: Point2,
}

impl Block {
    fn push(&mut self, layer: &'static str, shape: Shape) {
        self.prims.push(Prim {
            layer,
            id: None,
            shape,
        });
    }

    fn dim(&mut self, a: Point2, b: Point2, off: Mm) {
        self.push("A-DIMS", Shape::Dim(a, b, off, Point2::new(0.0, 0.0)));
    }

    /// A row of sizes under `y`.
    fn across(&mut self, x: &[Mm], y: Mm, row: usize, n: f64) {
        let off = -(5.0 + ROW * row as f64) * n;
        for w in x.windows(2) {
            self.dim(Point2::new(w[0], y), Point2::new(w[1], y), off);
        }
        self.low.y = self.low.y.min(y + off - 2.0 * n);
    }

    /// A row of sizes over `y`.
    fn above(&mut self, x: &[Mm], y: Mm, row: usize, n: f64) {
        let off = (5.0 + ROW * row as f64) * n;
        for w in x.windows(2) {
            self.dim(Point2::new(w[0], y), Point2::new(w[1], y), off);
        }
        self.high.y = self.high.y.max(y + off + 4.0 * n);
    }

    /// A row of heights beside `x`.
    fn up(&mut self, z: &[Mm], x: Mm, row: usize, left: bool, n: f64) {
        let off = (6.0 + ROW * row as f64) * n * if left { 1.0 } else { -1.0 };
        for w in z.windows(2) {
            self.dim(Point2::new(x, w[0]), Point2::new(x, w[1]), off);
        }
        match left {
            true => self.low.x = self.low.x.min(x - off - 4.0 * n),
            false => self.high.x = self.high.x.max(x - off + 2.0 * n),
        }
    }
}

fn moved(s: &Shape, by: Point2) -> Shape {
    let to = |q: &Point2| Point2::new(q.x + by.x, q.y + by.y);
    match s {
        Shape::Line(a, b) => Shape::Line(to(a), to(b)),
        Shape::Polygon(v) => Shape::Polygon(v.iter().map(to).collect()),
        Shape::Hatch(v, m) => Shape::Hatch(v.iter().map(to).collect(), m.clone()),
        Shape::Circle(c, r) => Shape::Circle(to(c), *r),
        Shape::Arc(c, r, a, b) => Shape::Arc(to(c), *r, *a, *b),
        Shape::Text(q, h, t) => Shape::Text(to(q), *h, t.clone()),
        Shape::Dim(a, b, off, m) => Shape::Dim(to(a), to(b), *off, *m),
    }
}

/// Pictures in rows from the upper left corner, each on the first sheet with room for it; `None` if one is larger
/// than a sheet. The room is in mm on paper.
fn packed(blocks: Vec<Block>, (wide, high): (Mm, Mm)) -> Option<Vec<Vec<Prim>>> {
    let n = blocks.first().map(|b| b.scale)?;
    let (wide, high, gap) = (wide * n, high * n, GAP * n);
    // rows from above: of which sheet, their upper edge, how high and how far they are full
    let mut rows: Vec<(usize, Mm, Mm, Mm)> = Vec::new();
    let mut placed: Vec<(usize, Mm, Block)> = Vec::new();
    for b in blocks {
        let (w, h) = (b.high.x - b.low.x, b.high.y - b.low.y);
        if w > wide || h > high {
            return None;
        }
        // in the first row with room for it; the last one of a sheet may grow
        let ends = |k: usize| rows.get(k + 1).is_none_or(|x| x.0 != rows[k].0);
        let fits = |k: &usize| {
            let r = rows[*k];
            r.3 + w <= wide && (h <= r.2 || (ends(*k) && r.1 + h <= high))
        };
        let k = (0..rows.len()).find(fits);
        // under the last row of a sheet, or on a new one
        let below = |k: &usize| ends(*k) && rows[*k].1 + rows[*k].2 + gap + h <= high;
        let (new, row) = match (0..rows.len()).find(below) {
            Some(k) => (k + 1, (rows[k].0, rows[k].1 + rows[k].2 + gap, 0.0, 0.0)),
            None => (
                rows.len(),
                (rows.last().map_or(0, |x| x.0 + 1), 0.0, 0.0, 0.0),
            ),
        };
        if k.is_none() {
            rows.insert(new, row);
            placed
                .iter_mut()
                .filter(|x| x.0 >= new)
                .for_each(|x| x.0 += 1);
        }
        let k = k.unwrap_or(new);
        rows[k].2 = rows[k].2.max(h);
        placed.push((k, rows[k].3, b));
        rows[k].3 += w + gap;
    }
    let mut pages: Vec<Vec<Prim>> = vec![Vec::new(); rows.last()?.0 + 1];
    // the pictures of a row stand on one line
    for (k, x, b) in placed {
        let (page, y, tall, _) = rows[k];
        let by = Point2::new(x - b.low.x, -y - tall - b.low.y);
        pages[page].extend(b.prims.into_iter().map(|q| Prim {
            shape: moved(&q.shape, by),
            ..q
        }));
    }
    Some(pages)
}

/// Whether some of it is in the room or on its edge.
fn near_ring(ring: &[Point2], s: &Shape) -> bool {
    let edge = |q: &Point2| {
        let sides = (0..ring.len()).map(|i| from(*q, ring[i], ring[(i + 1) % ring.len()]));
        inside(ring, *q) || sides.fold(Mm::MAX, f64::min) < 20.0
    };
    match s {
        Shape::Line(a, b) => (0..=10).any(|k| edge(&at(*a, *b, f64::from(k) / 10.0))),
        Shape::Polygon(v) | Shape::Hatch(v, _) => v.iter().any(edge),
        Shape::Circle(c, _) | Shape::Text(c, ..) => edge(c),
        Shape::Arc(c, r, a, b) => (0..=10).any(|k| {
            let t = (a + (b - a).rem_euclid(360.0) * f64::from(k) / 10.0).to_radians();
            edge(&Point2::new(c.x + r * t.cosine(), c.y + r * t.sine()))
        }),
        Shape::Dim(..) => false,
    }
}

/// The plan of the level round a room, its corner at the origin.
fn around(
    p: &Project,
    i: usize,
    ring: &[Point2],
    plan: &Drawing,
    (edge, doors): (Mm, &BTreeSet<String>),
) -> Vec<Prim> {
    const SHOWN: [&str; 13] = [
        "A-WALL",
        "A-WALL-HATCH",
        "A-WALL-LAYR",
        "A-WALL-PRJ",
        "S-COLS",
        "S-COLS-HATCH",
        "A-DOOR",
        "A-GLAZ",
        "A-STAIR",
        "A-LIFT",
        "A-HRAL",
        "A-FURN",
        "P-FIXT",
    ];
    let low = low(ring);
    let high = ring
        .iter()
        .fold(low, |a, q| Point2::new(a.x.max(q.x), a.y.max(q.y)));
    let window = [low.x - edge, low.y - edge, high.x + edge, high.y + edge];
    let room = &p.elements[i];
    let own: BTreeSet<String> = p
        .elements
        .iter()
        .filter(|e| e.level == room.level)
        .filter(|e| matches!(&e.data, ElementData::Piece(x) if x.room == room.name))
        .map(|e| e.id().to_string())
        .collect();
    let mut out = Vec::new();
    for x in plan.prims.iter().filter(|x| SHOWN.contains(&x.layer)) {
        let piece = ["A-FURN", "P-FIXT"].contains(&x.layer);
        if piece && !x.id.as_ref().is_some_and(|id| own.contains(id)) {
            continue;
        }
        // not the stairs, lifts and doors of the room next door
        let other = ["A-STAIR", "A-LIFT", "A-HRAL", "A-DOOR"].contains(&x.layer);
        for shape in clipped(&x.shape, &window) {
            let own = match x.layer {
                "A-DOOR" => x.id.as_ref().is_some_and(|id| doors.contains(id)),
                _ => near_ring(ring, &shape),
            };
            if other && !own {
                continue;
            }
            out.push(Prim {
                layer: x.layer,
                id: x.id.clone(),
                shape: moved(&shape, Point2::new(-low.x, -low.y)),
            });
        }
    }
    out
}

/// From where to where a line is in a window, as shares of it.
fn within(a: Point2, b: Point2, w: &[Mm; 4]) -> Option<(f64, f64)> {
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    let v = sub(b, a);
    for (d, lo, hi) in [(v.x, w[0] - a.x, w[2] - a.x), (v.y, w[1] - a.y, w[3] - a.y)] {
        if d.abs() < 1e-9 {
            if lo >= 0.0 || hi <= 0.0 {
                return None;
            }
            continue;
        }
        let (p, q) = (lo / d, hi / d);
        t0 = t0.max(p.min(q));
        t1 = t1.min(p.max(q));
    }
    (t1 - t0 > 1e-9).then_some((t0, t1))
}

fn at(a: Point2, b: Point2, t: f64) -> Point2 {
    Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}

/// What of a shape is in a window; texts and sizes are left out.
pub(crate) fn clipped(s: &Shape, w: &[Mm; 4]) -> Vec<Shape> {
    let holds = |q: &Point2| q.x >= w[0] && q.x <= w[2] && q.y >= w[1] && q.y <= w[3];
    let line = |a: Point2, b: Point2| {
        let t = within(a, b, w)?;
        Some(Shape::Line(at(a, b, t.0), at(a, b, t.1)))
    };
    let bow = |c: Point2, r: Mm, from: f64, to: f64| -> Vec<Shape> {
        let end = from + (to - from).rem_euclid(360.0);
        let end = if end - from < 1e-9 { from + 360.0 } else { end };
        // where it crosses the edges of the window
        let mut cuts = vec![from, end];
        for (off, turn) in [
            (w[0] - c.x, 0.0),
            (w[2] - c.x, 0.0),
            (w[1] - c.y, 90.0),
            (w[3] - c.y, 90.0),
        ] {
            if off.abs() < r {
                let half = crate::deg(Point2::new(off, (r * r - off * off).sqrt()));
                for t in [turn + half, turn - half] {
                    let t = from + (t - from).rem_euclid(360.0);
                    if t < end {
                        cuts.push(t);
                    }
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        let on = |t: f64| {
            let (s, k) = t.to_radians().sine_cosine();
            Point2::new(c.x + r * k, c.y + r * s)
        };
        let parts = cuts.windows(2).filter(|x| x[1] - x[0] > 1e-6);
        let parts = parts.filter(|x| holds(&on((x[0] + x[1]) / 2.0)));
        parts.map(|x| Shape::Arc(c, r, x[0], x[1])).collect()
    };
    match s {
        Shape::Line(a, b) => line(*a, *b).into_iter().collect(),
        Shape::Polygon(v) if v.iter().all(holds) => vec![s.clone()],
        Shape::Polygon(v) => (0..v.len())
            .filter_map(|i| line(v[i], v[(i + 1) % v.len()]))
            .collect(),
        Shape::Hatch(v, m) => {
            let mut v = v.clone();
            for (k, sign) in [(0, 1.0), (1, 1.0), (2, -1.0), (3, -1.0)] {
                let d = |q: &Point2| sign * (if k % 2 == 0 { q.x } else { q.y } - w[k]);
                let mut next = Vec::new();
                for i in 0..v.len() {
                    let (a, b) = (v[i], v[(i + 1) % v.len()]);
                    let (da, db) = (d(&a), d(&b));
                    if da >= 0.0 {
                        next.push(a);
                    }
                    if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                        next.push(at(a, b, da / (da - db)));
                    }
                }
                v = next;
            }
            match v.len() > 2 {
                true => vec![Shape::Hatch(v, m.clone())],
                false => Vec::new(),
            }
        }
        Shape::Circle(c, r) => {
            let r2 = Point2::new(*r, *r);
            match holds(&sub(*c, r2)) && holds(&Point2::new(c.x + r, c.y + r)) {
                true => vec![s.clone()],
                false => bow(*c, *r, 0.0, 360.0),
            }
        }
        Shape::Arc(c, r, a, b) => bow(*c, *r, *a, *b),
        Shape::Text(..) | Shape::Dim(..) => Vec::new(),
    }
}

/// What one sees of one side of the room `i`; `None` where no wall is.
fn wall(
    p: &Project,
    g: &Geometry,
    i: usize,
    side: Side,
    height: Mm,
    coats: &[Part],
) -> Option<Wall> {
    let room = &p.elements[i];
    let floor = g.items[i].solids.first()?.z0;
    // a dormer over it is on the level of the roof
    let over = p.levels.iter().position(|l| l.name == room.level);
    let over = over.and_then(|k| p.levels.get(k + 1)).map(|l| &l.name);
    let over = over.filter(|_| !g.items[i].loft.is_empty());
    let lids = |name: &str| {
        let mut all = over.iter().flat_map(|l| p.elements_on(l));
        all.any(|w| w.name == name && matches!(&w.data, ElementData::Wall(w) if w.dormer.is_some()))
    };
    let lights = |e: &Element| {
        over == Some(&e.level)
            && match &e.data {
                ElementData::Wall(w) => w.dormer.is_some(),
                ElementData::Window(w) => lids(&w.wall),
                _ => false,
            }
    };
    let on = || {
        let all = p.elements.iter().zip(&g.items);
        all.filter(|(e, _)| e.level == room.level || lights(e))
    };
    let number = |it: &Item| g.items.iter().position(|x| std::ptr::eq(x, it));
    let mut things: Vec<Thing> = Vec::new();
    let l = side.l;
    let mut seen: Vec<Seen> = Vec::new();
    let mut walls: Vec<(&str, &Item)> = Vec::new();
    let mut holes: Vec<((Mm, Mm), (Mm, Mm))> = Vec::new();
    for (e, it) in on().filter(|(e, _)| e.kind() == Kind::Wall) {
        // beside the room, its near face on this side of it
        let bodies: Vec<(&Profile, Mm)> = match &it.pitched {
            Some(r) => vec![(&r.plan, r.highest())],
            None => it.solids.iter().map(|s| (&s.profile, s.z1)).collect(),
        };
        let mut behind = bodies.into_iter().map(|b| (side.spans(b.0), b.1));
        let behind = behind.any(|(((x0, x1), (y0, y1)), z1)| {
            let along = x1.min(l) - x0.max(0.0) > 10.0 && x1 - x0 > y1 - y0;
            along && y0 < -5.0 && y1 > -300.0 && y1 < 5.0 && z1 > floor + 10.0
        });
        if !behind {
            continue;
        }
        walls.push((&e.name, it));
        // of a wall that leans the holes themselves, not the slices of them
        let leans = it.holes.iter().map(|r| {
            let x = r
                .edges()
                .into_iter()
                .flat_map(|(a, b)| [side.local(a).0, side.local(b).0]);
            let x = x.fold((Mm::MAX, Mm::MIN), |a, x| (a.0.min(x), a.1.max(x)));
            (x, (r.z0 - floor, r.z1 - floor))
        });
        let upright = it.voids.iter().filter(|_| it.holes.is_empty());
        let upright = upright.map(|v| (side.spans(&v.profile).0, (v.z0 - floor, v.z1 - floor)));
        for (x, z) in leans.chain(upright) {
            if x.1 > 1.0 && x.0 < l - 1.0 && x.1 - x.0 > 50.0 {
                holes.push((x, z));
            }
        }
        // its ends and its top, where the room goes on
        if it.pitched.is_none() && it.rake.is_none() {
            for s in &it.solids {
                let (x, _) = side.spans(&s.profile);
                seen.push(Seen {
                    ring: boxed(x, (s.z0 - floor, s.z1 - floor)),
                    front: 0.0,
                    solid: false,
                    layer: "A-WALL-PRJ",
                    id: Some(it.id.to_string()),
                });
            }
        }
        panes(&side, floor, it, "A-GLAZ", &mut seen);
    }
    if walls.is_empty() {
        return None;
    }
    for (x, z) in &holes {
        // whose hole it is: the body in it has its width
        let same = |a: Mm, b: Mm| (a - b).abs() < 5.0;
        let fills = |(e, it): &(&Element, &Item)| {
            let hung = match &e.data {
                ElementData::Door(d) => Some(&d.wall),
                ElementData::Window(w) => Some(&w.wall),
                ElementData::Opening(o) => match &o.host {
                    OpeningHost::Wall { wall, .. } => Some(wall),
                    _ => None,
                },
                _ => None,
            };
            let bodies = it.solids.iter().chain(&it.voids);
            let spans: Vec<_> = bodies.map(|s| side.spans(&s.profile).0).collect();
            // slices in a wall that leans and is round are not over each other
            let all = spans
                .iter()
                .fold((Mm::MAX, Mm::MIN), |a, s| (a.0.min(s.0), a.1.max(s.1)));
            let near = |s: (Mm, Mm), by: Mm| (s.0 - x.0).abs() < by && (s.1 - x.1).abs() < by;
            hung.is_some_and(|h| walls.iter().any(|w| w.0 == h))
                && (spans.iter().any(|s| same(s.0, x.0) && same(s.1, x.1)) || near(all, 60.0))
        };
        let of = on().find(fills).and_then(|x| number(x.1));
        if of.is_none() || things.iter().all(|t| t.of != of) {
            things.push(Thing { of, x: *x, z: *z });
        }
        seen.push(Seen {
            ring: boxed(*x, *z),
            front: 0.0,
            solid: false,
            layer: "A-WALL-PRJ",
            id: None,
        });
    }
    for (e, it) in on() {
        let host = match &e.data {
            ElementData::Door(d) => &d.wall,
            ElementData::Window(w) if w.lies.is_none() => &w.wall,
            _ => continue,
        };
        if walls.iter().any(|w| w.0 == host) {
            let layer = match e.kind() {
                Kind::Door => "A-DOOR",
                _ => "A-GLAZ",
            };
            panes(&side, floor, it, layer, &mut seen);
        }
    }
    // under a roof the wall ends where its body does
    let ceiling = g.items[i].parts.iter().any(|x| !x.solids.is_empty());
    let sloped = walls.iter().filter_map(|w| w.1.pitched.as_ref());
    let sloped: Vec<_> = sloped.filter(|_| !ceiling).collect();
    let mut head: Vec<Point2> = vec![Point2::new(0.0, height), Point2::new(l, height)];
    let item = &g.items[i];
    if !sloped.is_empty() || !item.loft.is_empty() && !ceiling {
        let mut xs: Vec<Mm> = (0..=60).map(|k| l * f64::from(k) / 60.0).collect();
        // where one face ends and another begins
        let corners = item.loft.iter().flat_map(|f| &f.ring);
        let corners = corners.map(|q| side.local(*q));
        let both = corners.flat_map(|q| [q.0 - 0.5, q.0 + 0.5]);
        xs.extend(both.filter(|x| *x > 1.0 && *x < l - 1.0));
        xs.sort_by(Mm::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        head = (xs.into_iter())
            .map(|x| {
                let q = side.place(x);
                // the room itself just before the wall, else what the wall says
                let n = side.look();
                let before = Point2::new(q.x - n.x * 20.0, q.y - n.y * 20.0);
                let tops = sloped.iter().filter_map(|r| r.top(q));
                let own = item.over(before).filter(|_| side.way.is_empty());
                Point2::new(x, own.unwrap_or(tops.fold(0.0, f64::max)) - floor)
            })
            .collect();
        // the corners of it: what lies on the line between its neighbours is none
        let mut out: Vec<Point2> = vec![head[0]];
        for k in 1..head.len() - 1 {
            let (a, b, c) = (out[out.len() - 1], head[k], head[k + 1]);
            let on = a.y + (c.y - a.y) * (b.x - a.x) / (c.x - a.x);
            if (on - b.y).abs() > 1.0 {
                out.push(b);
            }
        }
        out.push(head[head.len() - 1]);
        head = out;
    }
    let top = head.iter().map(|q| q.y).fold(0.0, f64::max);
    if top < 100.0 {
        return None;
    }
    // what stands at it
    let ring = clear(p, &g.items, &g.items[i]);
    let mut stands: Vec<Spans> = Vec::new();
    let mut deep: Vec<((Mm, Mm), Mm)> = Vec::new();
    for (e, it) in on() {
        let (layer, bodies): (_, Vec<_>) = match &e.data {
            ElementData::Piece(x) if x.room == room.name => {
                let ty = p.types.piece(&x.piece_type);
                let layer = match ty.is_some_and(|t| t.sanitary()) {
                    true => "P-FIXT",
                    false => "A-FURN",
                };
                let parts = it
                    .parts
                    .iter()
                    .flat_map(|x| x.solids.iter().map(|s| (s, !x.glass)));
                (layer, parts.collect())
            }
            ElementData::Column(_) | ElementData::Beam(_) => {
                ("S-COLS", it.solids.iter().map(|s| (s, true)).collect())
            }
            _ => continue,
        };
        let spans: Vec<_> = bodies.iter().map(|b| side.spans(&b.0.profile)).collect();
        let whole = spans
            .iter()
            .fold(((Mm::MAX, Mm::MIN), (Mm::MAX, Mm::MIN)), |a, (x, y)| {
                let grow = |a: (Mm, Mm), b: &(Mm, Mm)| (a.0.min(b.0), a.1.max(b.1));
                (grow(a.0, x), grow(a.1, y))
            });
        let here = whole.0.1 > 1.0 && whole.0.0 < l - 1.0;
        if !here || whole.1.0 > BESIDE || whole.1.1 < 1.0 {
            continue;
        }
        if e.kind() != Kind::Piece {
            // in the room, not in the wall, in the floor or beyond it
            let mid = bodies.iter().any(|(s, _)| {
                let c = match &s.profile {
                    Profile::Polygon { outer, .. } => crate::centroid(outer),
                    Profile::Circle { center, .. } => *center,
                };
                s.z1 > floor + 10.0 && inside(&ring, c)
            });
            if !mid {
                continue;
            }
        }
        let mut z = (Mm::MAX, Mm::MIN);
        for ((s, solid), (x, y)) in bodies.iter().zip(&spans) {
            // not a hob on the worktop
            if s.z1 - s.z0 > 10.0 {
                z = (z.0.min(s.z0 - floor), z.1.max(s.z1 - floor));
            }
            seen.push(Seen {
                ring: boxed(*x, (s.z0 - floor, s.z1 - floor)),
                front: y.1,
                solid: *solid,
                layer,
                id: Some(it.id.to_string()),
            });
        }
        if whole.1.0 < 100.0 {
            things.push(Thing {
                of: number(it),
                x: whole.0,
                z,
            });
            stands.push((whole.0, z));
            let ty = match &e.data {
                ElementData::Piece(x) => p.types.piece(&x.piece_type).map_or("", |t| t.shape),
                _ => "column",
            };
            if !LOOSE.contains(&ty) {
                // of one round a corner what is along this wall: the worktop has a corner in it
                let bend = bodies.iter().filter_map(|b| match &b.0.profile {
                    Profile::Polygon { outer, .. } if outer.len() == 6 => {
                        let y = outer.iter().map(|q| side.local(*q).1);
                        Some(y.filter(|y| *y > 100.0).fold(Mm::MAX, f64::min))
                    }
                    _ => None,
                });
                let far = match ty.starts_with("corner") {
                    true => bend.fold(0.0, f64::max).min(whole.1.1),
                    false => whole.1.1,
                };
                deep.push((whole.0, far));
            }
        }
    }
    let mut prims: Vec<Prim> = Vec::new();
    let window = [0.0, 0.0, l, top];
    let mut drawn: BTreeSet<[i64; 4]> = BTreeSet::new();
    let mut line = |x: &Seen, a: Point2, b: Point2, prims: &mut Vec<Prim>| {
        for (a, b) in open(a, b, x.front, &seen, &window) {
            // two boxes side by side have one edge
            let key = [a.x, a.y, b.x, b.y].map(|v| v.round() as i64);
            let key = key.min([key[2], key[3], key[0], key[1]]);
            if drawn.insert(key) {
                prims.push(Prim {
                    layer: x.layer,
                    id: x.id.clone(),
                    shape: Shape::Line(a, b),
                });
            }
        }
    };
    // joints of the tiles, where there is a coat of them
    for part in coats {
        let tiled = part.material.contains("tile");
        for s in &part.solids {
            let ((x0, x1), (y0, y1)) = side.spans(&s.profile);
            let at_wall = y0 > -2.0 && y1 < 20.0 && x1 - x0 > 20.0 && s.z1 - s.z0 > 20.0;
            if !at_wall || s.z0 - floor > top {
                continue;
            }
            let (z0, z1) = (s.z0 - floor, s.z1 - floor);
            let of = |layer, front| Seen {
                ring: Vec::new(),
                front,
                solid: false,
                layer,
                id: Some(g.items[i].id.to_string()),
            };
            if tiled {
                let x = of(JOINTS, y1);
                for k in 0..=(x1 / TILE) as usize {
                    let v = k as f64 * TILE;
                    if v > x0 + 1.0 && v < x1 - 1.0 {
                        line(&x, Point2::new(v, z0), Point2::new(v, z1), &mut prims);
                    }
                }
                for k in 0..=(z1 / TILE) as usize {
                    let v = k as f64 * TILE;
                    if v > z0 + 1.0 && v < z1 - 1.0 {
                        line(&x, Point2::new(x0, v), Point2::new(x1, v), &mut prims);
                    }
                }
            } else if y1 - y0 > 5.0 {
                // skirting: its upper edge
                let x = of("A-WALL-PRJ", y1);
                line(&x, Point2::new(x0, z1), Point2::new(x1, z1), &mut prims);
            }
        }
        // under a slope: each a piece with four corners
        for f in &part.faces {
            let mut at: Vec<(Mm, Mm, Mm, Mm)> = (f.ring.iter())
                .map(|q| (side.local(*q), f.bottom(*q) - floor, f.top(*q) - floor))
                .map(|((x, y), z0, z1)| (x, y, z0, z1))
                .collect();
            at.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (Some(a), Some(b)) = (at.first(), at.last()) else {
                continue;
            };
            let wide = b.0 - a.0;
            if at.iter().any(|q| q.1.abs() > 20.0) || wide < 20.0 {
                continue;
            }
            let front = at.iter().map(|q| q.1).fold(Mm::MAX, f64::min);
            let on = |x: Mm| {
                let k = (x - a.0) / wide;
                (a.2 + (b.2 - a.2) * k, a.3 + (b.3 - a.3) * k)
            };
            let of = |layer| Seen {
                ring: Vec::new(),
                front,
                solid: false,
                layer,
                id: Some(g.items[i].id.to_string()),
            };
            if tiled {
                let x = of(JOINTS);
                let (first, last) = ((a.0 / TILE).ceil() as i64, (b.0 / TILE) as i64);
                for v in (first..=last).map(|k| k as f64 * TILE) {
                    let (z0, z1) = on(v);
                    line(&x, Point2::new(v, z0), Point2::new(v, z1), &mut prims);
                }
                let high = a.3.max(b.3).min(top);
                for v in (1..=(high / TILE) as i64).map(|k| k as f64 * TILE) {
                    // from where to where it is between the lower and the upper edge
                    let (mut x0, mut x1) = (a.0, b.0);
                    for (za, zb) in [(v - a.2, v - b.2), (a.3 - v, b.3 - v)] {
                        let cross = a.0 + wide * za / (za - zb);
                        match (za >= 0.0, zb >= 0.0) {
                            (true, true) => {}
                            (true, false) => x1 = x1.min(cross),
                            (false, true) => x0 = x0.max(cross),
                            (false, false) => x1 = x0,
                        }
                    }
                    if x1 - x0 > 1.0 {
                        line(&x, Point2::new(x0, v), Point2::new(x1, v), &mut prims);
                    }
                }
            } else if a.3 - a.2 < 100.0 && a.2.abs() < 1.0 {
                // skirting
                let x = of("A-WALL-PRJ");
                let (p, q) = (Point2::new(a.0, a.3), Point2::new(b.0, b.3));
                line(&x, p, q, &mut prims);
            }
        }
    }
    for x in &seen {
        for k in 0..x.ring.len() {
            line(x, x.ring[k], x.ring[(k + 1) % x.ring.len()], &mut prims);
        }
    }
    let mut frame = vec![Point2::new(0.0, 0.0), Point2::new(l, 0.0)];
    frame.extend(head.iter().rev());
    prims.push(Prim {
        layer: "A-WALL",
        id: Some(room.id().to_string()),
        shape: Shape::Polygon(frame),
    });
    things.sort_by(|a, b| a.x.0.total_cmp(&b.x.0).then(a.z.0.total_cmp(&b.z.0)));
    Some(Wall {
        things,
        points: Vec::new(),
        side,
        prims,
        top,
        ends: [head[0].y, head[head.len() - 1].y],
        stands,
        holes,
        deep,
    })
}

/// The frame, the leaves and the panes of a door, a window or a glass wall.
fn panes(side: &Side, floor: Mm, it: &Item, layer: &'static str, seen: &mut Vec<Seen>) {
    for part in &it.parts {
        for s in &part.solids {
            let (x, y) = side.spans(&s.profile);
            // not what is seen edge-on
            if x.1 - x.0 > 15.0 && s.z1 - s.z0 > 15.0 {
                seen.push(Seen {
                    ring: boxed(x, (s.z0 - floor, s.z1 - floor)),
                    front: y.1.min(0.0),
                    solid: false,
                    layer,
                    id: Some(it.id.to_string()),
                });
            }
        }
        for r in &part.rakes {
            let ring = r.edges().into_iter().flat_map(|(a, b)| {
                let at = |q, z: Mm| Point2::new(side.local(q).0, z - floor);
                [at(a, r.z0), at(b, r.z1)]
            });
            seen.push(Seen {
                ring: crate::section::hull(ring.collect()),
                front: 0.0,
                solid: false,
                layer,
                id: Some(it.id.to_string()),
            });
        }
    }
}

/// What of a line is seen: in the window, and not behind something nearer.
fn open(a: Point2, b: Point2, front: Mm, all: &[Seen], window: &[Mm; 4]) -> Vec<(Point2, Point2)> {
    // the edges of the window belong to it
    let wide = [
        window[0] - 0.01,
        window[1] - 0.01,
        window[2] + 0.01,
        window[3] + 0.01,
    ];
    let Some(t) = within(a, b, &wide) else {
        return Vec::new();
    };
    let long = len(sub(b, a));
    let mut parts = vec![t];
    for x in all.iter().filter(|x| x.solid && x.front > front + 0.5) {
        let (c, d) = (x.ring[0], x.ring[2]);
        let Some(h) = within(a, b, &[c.x, c.y, d.x, d.y]) else {
            continue;
        };
        parts = parts
            .into_iter()
            .flat_map(|(s, t)| [(s, t.min(h.0)), (s.max(h.1), t)])
            .filter(|(s, t)| (t - s) * long > 1.0)
            .collect();
    }
    let parts = parts.into_iter().filter(|(s, t)| (t - s) * long > 1.0);
    parts.map(|(s, t)| (at(a, b, s), at(a, b, t))).collect()
}
