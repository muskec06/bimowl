// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What lies between: which room is on either side of each wall, slab, door and window, and how many
//! m² lie between each pair. Fire, sound and heat ask the same question of a building.
//!
//! Walls are asked every few centimetres at the middle of each height at which rooms change, slabs cell
//! by cell between the corners of rooms. Areas of walls are net, as `qto` measures them; slabs count to
//! the edges of the rooms under and over them.

mod faces;
pub mod rules;
#[cfg(test)]
mod tests;

pub use faces::{Face, faces};

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project, Track};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile, outward};
use bimowl_homes::Home;
use bimowl_qto::{Measure, Takeoff};
use std::collections::{BTreeMap, BTreeSet};

/// Places along a wall are asked at this distance.
const STEP: Mm = 50.0;
/// So far off the face of a wall a room is looked for.
const OFF: Mm = 150.0;
/// Cells of floors are at most so large.
const CELL: Mm = 500.0;
/// A floor lies at most so far from the room under or over it.
const NEAR: Mm = 1000.0;
/// Less than this (m²) of a pair is a corner, not a wall between two rooms.
const LEAST: f64 = 0.05;

/// What is on one side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// A room, as a place in `Project::elements`.
    Room(usize),
    /// Inside the building, in no room.
    None,
    Earth,
    Out,
}

/// A part of an element with the same two things on its sides.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub element: usize,
    /// Of a wall left and right of its line, of a slab below and above; of a door or window as of its wall.
    pub sides: [Side; 2],
    /// m².
    pub area: f64,
    /// The wall of a door or window.
    pub host: Option<usize>,
}

impl Piece {
    pub fn room(&self, room: usize) -> bool {
        self.sides.contains(&Side::Room(room))
    }
}

struct Room<'a> {
    at: usize,
    ring: &'a [Point2],
    z0: Mm,
    z1: Mm,
    size: f64,
}

fn outer(q: &Profile) -> Option<&[Point2]> {
    match q {
        Profile::Polygon { outer, .. } => Some(outer),
        Profile::Circle { .. } => None,
    }
}

fn area(ring: &[Point2]) -> f64 {
    let next = ring.iter().cycle().skip(1);
    let twice: f64 = (ring.iter().zip(next).map(|(a, b)| a.x * b.y - b.x * a.y)).sum();
    twice.abs() / 2e6
}

fn rooms<'a>(p: &Project, g: &'a Geometry) -> Vec<Room<'a>> {
    let mut out = Vec::new();
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let ring = it.solids.first().and_then(|x| outer(&x.profile));
        let Some(ring) = ring.filter(|_| !s.massing) else {
            continue;
        };
        out.push(Room {
            at: i,
            ring,
            z0: it.solids.iter().map(|x| x.z0).fold(Mm::MAX, Mm::min),
            z1: it.top(),
            size: area(ring),
        });
    }
    out
}

/// The smallest of those rooms at a place, as a flat may be drawn with its rooms in it.
fn at<'a>(rooms: impl Iterator<Item = &'a Room<'a>>, q: Point2) -> Option<usize> {
    let there = rooms.filter(|r| inside(q, r.ring));
    let own = there.min_by(|a, b| a.size.total_cmp(&b.size));
    own.map(|r| r.at)
}

/// Every wall, slab, door and window in pieces, in the order of the model.
pub fn pieces(p: &Project, g: &Geometry, t: &Takeoff) -> Vec<Piece> {
    let rooms = rooms(p, g);
    let mut out = Vec::new();
    walls(p, g, t, &rooms, &mut out);
    slabs(p, g, &rooms, &mut out);
    out.sort_by_key(|x| x.element);
    out
}

/// Heights at which something begins or ends, between two others.
fn stretches(z0: Mm, z1: Mm, at: impl Iterator<Item = Mm>) -> Vec<(Mm, Mm)> {
    let mut v: Vec<Mm> = at.filter(|z| *z > z0 && *z < z1).collect();
    v.extend([z0, z1]);
    v.sort_by(f64::total_cmp);
    // a slab between two storeys is no stretch of its own
    let mut cuts = vec![z0];
    for z in v {
        if z - cuts[cuts.len() - 1] > 600.0 {
            cuts.push(z);
        }
    }
    match cuts.len() {
        1 => cuts.push(z1),
        n => cuts[n - 1] = z1,
    }
    cuts.windows(2).map(|w| (w[0], w[1])).collect()
}

/// A wall as it was walked along.
struct Standing {
    at: usize,
    line: Track,
    /// Places asked along it.
    n: usize,
    /// From one height to another: what is on both sides at each place.
    rows: Vec<(Mm, Mm, Vec<[Side; 2]>)>,
    /// Doors and windows in it: along the wall from and to, height from and to.
    holes: Vec<(usize, [Mm; 4])>,
    /// What is on both sides of each.
    beside: Vec<(usize, [Side; 2])>,
}

/// Walks along every wall and tells what is on both sides of it, place by place.
fn standing(p: &Project, g: &Geometry, rooms: &[Room], mut tell: impl FnMut(&Standing)) {
    // doors and windows by level and wall
    let mut holes: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        let wall = match &e.data {
            ElementData::Door(d) => &d.wall,
            ElementData::Window(w) if w.lies.is_none() => &w.wall,
            _ => continue,
        };
        let of = holes.entry((e.level.as_str(), wall.as_str())).or_default();
        of.push(i);
    }
    for (i, left) in outward(p, g).into_iter().enumerate() {
        let e = &p.elements[i];
        let ElementData::Wall(w) = &e.data else {
            continue;
        };
        let (Some(line), Some(ty)) = (p.wall_track(&w.path), p.types.wall.get(&w.wall_type)) else {
            continue;
        };
        let solids = &g.items[i].solids;
        let z0 = solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min);
        let z1 = solids.iter().map(|s| s.z1).fold(Mm::MIN, Mm::max);
        if solids.is_empty() || z1 <= z0 {
            continue;
        }
        let off = ty.thickness / 2.0 + OFF;
        let l = line.length();
        let middle = line.at(l / 2.0, 0.0).0;
        let reach = l / 2.0 + off + 1.0;
        // only rooms whose box comes near the wall
        let near: Vec<&Room> = rooms
            .iter()
            .filter(|r| {
                let far = |f: fn(&Point2) -> Mm, c: Mm| {
                    let v = r.ring.iter().map(f);
                    let (a, b) = v.fold((Mm::MAX, Mm::MIN), |m, x| (m.0.min(x), m.1.max(x)));
                    a > c + reach || b < c - reach
                };
                let high = r.z0 < z1 && r.z1 > z0;
                // the middle of an arc lies off its chord, yet no farther from its ends than its length
                high && !far(|q| q.x, middle.x) && !far(|q| q.y, middle.y)
            })
            .collect();
        let sides = |u: Mm, z: Mm| {
            let one = |by: Mm| {
                let q = line.at(u, by * off).0;
                let here = near.iter().copied().filter(|r| r.z0 < z && z < r.z1);
                if let Some(r) = at(here, q) {
                    return Side::Room(r);
                }
                match left {
                    Some(l) if l == (by > 0.0) => match p.earth_at(q) > z {
                        true => Side::Earth,
                        false => Side::Out,
                    },
                    _ => Side::None,
                }
            };
            [one(1.0), one(-1.0)]
        };
        let n = (l / STEP).ceil().max(1.0);
        let edges = near.iter().flat_map(|r| [r.z0, r.z1]);
        let row = |(a, b): (Mm, Mm)| {
            let one = |k| sides(l * (k as f64 + 0.5) / n, f64::midpoint(a, b));
            (a, b, (0..n as usize).map(one).collect())
        };
        let row = stretches(z0, z1, edges).into_iter().map(row).collect();
        let own = holes.get(&(e.level.as_str(), e.name.as_str()));
        let (mut inside, mut beside) = (Vec::new(), Vec::new());
        for h in own.into_iter().flatten() {
            let Some(s) = g.items[*h].solids.first() else {
                continue;
            };
            let Some(c) = outer(&s.profile).map(centre) else {
                continue;
            };
            let near = |k: &usize| {
                let q = line.at(l * (*k as f64 + 0.5) / n, 0.0).0;
                (q.x - c.x).hypotenuse(q.y - c.y)
            };
            let k = (0..n as usize).min_by(|a, b| near(a).total_cmp(&near(b)));
            let u = l * (k.unwrap_or(0) as f64 + 0.5) / n;
            let of = outer(&s.profile).into_iter().flatten().map(|q| {
                // along the wall as far as it is straight there
                let d = line.at(u, 0.0);
                u + (q.x - d.0.x) * d.1.x + (q.y - d.0.y) * d.1.y
            });
            let (u0, u1) = of.fold((Mm::MAX, Mm::MIN), |m, x| (m.0.min(x), m.1.max(x)));
            beside.push((*h, sides(u, f64::midpoint(s.z0, s.z1))));
            inside.push((*h, [u0, u1, s.z0, s.z1]));
        }
        tell(&Standing {
            at: i,
            line,
            n: n as usize,
            rows: row,
            holes: inside,
            beside,
        });
    }
}

fn walls(p: &Project, g: &Geometry, t: &Takeoff, rooms: &[Room], out: &mut Vec<Piece>) {
    let rows: BTreeMap<_, _> = t.rows.iter().map(|r| (r.id.clone(), r)).collect();
    standing(p, g, rooms, |w| {
        let e = &p.elements[w.at];
        let mut gross: BTreeMap<[Side; 2], f64> = BTreeMap::new();
        for (a, b, pairs) in &w.rows {
            for pair in pairs {
                *gross.entry(*pair).or_default() += (b - a) / w.n as f64;
            }
        }
        let mut cut: BTreeMap<[Side; 2], f64> = BTreeMap::new();
        for (h, pair) in &w.beside {
            let size = rows.get(&p.elements[*h].id());
            let size = size.and_then(|r| r.get(Measure::Area)).unwrap_or(0.0);
            *cut.entry(*pair).or_default() += size;
            out.push(Piece {
                element: *h,
                sides: *pair,
                area: size,
                host: Some(w.at),
            });
        }
        let net = rows.get(&e.id()).and_then(|r| r.get(Measure::NetSideArea));
        let net = net.unwrap_or(0.0);
        let whole: f64 = gross.values().sum();
        let holes: f64 = cut.values().sum();
        let share = |(pair, k): (&[Side; 2], &f64)| {
            let less = cut.get(pair).copied().unwrap_or(0.0);
            (*pair, ((net + holes) * k / whole - less).max(0.0))
        };
        let shares: Vec<([Side; 2], f64)> = gross.iter().map(share).collect();
        let kept = shares.iter().filter(|x| x.1 >= LEAST || shares.len() == 1);
        let kept: Vec<&([Side; 2], f64)> = kept.collect();
        let sum: f64 = kept.iter().map(|x| x.1).sum();
        for (pair, m2) in kept {
            out.push(Piece {
                element: w.at,
                sides: *pair,
                area: net * m2 / sum.max(1e-9),
                host: None,
            });
        }
    });
}

fn centre(v: &[Point2]) -> Point2 {
    let n = v.len().max(1) as f64;
    let sum = |f: fn(&Point2) -> f64| v.iter().map(f).sum::<f64>() / n;
    Point2::new(sum(|q| q.x), sum(|q| q.y))
}

/// All corners along one way, with more between them where they are far apart.
fn stops(mut v: Vec<Mm>) -> Vec<Mm> {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    let mut out = Vec::new();
    for w in v.windows(2) {
        let n = ((w[1] - w[0]) / CELL).ceil().max(1.0);
        out.extend((0..n as usize).map(|k| w[0] + (w[1] - w[0]) * k as f64 / n));
    }
    out.extend(v.last());
    out
}

struct Plate<'a> {
    at: usize,
    ring: &'a [Point2],
    holes: &'a [Vec<Point2>],
    z0: Mm,
    z1: Mm,
}

impl Plate<'_> {
    fn holds(&self, q: Point2) -> bool {
        inside(q, self.ring) && !self.holes.iter().any(|h| inside(q, h))
    }
}

/// A slab as it was looked at, cell by cell.
struct Laid {
    at: usize,
    z0: Mm,
    z1: Mm,
    /// Strips from west to east, in each the cells from south to north.
    strips: Vec<((Mm, Mm), Vec<Cell>)>,
}

/// What lies below and above, from there to there.
type Cell = ([Side; 2], Mm, Mm);

fn slabs(p: &Project, g: &Geometry, rooms: &[Room], out: &mut Vec<Piece>) {
    let mut sums: BTreeMap<(usize, [Side; 2]), f64> = BTreeMap::new();
    laid(p, g, rooms, |s| {
        for ((x0, x1), cells) in &s.strips {
            for (sides, y0, y1) in cells {
                *sums.entry((s.at, *sides)).or_default() += (x1 - x0) * (y1 - y0) / 1e6;
            }
        }
    });
    let some = sums.into_iter().filter(|x| x.1 >= LEAST);
    out.extend(some.map(|((element, sides), area)| Piece {
        element,
        sides,
        area,
        host: None,
    }));
}

fn laid(p: &Project, g: &Geometry, rooms: &[Room], mut tell: impl FnMut(&Laid)) {
    let mut all: Vec<Plate> = Vec::new();
    for (i, it) in g.items.iter().enumerate() {
        if !matches!(&p.elements[i].data, ElementData::Slab(_)) {
            continue;
        }
        let whole = it.pitched.as_ref().map(|r| &r.plan);
        let (z0, z1) = (
            it.solids.iter().map(|x| x.z0).fold(Mm::MAX, Mm::min),
            it.top(),
        );
        // a roof that falls is one plate, others are what they are made of
        let of: Vec<(&Profile, Mm, Mm)> = match whole {
            Some(q) => vec![(q, z0, z1)],
            None => it.solids.iter().map(|s| (&s.profile, s.z0, s.z1)).collect(),
        };
        for (q, z0, z1) in of {
            let Profile::Polygon { outer, holes } = q else {
                continue;
            };
            all.push(Plate {
                at: i,
                ring: outer,
                holes,
                z0,
                z1,
            });
        }
    }
    for s in &all {
        let mut strips = Vec::new();
        let below = |r: &&Room| r.z0 < s.z0 && r.z1 > s.z0 - NEAR && r.z1 < s.z1 + NEAR;
        let above = |r: &&Room| r.z1 > s.z1 && r.z0 < s.z1 + NEAR && r.z0 > s.z0 - NEAR;
        let under: Vec<&Room> = rooms.iter().filter(below).collect();
        let over: Vec<&Room> = rooms.iter().filter(above).collect();
        let rings = under.iter().chain(&over).map(|r| r.ring);
        let points = rings
            .chain([s.ring])
            .chain(s.holes.iter().map(Vec::as_slice));
        let points: Vec<Point2> = points.flatten().copied().collect();
        let span = |f: fn(&Point2) -> Mm| {
            let (a, b) = s
                .ring
                .iter()
                .map(f)
                .fold((Mm::MAX, Mm::MIN), |m, x| (m.0.min(x), m.1.max(x)));
            stops(
                points
                    .iter()
                    .map(f)
                    .filter(|v| *v >= a && *v <= b)
                    .collect(),
            )
        };
        let (xs, ys) = (span(|q| q.x), span(|q| q.y));
        // whether more of the building is there
        let more = |q: Point2, up: bool| {
            all.iter()
                .any(|o| o.at != s.at && o.holds(q) && if up { o.z0 > s.z1 } else { o.z1 < s.z0 })
        };
        for x in xs.windows(2) {
            let mid = f64::midpoint(x[0], x[1]);
            let on =
                |r: &&Room| r.ring.iter().any(|q| q.x <= mid) && r.ring.iter().any(|q| q.x >= mid);
            let under: Vec<&Room> = under.iter().copied().filter(on).collect();
            let over: Vec<&Room> = over.iter().copied().filter(on).collect();
            let mut cells: Vec<Cell> = Vec::new();
            for y in ys.windows(2) {
                let q = Point2::new(mid, f64::midpoint(y[0], y[1]));
                if !s.holds(q) {
                    continue;
                }
                let up = match at(over.iter().copied(), q) {
                    Some(r) => Side::Room(r),
                    None if more(q, true) => Side::None,
                    None => Side::Out,
                };
                let down = match at(under.iter().copied(), q) {
                    Some(r) => Side::Room(r),
                    None if p.earth_at(q) >= s.z0 - 300.0 => Side::Earth,
                    None if more(q, false) => Side::None,
                    None => Side::Out,
                };
                cells.push(([down, up], y[0], y[1]));
            }
            strips.push(((x[0], x[1]), cells));
        }
        tell(&Laid {
            at: s.at,
            z0: s.z0,
            z1: s.z1,
            strips,
        });
    }
}

/// What one says of a side: the use of the room, with its home where there are several.
pub struct Names {
    /// The home of each room that has one.
    homes: BTreeMap<usize, usize>,
    many: bool,
}

/// What is the same on both sides of a pair, or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tie {
    /// Within one home, or in a building without homes.
    One,
    /// Two homes.
    Homes,
    /// A home and what is not of it.
    Shared,
}

impl Names {
    pub fn of(p: &Project, g: &Geometry, homes: &[Home]) -> Names {
        let each = homes.iter().enumerate();
        let each = each.flat_map(|(k, h)| h.rooms.iter().chain(&h.open).map(move |r| (*r, k)));
        let mut own: BTreeMap<usize, usize> = each.collect();
        // `space flat within flat-1` drawn round the rooms of one home is of that home
        let all = rooms(p, g);
        let mut round: Vec<(usize, usize)> = Vec::new();
        for a in all.iter().filter(|a| !own.contains_key(&a.at)) {
            let level = &p.elements[a.at].level;
            let there = all.iter().filter(|b| {
                p.elements[b.at].level == *level
                    && b.size < a.size
                    && inside(centre(b.ring), a.ring)
            });
            let of: BTreeSet<Option<usize>> = there.map(|b| own.get(&b.at).copied()).collect();
            if let (1, Some(Some(home))) = (of.len(), of.first()) {
                round.push((a.at, *home));
            }
        }
        own.extend(round);
        Names {
            homes: own,
            many: homes.len() > 1,
        }
    }

    /// The home a room is of.
    pub fn home(&self, room: usize) -> Option<usize> {
        self.homes.get(&room).copied()
    }

    pub fn tie(&self, sides: [Side; 2]) -> Tie {
        let home = |s: Side| match s {
            Side::Room(r) => Some(self.homes.get(&r).copied()),
            _ => None,
        };
        match (home(sides[0]), home(sides[1])) {
            (Some(Some(a)), Some(Some(b))) if a != b => Tie::Homes,
            (Some(Some(_)), Some(None)) | (Some(None), Some(Some(_))) if self.many => Tie::Shared,
            _ => Tie::One,
        }
    }

    /// `living`, `a home`, `outside`.
    pub fn say(&self, p: &Project, side: Side, tie: Tie) -> String {
        match side {
            Side::Room(r) if tie != Tie::One && self.homes.contains_key(&r) => "home".into(),
            Side::Room(r) => match &p.elements[r].data {
                ElementData::Space(s) => s.usage.clone(),
                _ => String::new(),
            },
            Side::None => "no room".into(),
            Side::Earth => "earth".into(),
            Side::Out => "outside".into(),
        }
    }
}

/// What a sum is of: the two uses, kind and type.
type Key = ([String; 2], Kind, String);

/// m² of one kind and type between two uses.
#[derive(Debug, Clone, PartialEq)]
pub struct Sum {
    /// The two, by the alphabet for walls, doors and windows; below and above for slabs.
    pub between: [String; 2],
    pub kind: Kind,
    pub type_name: String,
    pub area: f64,
    pub elements: usize,
}

/// All pieces added up by what they lie between, the largest first within each pair.
pub fn sums(p: &Project, g: &Geometry, t: &Takeoff, pieces: &[Piece], homes: &[Home]) -> Vec<Sum> {
    let types: BTreeMap<_, _> = (t.rows.iter().map(|r| (r.id.clone(), &r.type_name))).collect();
    let names = Names::of(p, g, homes);
    let mut all: BTreeMap<Key, (f64, Vec<usize>)> = BTreeMap::new();
    for x in pieces {
        let e = &p.elements[x.element];
        let tie = names.tie(x.sides);
        let mut pair = x.sides.map(|s| names.say(p, s, tie));
        if e.kind() != Kind::Slab {
            pair.sort();
        }
        let ty = types.get(&e.id()).map_or(String::new(), |t| t.to_string());
        let sum = all.entry((pair, e.kind(), ty)).or_default();
        sum.0 += x.area;
        if !sum.1.contains(&x.element) {
            sum.1.push(x.element);
        }
    }
    let one = |((between, kind, type_name), (area, of)): (Key, (f64, Vec<usize>))| Sum {
        between,
        kind,
        type_name,
        area,
        elements: of.len(),
    };
    all.into_iter().map(one).collect()
}
