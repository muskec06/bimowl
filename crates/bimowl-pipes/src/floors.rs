// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Loops of warm floors (`finish living floor oak warm 150`) from the `manifold` of their home. The floor of a
//! room is cut into squares of twice the space between pipes; a tree joins the squares of a loop and the pipe
//! runs once round that tree, so that it covers all of them, never crosses itself and comes back beside where
//! it began. The way from the manifold is that of other pipes: along the walls and through the doors. W0621.

use crate::way::{Floor, outline};
use crate::{COOLS, Line, Medium, OnLevel, Part, SIZES, Source, foot, press};
use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, ElementId, Kind, Mm, Point2, Project};
use bimowl_geom::{Geometry, furniture, poly};
use bimowl_homes::{HOUSE, home_of, homes};
use std::collections::{BTreeMap, BTreeSet};

/// Metres of a loop at most, with its way from the manifold and back.
pub const LONGEST: f64 = 100.0;
/// W/m² the way to a manifold is sized for: what floors of a house of today have to give on a cold day.
pub const GIVES: f64 = 50.0;
/// K the water of a loop loses on its way.
pub const FALLS: f64 = 5.0;
/// Shapes that stand for good, with nothing warm under them.
pub const COVERS: [&str; 11] = [
    "kitchen",
    "corner-kitchen",
    "wardrobe",
    "open-wardrobe",
    "bath",
    "shower",
    "tank",
    "panel",
    "washer",
    "boiler",
    "air-unit",
];
/// Squares keep off walls by this, so there is room for ways along them.
const OFF: Mm = 50.0;
/// Points of a square on each side that are looked at.
const LOOKS: i32 = 6;
/// Metres of a loop under its room at least, and how often shorter ones are tried.
const SHORTEST: f64 = 30.0;
const TRIES: usize = 5;
/// Fewer squares than this are no loop.
const FEW: usize = 4;

/// One loop, from beside its start all the way round.
#[derive(Debug, Clone, PartialEq)]
pub struct Loop {
    /// The room and the manifold, as places in `Project::elements`.
    pub room: usize,
    pub manifold: usize,
    /// mm between its pipes.
    pub every: Mm,
    pub line: Vec<Point2>,
    /// From the manifold to where it starts; `None` where no way leads there.
    pub lead: Option<Mm>,
}

impl Loop {
    /// Metres of pipe with the way there and back.
    pub fn metres(&self) -> f64 {
        (long(&self.line) + 2.0 * self.lead.unwrap_or(0.0)) / 1000.0
    }
}

impl Loop {
    /// m² it lies under.
    pub fn area(&self) -> f64 {
        long(&self.line) / 1000.0 * self.every / 1000.0
    }

    /// kg/s that bring [`GIVES`] to the floor over it and come back [`FALLS`] cooler.
    pub fn flow(&self) -> f64 {
        press::flow(self.area() * GIVES) * COOLS / FALLS
    }

    /// Pa it takes with its way, bends and valve.
    pub fn asks(&self) -> f64 {
        let (outside, wall) = SIZES[0];
        let water = (press::DENSITY, press::VISCOSITY);
        let one = press::friction((outside - 2.0 * wall) / 1000.0, self.flow(), water);
        one * self.metres() * (1.0 + press::BENDS) + press::VALVE
    }
}

/// All loops, and the ways to them by manifold.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Floors {
    pub loops: Vec<Loop>,
    pub ways: Vec<(usize, OnLevel)>,
    /// Rooms with a warm floor and no manifold in their home on their level.
    pub without: Vec<usize>,
}

fn long(v: &[Point2]) -> Mm {
    v.windows(2)
        .map(|w| (w[1].x - w[0].x).hypotenuse(w[1].y - w[0].y))
        .sum()
}

/// Whether some room has a warm floor.
pub(crate) fn any(p: &Project) -> bool {
    p.elements
        .iter()
        .any(|e| p.worn(e).is_some_and(|f| f.warm.is_some()))
}

/// The home of a room, as its first level and its name; the rest of a building is one.
fn home(all: &[bimowl_homes::Home], p: &Project, room: usize) -> Option<usize> {
    let e = &p.elements[room];
    let ElementData::Space(s) = &e.data else {
        return None;
    };
    let of = home_of(&e.name, &s.usage).unwrap_or(HOUSE);
    all.iter()
        .position(|h| h.name == of && h.levels.contains(&e.level))
}

/// Which manifold each warm room hangs on: the nearest of its home on its level.
fn hangs(p: &Project, g: &Geometry) -> (BTreeMap<usize, Vec<usize>>, Vec<usize>) {
    let mut of: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut without = Vec::new();
    if !any(p) {
        return (of, without);
    }
    let all = homes(p, g);
    let is = |i: usize| {
        let t = p.elements[i].type_name().and_then(|n| p.types.piece(n));
        t.is_some_and(|t| t.shape == "manifold")
    };
    let stand: Vec<(usize, Point2, usize)> = furniture::frames(p, &g.items)
        .into_iter()
        .filter(|(i, _)| is(*i))
        .filter_map(|(i, f)| {
            let e = &p.elements[i];
            let ElementData::Piece(x) = &e.data else {
                return None;
            };
            let mut on = p.numbered_on(&e.level);
            let room = on.find(|(_, r)| r.kind() == Kind::Space && r.name == x.room)?;
            Some((i, foot(&f.ok()?, true), room.0))
        })
        .collect();
    for (room, e) in p.elements.iter().enumerate() {
        if !p.worn(e).is_some_and(|f| f.warm.is_some()) {
            continue;
        }
        let Some(s) = g.items[room].solids.first() else {
            continue;
        };
        let (lo, hi) = around(&outline(&s.profile));
        let mine = home(&all, p, room);
        let far = |q: Point2| {
            let off = |v: Mm, a: Mm, b: Mm| (a - v).max(v - b).max(0.0);
            off(q.x, lo.x, hi.x) + off(q.y, lo.y, hi.y)
        };
        let near = stand
            .iter()
            .filter(|m| p.elements[m.0].level == e.level && home(&all, p, m.2) == mine)
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        match near {
            Some(m) => of.entry(m.0).or_default().push(room),
            None => without.push(room),
        }
    }
    (of, without)
}

/// W a manifold takes from the boiler: [`GIVES`] for each m² of its rooms.
pub(crate) fn watts(p: &Project, g: &Geometry) -> BTreeMap<usize, f64> {
    let area = |i: &usize| {
        let s = g.items[*i].solids.first();
        s.map_or(0.0, |s| s.profile.area()) / 1e6
    };
    let (of, _) = hangs(p, g);
    of.into_iter()
        .map(|(m, rooms)| (m, rooms.iter().map(area).sum::<f64>() * GIVES))
        .collect()
}

fn around(ring: &[Point2]) -> (Point2, Point2) {
    let of = |f: fn(&Point2) -> Mm| {
        let v = || ring.iter().map(f);
        (v().fold(Mm::MAX, Mm::min), v().fold(Mm::MIN, Mm::max))
    };
    let (x, y) = (of(|q| q.x), of(|q| q.y));
    (Point2::new(x.0, y.0), Point2::new(x.1, y.1))
}

type Cell = (i32, i32);

/// The squares of a room in axes along its longest wall.
struct Squares {
    /// Where the first one begins, and the way of a row.
    at: Point2,
    along: Point2,
    side: Mm,
    all: BTreeSet<Cell>,
}

impl Squares {
    /// A point by squares along and across.
    fn point(&self, u: f64, v: f64) -> Point2 {
        let (u, v) = (u * self.side, v * self.side);
        let d = self.along;
        Point2::new(self.at.x + d.x * u - d.y * v, self.at.y + d.y * u + d.x * v)
    }
}

fn squares(p: &Project, g: &Geometry, room: usize, every: Mm) -> Option<Squares> {
    let ring = outline(&g.items[room].solids.first()?.profile);
    let edges = || (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()]));
    let far = |e: &(Point2, Point2)| (e.1.x - e.0.x).hypotenuse(e.1.y - e.0.y);
    // a round room has no wall to go along
    let e = match ring.len() > 12 {
        true => (Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)),
        false => edges().max_by(|a, b| far(a).total_cmp(&far(b)))?,
    };
    let l = far(&e).max(1e-9);
    let along = Point2::new((e.1.x - e.0.x) / l, (e.1.y - e.0.y) / l);
    let turned: Vec<Point2> = ring
        .iter()
        .map(|q| Point2::new(q.x * along.x + q.y * along.y, q.y * along.x - q.x * along.y))
        .collect();
    let (lo, hi) = around(&turned);
    // walls, columns, holes and what stands for good
    let mut shut: Vec<Vec<Point2>> = Vec::new();
    for (i, e) in p.numbered_on(&p.elements[room].level) {
        let own = matches!(
            &e.data,
            ElementData::Wall(_)
                | ElementData::Column(_)
                | ElementData::Opening(_)
                | ElementData::Stair(_)
        );
        if own {
            shut.extend(g.items[i].solids.iter().map(|s| outline(&s.profile)));
        }
    }
    let stands = |i: &usize| {
        let t = p.elements[*i].type_name().and_then(|n| p.types.piece(n));
        t.is_some_and(|t| COVERS.contains(&t.shape))
    };
    for i in p.pieces_in(room).filter(stands) {
        shut.extend(g.items[i].solids.iter().map(|s| outline(&s.profile)));
    }
    let (rlo, rhi) = around(&ring);
    let shut: Vec<_> = shut
        .into_iter()
        .map(|r| (around(&r), r))
        .filter(|((a, b), _)| a.x < rhi.x && b.x > rlo.x && a.y < rhi.y && b.y > rlo.y)
        .collect();
    let free = |q: Point2| {
        poly::inside(q, &ring)
            && !shut.iter().any(|((a, b), r)| {
                q.x >= a.x && q.x <= b.x && q.y >= a.y && q.y <= b.y && poly::inside(q, r)
            })
    };
    let side = 2.0 * every;
    // the middle of the rows is that of the free floor, not of the walls round it
    let mut best: Option<Squares> = None;
    for (du, dv) in [(0.0, 0.0), (0.5, 0.0), (0.0, 0.5), (0.5, 0.5)] {
        let many = |a: Mm, b: Mm| ((b - a) / side).floor().max(0.0);
        let (n, m) = (many(lo.x, hi.x) as i32, many(lo.y, hi.y) as i32);
        let u = f64::midpoint(lo.x, hi.x) - f64::from(n) * side / 2.0 + du * side;
        let v = f64::midpoint(lo.y, hi.y) - f64::from(m) * side / 2.0 + dv * side;
        let mut s = Squares {
            at: Point2::new(along.x * u - along.y * v, along.y * u + along.x * v),
            along,
            side,
            all: BTreeSet::new(),
        };
        let more = OFF / side;
        for i in -1..=n {
            for j in -1..=m {
                let look =
                    |k: i32| -more + f64::from(k) / f64::from(LOOKS - 1) * (1.0 + 2.0 * more);
                let whole = (0..LOOKS).all(|a| {
                    (0..LOOKS)
                        .all(|b| free(s.point(f64::from(i) + look(a), f64::from(j) + look(b))))
                });
                if whole {
                    s.all.insert((i, j));
                }
            }
        }
        if best.as_ref().is_none_or(|b| b.all.len() < s.all.len()) {
            best = Some(s);
        }
    }
    best
}

const SIDES: [Cell; 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// Squares that hang together.
fn together(all: &BTreeSet<Cell>) -> Vec<BTreeSet<Cell>> {
    let mut left = all.clone();
    let mut out = Vec::new();
    while let Some(first) = left.pop_first() {
        let mut one = BTreeSet::from([first]);
        let mut next = vec![first];
        while let Some(c) = next.pop() {
            for d in SIDES {
                let n = (c.0 + d.0, c.1 + d.1);
                if left.remove(&n) {
                    one.insert(n);
                    next.push(n);
                }
            }
        }
        out.push(one);
    }
    out
}

/// Cuts squares into loops of `most` at most, across the room, all about as long.
fn share(all: &BTreeSet<Cell>, most: usize) -> Vec<BTreeSet<Cell>> {
    let mut out = Vec::new();
    for part in together(all) {
        let many = part.len().div_ceil(most.max(1));
        let each = part.len().div_ceil(many.max(1));
        let mut now = BTreeSet::new();
        let mut cut = Vec::new();
        let mut rows: BTreeMap<i32, Vec<Cell>> = BTreeMap::new();
        for c in &part {
            rows.entry(c.0).or_default().push(*c);
        }
        for row in rows.into_values() {
            // whole rows if they fit, so that loops lie beside each other
            if !now.is_empty() && (now.len() + row.len() > most || now.len() + row.len() / 2 > each)
            {
                cut.push(std::mem::take(&mut now));
            }
            for c in row {
                if now.len() >= most {
                    cut.push(std::mem::take(&mut now));
                }
                now.insert(c);
            }
        }
        cut.push(now);
        // what a cut has taken apart
        out.extend(cut.iter().flat_map(together));
    }
    out.retain(|x| x.len() >= FEW);
    out
}

/// The line round a tree that joins the squares, by quarters of squares; closed, its corners only.
fn round(all: &BTreeSet<Cell>) -> Vec<Cell> {
    // rows the longer way, joined at one side
    let wide = |f: fn(&Cell) -> i32| {
        let v = || all.iter().map(f);
        v().max().unwrap_or(0) - v().min().unwrap_or(0)
    };
    let rows = usize::from(wide(|c| c.0) < wide(|c| c.1));
    let mut joins: Vec<(bool, i32, Cell, usize)> = Vec::new();
    for c in all {
        for k in [0, 1] {
            let d = SIDES[k];
            if all.contains(&(c.0 + d.0, c.1 + d.1)) {
                let far = if rows == 0 { c.0 } else { c.1 };
                joins.push((k != rows, far, *c, k));
            }
        }
    }
    joins.sort_unstable();
    let mut group: BTreeMap<Cell, Cell> = all.iter().map(|c| (*c, *c)).collect();
    fn root(group: &BTreeMap<Cell, Cell>, mut c: Cell) -> Cell {
        while group[&c] != c {
            c = group[&c];
        }
        c
    }
    let mut tree: BTreeSet<(Cell, Cell)> = BTreeSet::new();
    for (_, _, c, k) in joins {
        let n = (c.0 + SIDES[k].0, c.1 + SIDES[k].1);
        let (a, b) = (root(&group, c), root(&group, n));
        if a != b {
            group.insert(a, b);
            tree.insert((c, n));
            tree.insert((n, c));
        }
    }
    let Some(first) = all.first() else {
        return Vec::new();
    };
    // from quarter to quarter with the tree at the left hand
    let start = (first.0 * 2, first.1 * 2);
    let of = |q: Cell| (q.0.div_euclid(2), q.1.div_euclid(2));
    let open = |a: Cell, b: Cell| {
        let (x, y) = (of(a), of(b));
        if x != y {
            return tree.contains(&(x, y));
        }
        // within a square the pipe does not cross where the tree goes out
        let d = (b.0 - a.0, b.1 - a.1);
        let side = match d.0 == 0 {
            true => (if a.0.rem_euclid(2) == 0 { -1 } else { 1 }, 0),
            false => (0, if a.1.rem_euclid(2) == 0 { -1 } else { 1 }),
        };
        !tree.contains(&(x, (x.0 + side.0, x.1 + side.1)))
    };
    let mut line = vec![start];
    let (mut at, mut from) = (start, None);
    loop {
        let next = SIDES
            .iter()
            .map(|d| (at.0 + d.0, at.1 + d.1))
            .find(|n| Some(*n) != from && open(at, *n));
        let Some(n) = next.filter(|n| *n != start) else {
            break;
        };
        line.push(n);
        from = Some(at);
        at = n;
    }
    line
}

/// Turns a closed line so that it begins at `at`, and leaves out what lies on a straight.
fn from(line: &[Point2], at: usize) -> Vec<Point2> {
    let n = line.len();
    let all: Vec<Point2> = (0..n).map(|k| line[(at + k) % n]).collect();
    let mut out: Vec<Point2> = Vec::new();
    for q in all {
        if let [.., a, b] = out[..] {
            let turn = (b.x - a.x) * (q.y - b.y) - (b.y - a.y) * (q.x - b.x);
            if turn.abs() < 1.0 {
                out.pop();
            }
        }
        out.push(q);
    }
    out
}

fn beside(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

/// The loops of one manifold under its rooms, and the ways to them.
fn lay(
    p: &Project,
    g: &Geometry,
    (manifold, root): (usize, Point2),
    under: &[(usize, Mm, Squares, f64)],
) -> (OnLevel, Vec<Loop>) {
    let mut own: Vec<Loop> = Vec::new();
    for (room, every, s, leaves) in under {
        let most = (leaves * 1000.0 / (4.0 * every)) as usize;
        for cells in share(&s.all, most) {
            let half = |v: i32| f64::from(v) / 2.0 + 0.25;
            let line = round(&cells).into_iter();
            let line: Vec<Point2> = line.map(|c| s.point(half(c.0), half(c.1))).collect();
            let far = |k: &usize| beside(root, line[*k]);
            let start = (0..line.len()).min_by(|a, b| far(a).total_cmp(&far(b)));
            own.push(Loop {
                room: *room,
                manifold,
                every: *every,
                line: from(&line, start.unwrap_or(0)),
                lead: None,
            });
        }
    }
    let to = own.iter().enumerate();
    let to: Vec<_> = to.map(|(k, l)| (k, l.line[0], 1.0)).collect();
    let level = &p.elements[manifold].level;
    let mut floor = Floor::of(p, g, level, root, &to, Medium::Heating, &[]);
    let (on, fed, _) = floor.lay(root, &to);
    for (k, far) in fed {
        own[k].lead = Some(far);
    }
    (on, own)
}

/// Every loop that has a manifold, with the ways to them.
pub fn floors(p: &Project, g: &Geometry) -> Floors {
    let (of, without) = hangs(p, g);
    let mut out = Floors {
        without,
        ..Floors::default()
    };
    if of.is_empty() {
        return out;
    }
    let frames: BTreeMap<usize, Point2> = furniture::frames(p, &g.items)
        .into_iter()
        .filter(|(i, _)| of.contains_key(i))
        .filter_map(|(i, f)| Some((i, foot(&f.ok()?, true))))
        .collect();
    for (manifold, rooms) in of {
        let root = frames[&manifold];
        // each room with its squares, and metres of a loop under it: what the way there and back leaves
        let mut under: Vec<(usize, Mm, Squares, f64)> = Vec::new();
        for room in rooms {
            let every = p.worn(&p.elements[room]).and_then(|f| f.warm);
            let Some((every, s)) = every.and_then(|e| Some((e, squares(p, g, room, e)?))) else {
                continue;
            };
            let middle = |c: &Cell| s.point(f64::from(c.0) + 0.5, f64::from(c.1) + 0.5);
            let way = s.all.iter().map(|c| beside(root, middle(c)) / 1000.0);
            let leaves = LONGEST - 2.0 * way.fold(f64::MAX, f64::min) - 4.0;
            under.push((room, every, s, leaves.max(SHORTEST)));
        }
        let (mut on, mut own) = lay(p, g, (manifold, root), &under);
        for _ in 0..TRIES {
            // the way through the doors is longer than it looked
            let mut again = false;
            for (room, _, _, leaves) in &mut under {
                let its = own.iter().filter(|l| l.room == *room);
                let over = its.map(Loop::metres).fold(0.0, f64::max) - LONGEST;
                if over > 0.0 && *leaves > SHORTEST {
                    *leaves = (*leaves - over - 1.0).max(SHORTEST);
                    again = true;
                }
            }
            if !again {
                break;
            }
            (on, own) = lay(p, g, (manifold, root), &under);
        }
        out.ways.push((manifold, on));
        out.loops.extend(own);
    }
    out
}

/// The loops as parts one can order, with their ways: one for each room, named after it.
pub fn parts(p: &Project, f: &Floors) -> Vec<Part> {
    let (outside, wall) = SIZES[0];
    let z = -crate::parts::COVER - outside / 2.0;
    let mut out: Vec<Part> = Vec::new();
    for l in &f.loops {
        let room = &p.elements[l.room];
        let id = ElementId::new(&room.level, Kind::Pipe, &format!("{}.floor", room.name));
        let lines = l
            .line
            .windows(2)
            .map(|w| -> Line { [(w[0], z), (w[1], z)] });
        match out.iter_mut().find(|x| x.id == id) {
            Some(x) => {
                x.lines.extend(lines);
                x.length += l.metres() * 1000.0;
            }
            None => out.push(Part {
                id,
                level: room.level.clone(),
                medium: Medium::Heating,
                source: Source::Piece(l.manifold),
                type_name: format!("floor-{outside}x{wall}"),
                diameter: outside,
                back: false,
                new: false,
                lines: lines.collect(),
                length: l.metres() * 1000.0,
            }),
        }
    }
    // flow and return of the ways lie with the first room they lead to; each loop has its own there
    for (manifold, on) in &f.ways {
        for b in &on.branches {
            let Some(l) = f.loops.iter().filter(|l| l.manifold == *manifold).nth(b.to) else {
                continue;
            };
            let room = &p.elements[l.room];
            let id = ElementId::new(&room.level, Kind::Pipe, &format!("{}.floor", room.name));
            let Some(x) = out.iter_mut().find(|x| x.id == id) else {
                continue;
            };
            for back in [false, true] {
                let line = b.line(back);
                x.lines
                    .extend(line.windows(2).map(|w| -> Line { [(w[0], z), (w[1], z)] }));
            }
        }
    }
    out
}

/// W0621: a room with a warm floor and no manifold in its home on its level, once some home has one.
pub(crate) fn warnings(
    p: &Project,
    g: &Geometry,
    origins: &[(String, u32, u32)],
) -> Vec<Diagnostic> {
    let (of, without) = hangs(p, g);
    if of.is_empty() {
        return Vec::new();
    }
    let each = without.into_iter().map(|room| {
        let (file, line, col) = origins.get(room).cloned().unwrap_or_default();
        let e = &p.elements[room];
        let msg = format!(
            "{} has a warm floor and no manifold in its home on {}: no loop is laid",
            e.name, e.level
        );
        Diagnostic::warning(file, line, col, "W0621", msg)
            .with_hint("furnish <hall or laundry>: manifold on north".to_string())
    });
    each.collect()
}
