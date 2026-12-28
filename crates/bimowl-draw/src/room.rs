// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A room by its walls: its plan and what one sees of each wall from inside, at 1:20 or 1:25 (D-192).
//!
//! A view shows the wall between the corners of the room, from the floor to the ceiling: its doors,
//! windows and holes, the joints of its tiles, and what stands at it. The far half of the room is
//! not in it, nor is a table in the middle: only what is within [`BESIDE`] of the wall.

use crate::labels::{inside, settle_dims};
use crate::lists::{self, Room};
use crate::{Drawing, Paper, Prim, Shape, TEXT, circle_points, len, plan_on, r1, say, sub};
use bimowl_core::math::Exact;
use bimowl_core::model::{Element, ElementData, Kind, Mm, OpeningHost, Point2, Project};
use bimowl_geom::furniture::clear;
use bimowl_geom::{Geometry, Item, Part, Profile, finishes};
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
/// Scales tried in order.
const SCALES: [f64; 5] = [20.0, 25.0, 50.0, 100.0, 200.0];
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
        let Some(v) = View::of(p, g, i, (fact.height * 1000.0, coats), &plans[level]) else {
            continue;
        };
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
    let Some(v) = View::of(p, g, i, (height, &[]), &Drawing::default()) else {
        return (Vec::new(), Vec::new());
    };
    let walls = v.walls.into_iter().enumerate().map(|(k, w)| Told {
        letter: letter(k),
        look: w.side.look(),
        long: w.side.l,
        high: w.top,
        things: w.things,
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
#[derive(Clone, Copy)]
struct Side {
    a: Point2,
    b: Point2,
    l: Mm,
}

impl Side {
    fn along(&self) -> Point2 {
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
        let (u, n, d) = (self.along(), self.look(), sub(q, self.a));
        (self.l - (d.x * u.x + d.y * u.y), -(d.x * n.x + d.y * n.y))
    }
    /// From where to where a profile goes along it, and in front of it.
    fn spans(&self, q: &Profile) -> Spans {
        let ring = match q {
            Profile::Polygon { outer, .. } => outer.clone(),
            Profile::Circle { center, radius } => circle_points(*center, *radius),
        };
        let mut out = ((Mm::MAX, Mm::MIN), (Mm::MAX, Mm::MIN));
        for (x, y) in ring.iter().map(|q| self.local(*q)) {
            out.0 = (out.0.0.min(x), out.0.1.max(x));
            out.1 = (out.1.0.min(y), out.1.1.max(y));
        }
        out
    }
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
    /// Stops of its holes and of what stands at it, along it.
    across: [Vec<Mm>; 2],
    /// … and upwards.
    up: [Vec<Mm>; 2],
    /// Doors, windows, holes and what stands at it, from left to right.
    things: Vec<Thing>,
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
    pub long: Mm,
    pub high: Mm,
    pub things: Vec<Thing>,
}

/// A room as it is drawn, whatever the paper.
struct View {
    ring: Vec<Point2>,
    plan: Vec<Prim>,
    walls: Vec<Wall>,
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
        let mut sides: Vec<Side> = (0..ring.len())
            .map(|k| {
                let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                let l = len(sub(b, a));
                Side { a, b, l }
            })
            .collect();
        // a piece of a round wall is no wall: as long as the next one and nearly in line with it
        let round = |a: &Side, b: &Side| {
            let bend =
                (crate::deg(a.look()) - crate::deg(b.look()) + 180.0).rem_euclid(360.0) - 180.0;
            bend.abs() > 0.5 && bend.abs() < 31.0 && (a.l - b.l).abs() < 0.05 * a.l
        };
        let n = sides.len();
        let straight: Vec<bool> = (0..n)
            .map(|k| {
                let (last, next) = (&sides[(k + n - 1) % n], &sides[(k + 1) % n]);
                !round(last, &sides[k]) && !round(&sides[k], next)
            })
            .collect();
        let mut keep = straight.into_iter();
        sides.retain(|s| keep.next().unwrap_or(true) && s.l >= SHORT);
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
        let plan = around(p, i, &ring, plan);
        Some(View { ring, plan, walls })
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
        let corners = self.ring.iter().map(|q| point(&sub(*q, low)));
        out + &corners.collect::<String>()
    }

    /// On the smallest paper up to `largest` that holds all of it at 1:20 or 1:25, else on several sheets.
    fn pages(&self, p: &Project, fact: &Room, same: &[usize], largest: &Paper) -> Vec<Drawing> {
        let papers = || {
            let all = Paper::ALL.into_iter();
            all.filter(|x| x.size.0 <= largest.size.0)
        };
        let draw = |n: f64, paper: Paper| -> Option<Vec<Drawing>> {
            let mut blocks = vec![self.plan(n), View::words(p, fact, same, n)];
            blocks.extend((0..self.walls.len()).map(|k| self.elevation(k, n)));
            let pages = packed(blocks, paper.room())?;
            let one = Paper {
                scale: Some(n),
                ..paper
            };
            let title = say::say(
                &p.language,
                "{0} walls of {1}",
                &[&p.name, &called(p, same[0])],
            );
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
            Some(pages.into_iter().map(sheet).collect())
        };
        for paper in papers() {
            for n in &SCALES[..2] {
                if let Some(d) = draw(*n, paper).filter(|d| d.len() == 1) {
                    return d;
                }
            }
        }
        let last = papers().next_back().unwrap_or_default();
        let some = SCALES[1..].iter().find_map(|n| draw(*n, last));
        some.unwrap_or_default()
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
            low: Point2::new(-ROUND, -ROUND),
            high: Point2::new(high.x + ROUND, high.y + ROUND),
        };
        // square to the paper: its corners from left to right and from below; else each of its sides
        let square = (0..ring.len()).all(|k| {
            let v = sub(ring[(k + 1) % ring.len()], ring[k]);
            v.x.abs() < 1.0 || v.y.abs() < 1.0
        });
        if square {
            let xs = stops(ring.iter().map(|q| q.x).collect());
            let ys = stops(ring.iter().map(|q| q.y).collect());
            b.across(&xs, -ROUND, 0, n);
            b.up(&ys, -ROUND, 0, true, n);
            if xs.len() > 2 {
                b.across(&[0.0, high.x], -ROUND, 1, n);
            }
            if ys.len() > 2 {
                b.up(&[0.0, high.y], -ROUND, 1, true, n);
            }
        } else if self.walls.is_empty() {
            // round: how wide and how deep
            b.across(&[0.0, high.x], -ROUND, 0, n);
            b.up(&[0.0, high.y], -ROUND, 0, true, n);
        } else {
            for w in &self.walls {
                let off = -(ROUND + 4.0 * n);
                b.dim(sub(w.side.a, low), sub(w.side.b, low), off);
            }
            let more = Point2::new(ROW * n, ROW * n);
            b.low = sub(b.low, more);
            b.high = Point2::new(b.high.x + more.x, b.high.y + more.y);
        }
        for (k, (at, look)) in self.marks(&ring, low, n).into_iter().enumerate() {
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
        let mut lines = vec![
            called(p, same[0]),
            say::say(
                &p.language,
                "{0} m2, {1} m high",
                &[&number(fact.area), &number(fact.height)],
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
    fn marks(&self, ring: &[Point2], low: Point2, n: f64) -> Vec<(Point2, Point2)> {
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
            each.fold(Mm::MAX, f64::min)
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
            let (a, b) = (sub(w.side.a, low), sub(w.side.b, low));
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

    /// The view of one wall with its sizes.
    fn elevation(&self, k: usize, n: f64) -> Block {
        let w = &self.walls[k];
        let mut b = Block {
            scale: n,
            prims: w.prims.clone(),
            low: Point2::new(0.0, 0.0),
            high: Point2::new(w.side.l, w.top),
        };
        let mut row = 0;
        for x in &w.across {
            let all = stops([0.0, w.side.l].iter().chain(x).copied().collect());
            if all.len() > 2 {
                b.across(&all, 0.0, row, n);
                row += 1;
            }
        }
        b.across(&[0.0, w.side.l], 0.0, row, n);
        let all = |x: &[Mm]| stops([0.0, w.top].iter().chain(x).copied().collect());
        let holes = all(&w.up[0]);
        if holes.len() > 2 {
            b.up(&holes, 0.0, 0, true, n);
        }
        b.up(&[0.0, w.top], 0.0, usize::from(holes.len() > 2), true, n);
        let pieces = all(&w.up[1]);
        if pieces.len() > 2 {
            b.up(&pieces, w.side.l, 0, false, n);
        }
        let at = Point2::new(w.side.l / 2.0, b.low.y - (MARK + 2.0) * n);
        b.push("A-ANNO", Shape::Circle(at, MARK * n));
        b.push("A-ANNO", Shape::Text(at, TEXT, letter(k)));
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

/// Pictures in rows from the upper left corner, on as many sheets as they take; `None` if one is larger
/// than a sheet. The room is in mm on paper.
fn packed(blocks: Vec<Block>, (wide, high): (Mm, Mm)) -> Option<Vec<Vec<Prim>>> {
    let n = blocks.first().map(|b| b.scale)?;
    let (wide, high, gap) = (wide * n, high * n, GAP * n);
    let mut pages: Vec<Vec<Prim>> = vec![Vec::new()];
    let (mut x, mut y, mut tall) = (0.0, 0.0, 0.0);
    // the pictures of a row stand on one line
    let mut row: Vec<(Mm, Block)> = Vec::new();
    let put = |row: &mut Vec<(Mm, Block)>, y: Mm, tall: Mm, page: &mut Vec<Prim>| {
        for (x, b) in row.drain(..) {
            let by = Point2::new(x - b.low.x, y - tall - b.low.y);
            page.extend(b.prims.into_iter().map(|q| Prim {
                shape: moved(&q.shape, by),
                ..q
            }));
        }
    };
    for b in blocks {
        let (w, h) = (b.high.x - b.low.x, b.high.y - b.low.y);
        if w > wide || h > high {
            return None;
        }
        if x + w > wide {
            put(&mut row, y, tall, pages.last_mut()?);
            y -= tall + gap;
            (x, tall) = (0.0, 0.0);
        }
        if h.max(tall) - y > high {
            put(&mut row, y, tall, pages.last_mut()?);
            pages.push(Vec::new());
            (x, y, tall) = (0.0, 0.0, 0.0);
        }
        tall = h.max(tall);
        row.push((x, b));
        x += w + gap;
    }
    put(&mut row, y, tall, pages.last_mut()?);
    Some(pages)
}

/// The plan of the level round a room, its corner at the origin.
fn around(p: &Project, i: usize, ring: &[Point2], plan: &Drawing) -> Vec<Prim> {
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
    let window = [low.x - ROUND, low.y - ROUND, high.x + ROUND, high.y + ROUND];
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
        for shape in clipped(&x.shape, &window) {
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
    let on = || {
        let all = p.elements.iter().zip(&g.items);
        all.filter(|(e, _)| e.level == room.level)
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
        for v in &it.voids {
            let (x, _) = side.spans(&v.profile);
            let z = (v.z0 - floor, v.z1 - floor);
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
            let mut spans = bodies.map(|s| side.spans(&s.profile).0);
            hung.is_some_and(|h| walls.iter().any(|w| w.0 == h))
                && spans.any(|s| same(s.0, x.0) && same(s.1, x.1))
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
    if !sloped.is_empty() {
        head = (0..=60)
            .map(|k| {
                let x = l * f64::from(k) / 60.0;
                let q = at(side.b, side.a, x / l);
                let tops = sloped.iter().filter_map(|r| r.top(q));
                Point2::new(x, tops.fold(0.0, f64::max) - floor)
            })
            .collect();
        let flat = |v: &[Point2], k: usize| {
            let (a, b, c) = (v[k - 1], v[k], v[k + 1]);
            ((b.y - a.y) - (c.y - b.y)).abs() < 1.0
        };
        let keep = |k: &usize| *k == 0 || *k == 60 || !flat(&head, *k);
        head = (0..=60).filter(keep).map(|k| head[k]).collect();
    }
    let top = head.iter().map(|q| q.y).fold(0.0, f64::max);
    if top < 100.0 {
        return None;
    }
    // what stands at it
    let ring = clear(p, &g.items, &g.items[i]);
    let mut stands: Vec<((Mm, Mm), (Mm, Mm))> = Vec::new();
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
    let both = |v: &[Spans]| {
        let x = v.iter().flat_map(|v| [v.0.0, v.0.1]);
        let z = v.iter().flat_map(|v| [v.1.0, v.1.1]);
        let x = x.filter(|x| *x > 5.0 && *x < l - 5.0).collect();
        let z: Vec<Mm> = z.filter(|z| *z > 5.0 && *z < top - 5.0).collect();
        (x, z)
    };
    let (hx, hz) = both(&holes);
    let (px, pz) = both(&stands);
    let ends = [head[0].y, head[head.len() - 1].y];
    let hz = hz.into_iter().chain(ends.into_iter().filter(|z| *z > 5.0));
    things.sort_by(|a, b| a.x.0.total_cmp(&b.x.0).then(a.z.0.total_cmp(&b.z.0)));
    Some(Wall {
        things,
        side,
        prims,
        top,
        across: [px, hx],
        up: [hz.collect(), pz],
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
