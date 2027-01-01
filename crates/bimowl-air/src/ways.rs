// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Ways of the air that goes out: from the ceiling of each room without enough window to its shaft, under
//! the ceiling over doors or through walls that are not of concrete, one duct where they meet; and up the shaft with
//! what all levels bring. Round ducts, sized by speed alone: a first estimate.

use crate::{AIR, Room, rooms};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Element, ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};
use bimowl_pipes::{Cables, OUT, Wired};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Round ducts as they are sold (mm).
pub const ROUND: [Mm; 12] = [
    100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0, 500.0, 630.0, 800.0, 1000.0, 1250.0,
];
/// Metres a second at most, where no `rule duct speed max` says so: bimowl's own, for quiet rooms.
pub const SPEED: f64 = 3.0;
/// No faster than this is proposed in a shaft (m/s): it would be loud.
const FAST: f64 = 8.0;
/// So far from the middle of a room its grille is, as the light is there.
const ASIDE: Mm = 400.0;
/// Half a grille and a hand more: a lamp is no nearer than that, and it is moved in such steps.
const GRILLE: Mm = 100.0;
/// A duct needs so much more than its size: to hang it, and the board under it (mm).
const ROOM: Mm = 50.0;
/// Rooms are looked for along a duct in steps no longer than this (mm).
const STEP: Mm = 100.0;
/// Two points nearer than this are one (mm).
const ONE: Mm = 1.0;

/// What a round duct is wide, in m².
fn area(d: Mm) -> f64 {
    d * d * std::f64::consts::PI / 4e6
}

/// A straight piece with what goes through it, towards the shaft.
#[derive(Debug, Clone, PartialEq)]
pub struct Leg {
    pub a: Point2,
    pub b: Point2,
    /// m³ an hour.
    pub flow: f64,
}

impl Leg {
    pub fn length(&self) -> Mm {
        (self.a.x - self.b.x).abs() + (self.a.y - self.b.y).abs()
    }
}

/// What ducts do with the air.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Sort {
    /// Out of rooms and over the roof.
    Extract,
    /// Into rooms, from a unit or from over the roof.
    Supply,
    /// Out of halls and rooms and back to the unit.
    Back,
}

impl Sort {
    pub const ALL: [Sort; 3] = [Sort::Extract, Sort::Supply, Sort::Back];

    /// `extract`, `supply`, `return`.
    pub fn word(self) -> &'static str {
        match self {
            Sort::Extract => "extract",
            Sort::Supply => "supply",
            Sort::Back => "return",
        }
    }
}

/// The ducts of one level to one shaft, or from it.
#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    pub shaft: usize,
    pub level: String,
    pub sort: Sort,
    pub legs: Vec<Leg>,
    /// The rooms it takes air from, and how far each is from the shaft; `None`: no way.
    pub from: Vec<(usize, Option<Mm>)>,
    /// m³ an hour of each of them.
    pub takes: Vec<f64>,
    /// Where the air leaves or enters each of them.
    grilles: Vec<Point2>,
    /// The unit on this level that has no way to the shaft.
    cut: Option<usize>,
}

impl Floor {
    /// Every room that has a way, with where the air leaves it.
    pub fn rooms(&self) -> impl Iterator<Item = (usize, Point2)> {
        let all = self.from.iter().zip(&self.grilles);
        all.filter(|x| x.0.1.is_some()).map(|x| (x.0.0, *x.1))
    }

    /// Where the air leaves the rooms that have a way.
    pub fn ends(&self) -> Vec<Point2> {
        self.rooms().map(|x| x.1).collect()
    }
}

/// What goes up or down in a shaft: from each level to the next one, or out.
#[derive(Debug, Clone, PartialEq)]
pub struct Stack {
    pub shaft: usize,
    pub sort: Sort,
    /// m³ an hour of all levels.
    pub total: f64,
    /// The unit that brings it, as a place in `Project::elements`; without one air goes over the roof.
    pub unit: Option<usize>,
    /// Where in the shaft it stands.
    pub at: Point2,
    /// The narrow side of the shaft (mm).
    pub narrow: Mm,
    /// Level, how high to the next (mm), and m³ an hour there.
    pub up: Vec<(String, Mm, f64)>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ways {
    pub floors: Vec<Floor>,
    pub stacks: Vec<Stack>,
    /// m/s that sizes keep to.
    pub speed: f64,
}

impl Ways {
    /// The least round duct for a flow; `None`: larger than all of them.
    pub fn size(&self, flow: f64) -> Option<Mm> {
        ROUND
            .iter()
            .find(|d| flow / 3600.0 / area(**d) <= self.speed + 1e-9)
            .copied()
    }

    /// The same, the largest for what is more.
    fn wide(&self, flow: f64) -> Mm {
        self.size(flow).unwrap_or(ROUND[ROUND.len() - 1])
    }
}

/// Between ducts side by side (mm), and from the middle of a door to where one stands before it.
const GAP: Mm = 50.0;
const THROUGH: Mm = 500.0;

/// A way that air is asked to go: the room, how much, the shaft and the place of the level.
struct Ask {
    room: usize,
    flow: f64,
    shaft: usize,
    level: usize,
}

/// The rooms with a `rule room extract` that have no window and no duct of their own.
fn taken(p: &Project, g: &Geometry) -> Vec<Ask> {
    let all = rooms(p, g);
    let all = all.iter().filter(|r| !r.aired() && r.duct.is_none());
    let one = |r: &Room| {
        Some(Ask {
            room: r.room,
            flow: r.extract?,
            shaft: r.riser()?.0,
            level: level_of(p, r.room)?,
        })
    };
    all.filter_map(one).collect()
}

fn level_of(p: &Project, i: usize) -> Option<usize> {
    p.levels.iter().position(|l| l.name == p.elements[i].level)
}

/// The rooms that air is brought to by a shaft, on levels where the model has no duct for air of its own:
/// who writes one there writes them all.
fn brought(p: &Project, g: &Geometry) -> Vec<Ask> {
    let takes = bimowl_services::takes(p, g);
    if !takes.iter().any(|t| t.of == AIR) {
        return Vec::new();
    }
    let Some(f) = bimowl_services::fresh(p, g, &bimowl_services::rooms(p, g), &takes) else {
        return Vec::new();
    };
    let air = |e: &&Element| match &e.data {
        ElementData::Run(r) => {
            let t = p.types.run.get(&(r.kind, r.run_type.clone()));
            t.is_some_and(|t| t.medium == AIR)
        }
        _ => false,
    };
    let drawn: BTreeSet<&str> = (p.elements.iter().filter(air))
        .map(|e| e.level.as_str())
        .collect();
    let one = |(room, flow): &(usize, f64)| {
        Some(Ask {
            room: *room,
            flow: *flow,
            shaft: crate::near(p, g, *room)?.0,
            level: level_of(p, *room).filter(|l| !drawn.contains(p.levels[*l].name.as_str()))?,
        })
    };
    f.rooms.iter().filter_map(one).collect()
}

/// What goes back to the unit: of each level what is brought there less what is taken out over the roof. It
/// leaves rooms over or under their doors and is taken out of the hall before them, or out of the room itself
/// if it opens to none.
fn back(p: &Project, g: &Geometry, taken: &[Ask], brought: &[Ask]) -> Vec<Ask> {
    let mut out: Vec<Ask> = Vec::new();
    let some = |i: usize| taken.iter().chain(brought).any(|a| a.room == i);
    for a in brought {
        let m = middle(&p.shafts[a.shaft].outline(p));
        if unit(p, g, a.shaft, m).is_none() {
            continue;
        }
        let here = |v: &[Ask]| {
            let on = v
                .iter()
                .filter(|x| x.level == a.level && x.shaft == a.shaft);
            on.map(|x| x.flow).sum::<f64>()
        };
        let part = 1.0 - here(taken) / here(brought);
        if part <= 0.0 {
            continue;
        }
        let hall = before(p, g, a.room).into_iter().find(|i| !some(*i));
        let room = hall.unwrap_or(a.room);
        match out
            .iter_mut()
            .find(|x| x.room == room && x.shaft == a.shaft)
        {
            Some(x) => x.flow += a.flow * part,
            None => out.push(Ask {
                room,
                flow: a.flow * part,
                ..*a
            }),
        }
    }
    out
}

/// The rooms on the other side of the doors of a room.
fn before(p: &Project, g: &Geometry, room: usize) -> Vec<usize> {
    let level = &p.elements[room].level;
    let ring = |i: usize| match g.items[i].solids.first().map(|s| &s.profile) {
        Some(Profile::Polygon { outer, .. }) => Some(outer),
        _ => None,
    };
    let of = |kind: Kind| p.numbered_on(level).filter(move |(_, e)| e.kind() == kind);
    let mut out = Vec::new();
    for (d, _) in of(Kind::Door) {
        let Some(c) = ring(d).map(|o| middle(o)) else {
            continue;
        };
        let beside = [
            (THROUGH, 0.0),
            (-THROUGH, 0.0),
            (0.0, THROUGH),
            (0.0, -THROUGH),
        ];
        let at = |i: usize| {
            let o = ring(i).map_or(&[][..], |o| o);
            let hit =
                |(x, y): &(Mm, Mm)| bimowl_geom::poly::inside(Point2::new(c.x + x, c.y + y), o);
            beside.iter().any(hit)
        };
        if at(room) {
            out.extend(
                of(Kind::Space)
                    .map(|(i, _)| i)
                    .filter(|i| *i != room && at(*i)),
            );
        }
    }
    out
}

/// A unit for air: its place in `Project::elements`, that of its level, and where supply leaves it and what
/// comes back enters it.
#[derive(Clone, Copy)]
struct Unit {
    piece: usize,
    level: usize,
    at: [Point2; 2],
}

/// The unit that brings a shaft its air: the nearest one on a level it opens.
fn unit(p: &Project, g: &Geometry, shaft: usize, root: Point2) -> Option<Unit> {
    let is = |e: &Element| {
        let t = e.type_name().filter(|_| e.kind() == Kind::Piece);
        t.and_then(|t| p.types.piece(t))
            .is_some_and(|t| t.shape == "air-unit")
    };
    let open = |l: usize| p.shafts[shaft].levels.contains(&p.levels[l].name);
    let all = p.elements.iter().enumerate().filter(|(_, e)| is(e));
    let all = all.filter_map(|(i, _)| {
        let level = level_of(p, i).filter(|l| open(*l))?;
        let Some(Profile::Polygon { outer, .. }) = g.items[i].solids.first().map(|s| &s.profile)
        else {
            return None;
        };
        Some(Unit {
            piece: i,
            level,
            at: [slot(outer, 0, 2), slot(outer, 1, 2)],
        })
    });
    let way = |u: &Unit| far(u.at[0], root) + far(u.at[1], root);
    all.min_by(|a, b| way(a).total_cmp(&way(b)))
}

fn far(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

/// The middle of one of `n` equal parts of an outline, side by side along its longer side.
fn slot(ring: &[Point2], k: usize, n: usize) -> Point2 {
    let m = middle(ring);
    let (x, y) = sides(ring);
    let part = (k as f64 + 0.5) / n as f64 - 0.5;
    match x >= y {
        true => Point2::new(m.x + x * part, m.y),
        false => Point2::new(m.x, m.y + y * part),
    }
}

/// How wide and deep the box round an outline is.
fn sides(ring: &[Point2]) -> (Mm, Mm) {
    let side = |f: fn(&Point2) -> Mm| {
        let all = || ring.iter().map(f);
        all().fold(Mm::MIN, Mm::max) - all().fold(Mm::MAX, Mm::min)
    };
    (side(|q| q.x), side(|q| q.y))
}

/// The ways out of all rooms with a `rule room extract` that have no window and no duct of their own, those
/// to all rooms with a `demand … air` that a shaft and no duct brings air to, and those back to its unit.
pub fn ways(p: &Project, g: &Geometry) -> Ways {
    let mut rules = p.rules.iter().filter(|r| r.kind == Kind::Duct);
    let speed = rules.find_map(|r| r.max.filter(|_| r.measure == "speed" && r.types.is_empty()));
    let mut out = Ways {
        speed: speed.unwrap_or(SPEED),
        ..Ways::default()
    };
    let (taken, brought) = (taken(p, g), brought(p, g));
    let back = back(p, g, &taken, &brought);
    let asked = [taken, brought, back];
    if asked.iter().all(Vec::is_empty) {
        return out;
    }
    let lamps = bimowl_points::points(p, g).points;
    // what goes up in a shaft, side by side
    let stand = |shaft: usize| {
        let of = |k: &usize| asked[*k].iter().any(|a| a.shaft == shaft);
        (0..asked.len()).filter(of).collect::<Vec<_>>()
    };
    // storeys are often alike: their ways are found once
    let mut known: HashMap<Vec<u64>, Wired> = HashMap::new();
    for (k, (sort, all)) in Sort::ALL.into_iter().zip(&asked).enumerate() {
        let mut each: BTreeMap<usize, BTreeMap<usize, Vec<&Ask>>> = BTreeMap::new();
        for a in all {
            let on = each.entry(a.shaft).or_default();
            on.entry(a.level).or_default().push(a);
        }
        for (shaft, mut levels) in each {
            let ring = p.shafts[shaft].outline(p);
            let stand = stand(shaft);
            let place = stand.iter().position(|x| *x == k).unwrap_or(0);
            let up = slot(&ring, place, stand.len());
            let unit = unit(p, g, shaft, middle(&ring)).filter(|_| sort != Sort::Extract);
            if let Some(u) = unit {
                levels.entry(u.level).or_default();
            }
            let sum = |v: &Vec<&Ask>| v.iter().map(|a| a.flow).sum::<f64>();
            let total: f64 = levels.values().map(sum).sum();
            for (l, from) in &levels {
                let level = &p.levels[*l].name;
                // on the level of the unit ducts begin there, and one goes to the shaft for the others
                let at_unit = unit.filter(|u| u.level == *l);
                let at_unit = at_unit.map(|u| u.at[usize::from(sort == Sort::Back)]);
                let root = at_unit.unwrap_or(up);
                let mut to: Vec<Point2> = (from.iter())
                    .map(|a| {
                        let here = lamps.iter().filter(|x| x.room == a.room);
                        above(g, a.room, root, &hung(p, g, here))
                    })
                    .collect();
                let grilles = to.clone();
                let takes: Vec<f64> = from.iter().map(|a| a.flow).collect();
                let mut flows = takes.clone();
                let others = total - sum(from);
                if at_unit.is_some() && others > 0.0 {
                    to.push(up);
                    flows.push(others);
                }
                let mut lattice = Cables::ducts(p, g, level, root, &to);
                let most = out.wide(flows.iter().sum());
                let others = out.floors.iter().filter(|f| f.level == *level);
                let others = others.flat_map(|f| &f.legs);
                let others = others.map(|o| (o.a, o.b, (out.wide(o.flow) + most) / 2.0 + GAP));
                lattice.beside(others.collect());
                let mut key = lattice.key();
                key.extend(
                    to.iter()
                        .chain([&root])
                        .flat_map(|q| [q.x.to_bits(), q.y.to_bits()]),
                );
                let wired = known.entry(key).or_insert_with(|| lattice.lay(root, &to));
                let ends: Vec<(Point2, f64)> = (to.iter().zip(&flows).zip(&wired.far))
                    .filter(|x| x.1.is_some())
                    .map(|((q, f), _)| (*q, *f))
                    .collect();
                let rooms = from.iter().map(|a| a.room);
                out.floors.push(Floor {
                    shaft,
                    level: level.clone(),
                    sort,
                    legs: legs(root, &wired.branches, &ends),
                    from: rooms.zip(wired.far.iter().copied()).collect(),
                    takes,
                    grilles,
                    cut: unit
                        .filter(|_| to.len() > from.len() && wired.far[from.len()].is_none())
                        .map(|u| u.piece),
                });
            }
            let brings = |l: usize| levels.get(&l).map_or(0.0, sum);
            let opens = |l: &usize| p.shafts[shaft].levels.contains(&p.levels[*l].name);
            let first = levels.keys().next().copied().unwrap_or(0);
            let on: Vec<usize> = (first..p.levels.len()).filter(opens).collect();
            let (mut flow, mut ups) = (0.0, Vec::new());
            for (i, l) in on.iter().enumerate() {
                flow += brings(*l);
                // above the unit goes what the levels over it take, and nothing over the roof
                let here = match unit {
                    Some(u) if *l >= u.level => total - flow,
                    _ => flow,
                };
                let z = |l: usize| p.levels[l].elevation;
                let high = match on.get(i + 1) {
                    Some(n) => z(*n) - z(*l),
                    // and over the roof, if there is one yet
                    None => {
                        let next = || p.levels.get(l + 1).map(|n| n.elevation);
                        let roof = bimowl_pipes::cover_at(p, g, *l, up).or_else(next);
                        roof.map_or(0.0, |r| (r - z(*l)).max(0.0)) + OUT
                    }
                };
                if here > 1e-6 {
                    ups.push((p.levels[*l].name.clone(), high, here));
                }
            }
            let (x, y) = sides(&p.shafts[shaft].outline(p));
            let part = x.max(y) / stand.len() as f64;
            out.stacks.push(Stack {
                shaft,
                sort,
                total,
                unit: unit.map(|u| u.piece),
                at: up,
                narrow: x.min(y).min(part),
                up: ups,
            });
        }
    }
    out
}

/// A room that ducts of its level go through under the slab.
#[derive(Debug, Clone, PartialEq)]
pub struct Passed {
    pub room: usize,
    /// What the largest of them needs under the slab, and what its written ceiling gives (mm).
    pub needs: Mm,
    pub has: Option<Mm>,
}

/// The rooms the ducts of a level go through. What is larger than all sizes is not counted.
pub fn passed(p: &Project, g: &Geometry, w: &Ways, f: &Floor) -> Vec<Passed> {
    let mut out: Vec<Passed> = Vec::new();
    for (i, e) in p.numbered_on(&f.level) {
        if e.kind() != Kind::Space {
            continue;
        }
        let Some(Profile::Polygon { outer, .. }) = g.items[i].solids.first().map(|s| &s.profile)
        else {
            continue;
        };
        let within = |l: &&Leg| {
            let n = (l.length() / STEP).ceil().max(1.0) as usize;
            (0..n).any(|k| {
                let t = (k as f64 + 0.5) / n as f64;
                let at = |a: Mm, b: Mm| a + (b - a) * t;
                inside(Point2::new(at(l.a.x, l.b.x), at(l.a.y, l.b.y)), outer)
            })
        };
        let sizes = f.legs.iter().filter(within).filter_map(|l| w.size(l.flow));
        if let Some(d) = sizes.reduce(Mm::max) {
            out.push(Passed {
                room: i,
                needs: d + ROOM,
                has: p.worn(e).map(|f| f.drop).filter(|d| *d > 0.0),
            });
        }
    }
    out
}

/// W0599: a room no duct leads out of, and a shaft too narrow for the duct that goes up in it; one
/// line for each. Ceilings are the matter of bimowl-ceilings.
pub fn untold(p: &Project, w: &Ways, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut say = |room: usize, msg: String, hint: &str| {
        if let Some((file, line, col)) = origins.get(room) {
            out.push(Diagnostic::warning(file, *line, *col, "W0599", msg).with_hint(hint));
        }
    };
    let more = |n: usize| match n {
        0 | 1 => String::new(),
        n => format!(" (and {} more)", n - 1),
    };
    let lost: Vec<(usize, usize)> = (w.floors.iter())
        .flat_map(|f| f.from.iter().map(|x| (x.0, x.1, f.shaft)))
        .filter_map(|(room, far, shaft)| far.is_none().then_some((room, shaft)))
        .collect();
    if let Some((room, shaft)) = lost.first() {
        let msg = format!(
            "no way for a duct from {} to {}{}",
            p.elements[*room].id(),
            p.shafts[*shaft].name,
            more(lost.len())
        );
        say(
            *room,
            msg,
            "a door between them, or another `shaft … for air`",
        );
    }
    if let Some((unit, f)) = w.floors.iter().find_map(|f| Some((f.cut?, f))) {
        let msg = format!(
            "no way for a duct from {} to {}",
            p.elements[unit].id(),
            p.shafts[f.shaft].name
        );
        say(
            unit,
            msg,
            "a place beside the shaft, or a door between them",
        );
    }
    for s in &w.stacks {
        let Some((level, _, flow)) =
            (s.up.iter()).find(|u| w.size(u.2).is_none_or(|d| d + ROOM > s.narrow))
        else {
            continue;
        };
        let mut from = w.floors.iter();
        let from = from.find(|f| f.shaft == s.shaft && f.sort == s.sort && !f.from.is_empty());
        if let Some((room, _)) = from.and_then(|f| f.from.first()) {
            let size = match w.size(*flow) {
                Some(d) => format!("a round duct of {d}"),
                None => format!("more than a round duct of {}", ROUND[ROUND.len() - 1]),
            };
            let msg = format!(
                "{} carries {flow:.0} m3/h from {level} up: {size} at {} m/s, and it is {:.0} mm wide",
                p.shafts[s.shaft].name, w.speed, s.narrow
            );
            // as fast as the largest that fits would have to be at the top
            let fits = ROUND.iter().rev().find(|d| **d + ROOM <= s.narrow);
            let top = s.up.iter().map(|u| u.2).fold(0.0, f64::max);
            let fast = fits.map(|d| (top / 3600.0 / area(*d)).ceil());
            let hint = match fast.filter(|v| *v <= FAST) {
                Some(v) => format!(
                    "a second `shaft … for air`, a wider one, or `rule duct speed max {v:.0}`"
                ),
                None => "a second `shaft … for air`, or a wider one".to_string(),
            };
            say(*room, msg, &hint);
        }
    }
    out
}

pub(crate) fn middle(o: &[Point2]) -> Point2 {
    let of = |f: fn(&Point2) -> Mm| {
        let all = || o.iter().map(f);
        f64::midpoint(all().fold(Mm::MAX, Mm::min), all().fold(Mm::MIN, Mm::max))
    };
    Point2::new(of(|q| q.x), of(|q| q.y))
}

/// Where the air leaves a room: beside the middle of its ceiling, where the light hangs, on the way to the
/// shaft, farther where a lamp of a row hangs there; the middle of its corners if that is outside.
fn above(g: &Geometry, room: usize, root: Point2, lamps: &[Hung]) -> Point2 {
    let Some(Profile::Polygon { outer, .. }) = g.items[room].solids.first().map(|s| &s.profile)
    else {
        return Point2::new(0.0, 0.0);
    };
    let q = middle(outer);
    let long = |f: fn(&Point2) -> Mm| {
        2.0 * outer
            .iter()
            .map(|o| (f(o) - f(&q)).abs())
            .fold(0.0, Mm::max)
    };
    let (x, y) = (long(|o| o.x), long(|o| o.y));
    // along the longer side
    let way = |to: Mm, far: Mm| if to < 0.0 { -far } else { far };
    let place = |far: Mm| match x >= y {
        true => Point2::new(q.x + way(root.x - q.x, far), q.y),
        false => Point2::new(q.x, q.y + way(root.y - q.y, far)),
    };
    let (long, near) = (x.max(y), ASIDE.min(x.max(y) / 4.0));
    let free = |q: &Point2| inside(*q, outer) && !lamps.iter().any(|l| l.meets(*q));
    // on the way to the shaft first, then on the other side, a grille clear of the wall
    let tries = |sign: f64| {
        let far = (0..).map(move |k| near + GRILLE * f64::from(k));
        far.take_while(move |f| *f <= (long / 2.0 - 2.0 * GRILLE).max(near))
            .map(move |f| sign * f)
    };
    let aside = tries(1.0).chain(tries(-1.0)).map(place).find(free);
    let aside = aside.unwrap_or_else(|| place(near));
    for q in [aside, q] {
        if inside(q, outer) {
            return q;
        }
    }
    let n = outer.len() as f64;
    let sum = |f: fn(&Point2) -> Mm| outer.iter().map(f).sum::<Mm>() / n;
    Point2::new(sum(|q| q.x), sum(|q| q.y))
}

/// A lamp under a ceiling: the line from end to end, and how far it reaches from that.
struct Hung(Point2, Point2, Mm);

impl Hung {
    fn meets(&self, q: Point2) -> bool {
        let v = Point2::new(self.1.x - self.0.x, self.1.y - self.0.y);
        let l = (v.x * v.x + v.y * v.y).max(1e-9);
        let t = ((q.x - self.0.x) * v.x + (q.y - self.0.y) * v.y) / l;
        let t = t.clamp(0.0, 1.0);
        let (dx, dy) = (self.0.x + v.x * t - q.x, self.0.y + v.y * t - q.y);
        dx * dx + dy * dy < self.2 * self.2
    }
}

/// The lamps at the ceiling of a room, a grille's width wider than they are.
fn hung<'a>(
    p: &Project,
    g: &Geometry,
    here: impl Iterator<Item = &'a bimowl_points::Point>,
) -> Vec<Hung> {
    let own = here.filter(|x| x.sort == "light" && x.out.is_none() && !x.id.ends_with(".cove"));
    own.map(|x| {
        let lamp = bimowl_points::lamp(p, x).map(|l| l.1);
        let (shape, size) = lamp.map_or(("spot", 0.0), |l| (l.shape, l.size));
        if shape != "line" {
            return Hung(x.at, x.at, size / 2.0 + GRILLE);
        }
        let ring = bimowl_geom::furniture::clear(p, &g.items, &g.items[x.room]);
        let u = bimowl_points::way(&ring);
        let end = |s: f64| Point2::new(x.at.x + u.x * s * size, x.at.y + u.y * s * size);
        Hung(end(-0.5), end(0.5), GRILLE + 50.0)
    })
    .collect()
}

/// The point of a straight piece that is nearest to another one, and how far that is.
fn onto(q: Point2, (a, b): (Point2, Point2)) -> (Point2, Mm) {
    let c = |v: Mm, a: Mm, b: Mm| v.clamp(a.min(b), a.max(b));
    let at = Point2::new(c(q.x, a.x, b.x), c(q.y, a.y, b.y));
    (at, (at.x - q.x).abs() + (at.y - q.y).abs())
}

fn same(a: Point2, b: Point2) -> bool {
    (a.x - b.x).abs() + (a.y - b.y).abs() < ONE
}

/// The branches cut where others join them, each piece with what comes through it from `ends`.
fn legs(root: Point2, branches: &[Vec<(Point2, Point2)>], ends: &[(Point2, f64)]) -> Vec<Leg> {
    let whole: Vec<(Point2, Point2)> = branches.iter().flatten().copied().collect();
    let on = |q: Point2| {
        let all = whole.iter().map(|w| onto(q, *w));
        all.min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    };
    let Some(start) = on(root) else {
        return Vec::new();
    };
    let mut nodes: Vec<Point2> = vec![start];
    let node = |nodes: &mut Vec<Point2>, q: Point2| {
        nodes.iter().position(|n| same(*n, q)).unwrap_or_else(|| {
            nodes.push(q);
            nodes.len() - 1
        })
    };
    let mut takes: Vec<(usize, f64)> = Vec::new();
    for (q, flow) in ends {
        if let Some(at) = on(*q) {
            takes.push((node(&mut nodes, at), *flow));
        }
    }
    for (a, b) in &whole {
        node(&mut nodes, *a);
        node(&mut nodes, *b);
    }
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for w in &whole {
        let mut cut: Vec<(Mm, usize)> = (nodes.iter().enumerate())
            .filter(|(_, q)| onto(**q, *w).1 < ONE)
            .map(|(i, q)| ((q.x - w.0.x).abs() + (q.y - w.0.y).abs(), i))
            .collect();
        cut.sort_by(|a, b| a.0.total_cmp(&b.0));
        for c in cut.windows(2) {
            let e = (c[0].1.min(c[1].1), c[0].1.max(c[1].1));
            if !edges.contains(&e) {
                edges.push(e);
            }
        }
    }
    // from the shaft outward, each point knows the one before it
    let mut before: Vec<Option<usize>> = vec![None; nodes.len()];
    let mut reached = vec![0];
    let mut i = 0;
    while let Some(&n) = reached.get(i) {
        for (a, b) in &edges {
            let other = match n {
                n if n == *a => *b,
                n if n == *b => *a,
                _ => continue,
            };
            if !reached.contains(&other) {
                before[other] = Some(n);
                reached.push(other);
            }
        }
        i += 1;
    }
    let mut flows = vec![0.0; nodes.len()];
    for (mut n, flow) in takes {
        while let Some(b) = before[n] {
            flows[n] += flow;
            n = b;
        }
    }
    let all = reached.iter().filter(|n| flows[**n] > 0.0);
    all.filter_map(|n| {
        Some(Leg {
            a: nodes[*n],
            b: nodes[before[*n]?],
            flow: flows[*n],
        })
    })
    .collect()
}
