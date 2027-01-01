// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The way of the pipes over the floor of a level: a lattice of the lines beside all walls and
//! through all doors, radiators and the boiler; the cheapest way in it from what is laid
//! already to the next radiator. Going through a wall costs as much as a long way round.

use crate::{Branch, Leg, Medium, Net, OnLevel};
use bimowl_core::model::Mm;
use bimowl_core::model::{ElementData, Kind, OpeningHost, Point2, Project};
use bimowl_geom::{Geometry, Profile, poly};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// The middle between flow and return lies so far from a wall.
pub(crate) const BESIDE: Mm = 100.0;
/// So far round the ends of its ways a home is looked at.
const ROUND: Mm = 4000.0;
/// Farther than this from a wall is in the way of whoever drills in the floor.
const NEAR: Mm = 250.0;
/// Waste keeps so far from a beam, and does not slip past its end in the wall it rests on.
const CLEAR: Mm = 150.0;
/// Every so many mm the floor is looked at.
const STEP: Mm = 50.0;
/// What a millimetre costs in the open and in a wall, beside one that costs 1; and a bend.
const OPEN: f64 = 3.0;
const WALL: f64 = 50.0;
const BEND: f64 = 300.0;
/// What a millimetre through a wall that is not of concrete costs a duct: a hole one makes, though not
/// gladly. And how far from walls ducts go.
const THIN: f64 = 10.0;
const DUCT: Mm = 200.0;
/// The middle of a duct nearer than this to a wall has it half in the masonry; what a millimetre there costs.
const TOUCH: Mm = 120.0;
/// How far the wall round a shaft may stand from it.
const CASED: Mm = 150.0;
const HALF_IN: f64 = 4.0;
/// So near a wall is at its face, where pipes only end; and what a millimetre there costs.
const FACE: Mm = 60.0;
const ALONG: f64 = 6.0;
/// What a millimetre back to the boiler costs: a branch that starts near it is shorter for the water.
const BACK: f64 = 0.4;

/// Rooms no pipe goes through: it would freeze.
const OUTSIDE: [&str; 7] = [
    "balcony",
    "terrace",
    "garden",
    "loggia",
    "roof-terrace",
    "veranda",
    "porch",
];

#[derive(Clone)]
struct Ring {
    ring: Vec<Point2>,
    lo: Point2,
    hi: Point2,
}

impl Ring {
    fn new(ring: Vec<Point2>) -> Ring {
        let of = |f: fn(&Point2) -> Mm, g: fn(Mm, Mm) -> Mm, z| ring.iter().map(f).fold(z, g);
        let lo = Point2::new(of(|q| q.x, Mm::min, Mm::MAX), of(|q| q.y, Mm::min, Mm::MAX));
        let hi = Point2::new(of(|q| q.x, Mm::max, Mm::MIN), of(|q| q.y, Mm::max, Mm::MIN));
        Ring { ring, lo, hi }
    }

    fn has(&self, q: Point2) -> bool {
        (self.lo.x..=self.hi.x).contains(&q.x)
            && (self.lo.y..=self.hi.y).contains(&q.y)
            && poly::inside(q, &self.ring)
    }

    /// Whether an edge is near.
    fn beside(&self, q: Point2, by: Mm) -> bool {
        let near = |lo: Mm, hi: Mm, c: Mm| c >= lo - by && c <= hi + by;
        if !near(self.lo.x, self.hi.x, q.x) || !near(self.lo.y, self.hi.y, q.y) {
            return false;
        }
        let n = self.ring.len();
        (0..n).any(|i| {
            let (a, b) = (self.ring[i], self.ring[(i + 1) % n]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let long = dx * dx + dy * dy;
            let t = match long > 0.0 {
                true => (((q.x - a.x) * dx + (q.y - a.y) * dy) / long).clamp(0.0, 1.0),
                false => 0.0,
            };
            let (x, y) = (a.x + t * dx - q.x, a.y + t * dy - q.y);
            x * x + y * y <= by * by
        })
    }
}

/// What lies at a place of the floor.
#[derive(Clone, Copy, PartialEq)]
enum Ground {
    Beside,
    Open,
    /// For ducts: too near a wall to go along it.
    Touch,
    Wall,
    Thin,
    Shut,
}

/// What a way is for: a pipe goes on the floor or under the slab, a cable and a duct under the ceiling.
#[derive(Clone, Copy, PartialEq)]
enum Runs {
    Pipe,
    Cable,
    Duct,
}

/// The outer line of a shape, the box round a round one.
pub(crate) fn outline(p: &Profile) -> Vec<Point2> {
    match p {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle {
            center: c,
            radius: r,
        } => [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| Point2::new(c.x + x * r, c.y + y * r))
            .to_vec(),
    }
}

/// Outlines of what stands in the way.
pub(crate) fn beside_columns(v: &[bimowl_geom::Prism]) -> Vec<Vec<Point2>> {
    v.iter().map(|s| outline(&s.profile)).collect()
}

pub(crate) struct Floor {
    level: String,
    rooms: Vec<Ring>,
    walls: Vec<Ring>,
    doors: Vec<Ring>,
    /// For ducts: walls they may go through.
    thin: Vec<Ring>,
    /// Columns and holes in the floor.
    shut: Vec<Ring>,
    /// For ducts: the shafts they come from or go to.
    risers: Vec<Ring>,
    /// For ducts: pieces of others, and how far from them this one goes gladly.
    others: Vec<(Point2, Point2, Mm)>,
    /// Under the slab: beams, that one rather goes round.
    beams: Vec<Ring>,
    x: Vec<Mm>,
    y: Vec<Mm>,
    /// Under the slab: walls are not in the way, and every place costs the same.
    under: bool,
    runs: Runs,
    /// Farther than this from a wall is in the open.
    near: Mm,
    /// What lies here in the state before works.
    stood: Option<OnLevel>,
    medium: Medium,
    /// Waste that stands and is not joined: a new pipe goes beside it.
    taken: Vec<(Point2, Point2)>,
    /// Cost of the piece to the next line, right and up, from each node.
    cost: Vec<[f64; 2]>,
}

/// So many whole units make a millimetre of cost, that ways can be put in order.
const UNIT: f64 = 100.0;

pub(crate) type Laid = (OnLevel, Vec<(usize, Mm)>, Vec<usize>);

/// Ways of cables on a level under the ceiling: along the walls and over the doors as pipes go on the
/// floor, past what is only a hole in the floor.
pub struct Cables(Floor);

/// The straight pieces of each branch, how far each end is from the root (`None`: no way), all in mm.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Wired {
    pub branches: Vec<Vec<(Point2, Point2)>>,
    pub far: Vec<Option<Mm>>,
}

impl Cables {
    /// The lattice for all that hangs on one board on a level.
    pub fn new(p: &Project, g: &Geometry, level: &str, root: Point2, to: &[Point2]) -> Cables {
        Cables::of(p, g, level, root, to, Runs::Cable)
    }

    /// The same for ducts: across the rooms, and through walls that are not of concrete where that is
    /// much shorter than over a door.
    pub fn ducts(p: &Project, g: &Geometry, level: &str, root: Point2, to: &[Point2]) -> Cables {
        Cables::of(p, g, level, root, to, Runs::Duct)
    }

    fn of(
        p: &Project,
        g: &Geometry,
        level: &str,
        root: Point2,
        to: &[Point2],
        runs: Runs,
    ) -> Cables {
        let to: Vec<_> = to.iter().enumerate().map(|(i, q)| (i, *q, 1.0)).collect();
        Cables(Floor::new(
            p,
            g,
            level,
            root,
            &to,
            Medium::Heating,
            &[],
            runs,
        ))
    }

    /// Keeps the ways beside ducts that hang there already, where there is room: each with how far its middle
    /// has to be from theirs.
    pub fn beside(&mut self, others: Vec<(Point2, Point2, Mm)>) {
        let f = &mut self.0;
        for (a, b, by) in &others {
            let along_x = (a.y - b.y).abs() < 1.0;
            let (lines, at) = if along_x {
                (&mut f.y, a.y)
            } else {
                (&mut f.x, a.x)
            };
            lines.extend([at - by - 1.0, at + by + 1.0]);
        }
        for v in [&mut f.x, &mut f.y] {
            v.sort_by(Mm::total_cmp);
            v.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        }
        f.others = others;
        f.cost.clear();
    }

    /// Levels with the same key have the same ways.
    pub fn key(&self) -> Vec<u64> {
        self.0.key()
    }

    /// The cable of one circuit, that branches where that is shortest.
    pub fn lay(&mut self, root: Point2, to: &[Point2]) -> Wired {
        let f = &mut self.0;
        if f.cost.is_empty() {
            f.cost = f.prices();
        }
        let mut run = Run::new(f.node(root));
        let ends = to.iter().enumerate();
        let mut left: Vec<_> = ends.map(|(i, q)| (i, f.node(*q), 1.0)).collect();
        f.lay_on(&mut run, &mut left);
        let mut out = Wired {
            branches: Vec::new(),
            far: vec![None; to.len()],
        };
        for (i, far) in &run.fed {
            out.far[*i] = Some(*far);
        }
        for (_, way) in &run.ways {
            let mut legs: Vec<(Point2, Point2)> = Vec::new();
            for w in way.windows(2) {
                let (a, b) = (f.at(w[0]), f.at(w[1]));
                match legs.last_mut() {
                    Some(l) if l.0.x == b.x || l.0.y == b.y => l.1 = b,
                    _ => legs.push((a, b)),
                }
            }
            if !legs.is_empty() {
                out.branches.push(legs);
            }
        }
        out
    }
}

impl Floor {
    pub(crate) fn of(
        p: &Project,
        g: &Geometry,
        level: &str,
        root: Point2,
        to: &[(usize, Point2, f64)],
        medium: Medium,
        stood: &[Net],
    ) -> Floor {
        Floor::new(p, g, level, root, to, medium, stood, Runs::Pipe)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "one more than `of`, that all others call"
    )]
    fn new(
        p: &Project,
        g: &Geometry,
        level: &str,
        root: Point2,
        to: &[(usize, Point2, f64)],
        medium: Medium,
        stood: &[Net],
        runs: Runs,
    ) -> Floor {
        let cable = runs != Runs::Pipe;
        let beside = match runs {
            Runs::Duct => DUCT,
            _ => medium.beside(),
        };
        let under = medium == Medium::Waste;
        let z = p.level(level).map_or(0.0, |l| l.elevation);
        let mut f = Floor {
            level: level.to_string(),
            rooms: Vec::new(),
            walls: Vec::new(),
            doors: Vec::new(),
            thin: Vec::new(),
            shut: Vec::new(),
            risers: Vec::new(),
            others: Vec::new(),
            beams: Vec::new(),
            x: Vec::new(),
            y: Vec::new(),
            under,
            runs,
            near: NEAR.max(beside + 50.0),
            stood: crate::stood::here(stood, medium, level, root, to),
            medium,
            taken: Vec::new(),
            cost: Vec::new(),
        };
        for (i, e) in p.numbered_on(level) {
            let it = &g.items[i];
            let all = |v: &[bimowl_geom::Prism]| -> Vec<Ring> {
                v.iter().map(|s| Ring::new(outline(&s.profile))).collect()
            };
            match &e.data {
                ElementData::Space(s) if !OUTSIDE.contains(&s.usage.as_str()) => {
                    f.rooms.extend(all(&it.solids));
                }
                ElementData::Wall(_) => {
                    match runs == Runs::Duct && it.material != "concrete" {
                        true => f.thin.extend(all(&it.solids)),
                        false => f.walls.extend(all(&it.solids)),
                    }
                    let low = it.voids.iter().filter(|v| v.z0 < z + 50.0).cloned();
                    f.doors.extend(all(&low.collect::<Vec<_>>()));
                }
                ElementData::Column(_) => f.shut.extend(all(&it.solids)),
                ElementData::Opening(o) if !cable && matches!(o.host, OpeningHost::Slab { .. }) => {
                    f.shut.extend(all(&it.solids));
                }
                _ if e.kind() == Kind::Lift => f.shut.extend(all(&it.solids)),
                _ => {}
            }
        }
        // what stands in a shaft comes out of it, whether or not that is a room
        let ends = || to.iter().map(|t| t.1).chain([root]);
        f.shut.retain(|r| !ends().any(|q| r.has(q)));
        let shafts = p.shafts.iter().map(|s| Ring::new(s.outline(p)));
        let shafts: Vec<Ring> = shafts.filter(|r| ends().any(|q| r.has(q))).collect();
        if runs == Runs::Duct {
            f.risers.clone_from(&shafts);
        }
        f.rooms.extend(shafts);
        let mut lines = [Vec::new(), Vec::new()];
        let mut both = |q: Point2| {
            lines[0].push(q.x);
            lines[1].push(q.y);
        };
        if cable || beside > BESIDE {
            // water or cables of one home: the rest of the floor does not matter
            let of = |f: fn(&Point2) -> Mm| {
                let all = || ends().map(|q| f(&q));
                (
                    all().fold(Mm::MAX, Mm::min) - ROUND,
                    all().fold(Mm::MIN, Mm::max) + ROUND,
                )
            };
            let (x, y) = (of(|q| q.x), of(|q| q.y));
            let here = |r: &Ring| r.lo.x < x.1 && r.hi.x > x.0 && r.lo.y < y.1 && r.hi.y > y.0;
            let all = [
                &mut f.rooms,
                &mut f.walls,
                &mut f.doors,
                &mut f.thin,
                &mut f.shut,
            ];
            for v in all {
                v.retain(here);
            }
        }
        if under {
            f.shut.extend(
                crate::waste::columns(p, g, level)
                    .into_iter()
                    .map(Ring::new),
            );
            f.shut.retain(|r| !ends().any(|q| r.has(q)));
            f.doors.clear();
            let beams = crate::waste::beams(p, g, level);
            f.beams = beams.into_iter().map(Ring::new).collect();
        }
        both(root);
        to.iter().for_each(|t| both(t.1));
        for d in &f.doors {
            // each kind of pipe has its own line through a door
            both(Point2::new(
                (d.lo.x + d.hi.x) / 2.0 + beside - BESIDE,
                (d.lo.y + d.hi.y) / 2.0 + beside - BESIDE,
            ));
        }
        // both faces of every wall; of one that is round only the box round it
        let round = f.shut.iter().filter(|_| under);
        for r in f.walls.iter().chain(&f.thin).chain(round) {
            let ends = [r.lo, r.hi];
            let all = if r.ring.len() > 12 {
                &ends[..]
            } else {
                &r.ring
            };
            for q in all {
                both(Point2::new(q.x - beside, q.y - beside));
                both(Point2::new(q.x + beside, q.y + beside));
            }
        }
        for q in f.beams.iter().flat_map(|r| [r.lo, r.hi]) {
            let by = CLEAR + 1.0;
            both(Point2::new(q.x - by, q.y - by));
            both(Point2::new(q.x + by, q.y + by));
        }
        for l in f.stood.iter().flat_map(|s| s.legs()) {
            both(l.a);
            both(l.b);
            if under {
                both(Point2::new(l.a.x - CLEAR, l.a.y - CLEAR));
                both(Point2::new(l.a.x + CLEAR, l.a.y + CLEAR));
            }
        }
        for v in &mut lines {
            v.sort_by(Mm::total_cmp);
            v.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        }
        [f.x, f.y] = lines;
        f
    }

    /// All that the ways depend on beside their ends: floors with the same have the same ways.
    pub(crate) fn key(&self) -> Vec<u64> {
        let mut out = vec![self.near.to_bits()];
        for v in [
            &self.rooms,
            &self.walls,
            &self.doors,
            &self.thin,
            &self.shut,
            &self.beams,
        ] {
            out.push(v.len() as u64);
            for r in v {
                out.push(r.ring.len() as u64);
                out.extend(r.ring.iter().flat_map(|q| [q.x.to_bits(), q.y.to_bits()]));
            }
        }
        for l in self.stood.iter().flat_map(|s| s.legs()) {
            let ends = [l.a.x, l.a.y, l.b.x, l.b.y, l.watts].map(f64::to_bits);
            out.extend(ends);
        }
        for (a, b, by) in &self.others {
            out.extend([a.x, a.y, b.x, b.y, *by].map(f64::to_bits));
        }
        out
    }

    fn prices(&self) -> Vec<[f64; 2]> {
        let each = (0..self.x.len() * self.y.len()).map(|n| {
            let a = self.at(n);
            let to = |m: Option<usize>| m.map_or(f64::INFINITY, |m| self.price(a, self.at(m)));
            [to(self.next(n, 0, true)), to(self.next(n, 1, true))]
        });
        each.collect()
    }

    fn at(&self, n: usize) -> Point2 {
        Point2::new(self.x[n % self.x.len()], self.y[n / self.x.len()])
    }

    fn node(&self, q: Point2) -> usize {
        let near = |v: &[Mm], c: Mm| {
            let all = (0..v.len()).min_by(|a, b| (v[*a] - c).abs().total_cmp(&(v[*b] - c).abs()));
            all.unwrap_or(0)
        };
        near(&self.y, q.y) * self.x.len() + near(&self.x, q.x)
    }

    /// The node beside another along x (0) or y (1).
    fn next(&self, n: usize, along: usize, on: bool) -> Option<usize> {
        let w = self.x.len();
        let (i, j) = (n % w, n / w);
        match (along, on) {
            (0, true) => (i + 1 < w).then_some(n + 1),
            (0, false) => (i > 0).then(|| n - 1),
            (_, true) => (j + 1 < self.y.len()).then_some(n + w),
            (_, false) => (j > 0).then(|| n - w),
        }
    }

    fn ground(&self, q: Point2) -> Ground {
        let any = |v: &[Ring]| v.iter().any(|r| r.has(q));
        if any(&self.shut) {
            return Ground::Shut;
        }
        if self.under {
            let in_it = any(&self.rooms) || any(&self.walls);
            return match in_it {
                true if self.beams.iter().any(|b| b.has(q) || b.beside(q, CLEAR)) => Ground::Wall,
                true => Ground::Beside,
                false => Ground::Shut,
            };
        }
        if any(&self.doors) {
            return Ground::Beside;
        }
        if any(&self.walls) {
            return Ground::Wall;
        }
        if any(&self.thin) {
            return Ground::Thin;
        }
        if self.runs == Runs::Duct && any(&self.rooms) {
            let mut all = self.walls.iter().chain(&self.thin);
            return match all.any(|w| w.beside(q, TOUCH)) {
                true => Ground::Touch,
                false => Ground::Beside,
            };
        }
        // between a shaft and the wall round it
        if self.risers.iter().any(|r| r.beside(q, CASED)) {
            return Ground::Beside;
        }
        match (
            any(&self.rooms),
            self.walls.iter().any(|w| w.beside(q, self.near)),
        ) {
            (false, _) => Ground::Shut,
            (_, true) => Ground::Beside,
            _ => Ground::Open,
        }
    }

    /// What lies on the way from one place to another, every [`STEP`].
    fn along(&self, a: Point2, b: Point2) -> impl Iterator<Item = Ground> + '_ {
        let long = (a.x - b.x).abs() + (a.y - b.y).abs();
        let n = (long / STEP).ceil().max(1.0) as usize;
        (0..n).map(move |i| {
            let t = (i as f64 + 0.5) / n as f64;
            self.ground(Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t))
        })
    }

    fn price(&self, a: Point2, b: Point2) -> f64 {
        let long = (a.x - b.x).abs() + (a.y - b.y).abs();
        let (mut n, mut sum) = (0.0, 0.0);
        for g in self.along(a, b) {
            n += 1.0;
            sum += match g {
                Ground::Beside => 1.0,
                Ground::Open => OPEN,
                Ground::Touch => HALF_IN,
                Ground::Wall => WALL,
                Ground::Thin => THIN,
                Ground::Shut => return f64::INFINITY,
            };
        }
        let on = |v: Mm, (c, d): (Mm, Mm)| v > c.min(d) - 1.0 && v < c.max(d) + 1.0;
        let mid = Point2::new(f64::midpoint(a.x, b.x), f64::midpoint(a.y, b.y));
        let lies = |c: &Point2, d: &Point2, by: Mm| match (a.y - b.y).abs() < 1.0 {
            true => (c.y - d.y).abs() < 1.0 && (c.y - a.y).abs() < by && on(mid.x, (c.x, d.x)),
            false => (c.x - d.x).abs() < 1.0 && (c.x - a.x).abs() < by && on(mid.y, (c.y, d.y)),
        };
        let beside = self.taken.iter().any(|(c, d)| lies(c, d, CLEAR - 1.0))
            || self.others.iter().any(|(c, d, by)| lies(c, d, *by));
        // the taps of a wall are all at its face: each kind of pipe keeps to its own line before it
        let face = !self.under
            && self.runs != Runs::Duct
            && !self.doors.iter().any(|r| r.has(mid))
            && self.walls.iter().any(|w| w.beside(mid, FACE));
        long * sum / n * if beside { OPEN } else { 1.0 } * if face { ALONG } else { 1.0 }
    }

    /// The cheapest way from any node of `from` to the first of `goals` it meets.
    fn find(&self, from: &HashMap<usize, Mm>, goals: &[usize]) -> Option<Vec<usize>> {
        let states = self.cost.len() * 2;
        let (mut best, mut back) = (vec![u64::MAX; states], vec![usize::MAX; states]);
        let mut heap = BinaryHeap::new();
        for (n, far) in from {
            let c = (far * BACK * UNIT).round() as u64;
            for d in 0..2 {
                best[n * 2 + d] = c;
                heap.push(Reverse((c, n * 2 + d)));
            }
        }
        while let Some(Reverse((c, s))) = heap.pop() {
            if c > best[s] {
                continue;
            }
            let (n, d) = (s / 2, s % 2);
            if goals.contains(&n) {
                let mut way = vec![n];
                let mut s = s;
                while back[s] != usize::MAX {
                    s = back[s];
                    way.push(s / 2);
                    // laid already from here
                    if from.contains_key(&(s / 2)) {
                        break;
                    }
                }
                way.reverse();
                return Some(way);
            }
            for along in 0..2 {
                for on in [true, false] {
                    let Some(m) = self.next(n, along, on) else {
                        continue;
                    };
                    let price = self.cost[if on { n } else { m }][along];
                    if price.is_infinite() {
                        continue;
                    }
                    let bend = if along == d { 0.0 } else { BEND };
                    let c = c + ((price + bend) * UNIT).round() as u64;
                    let t = m * 2 + along;
                    if c < best[t] {
                        best[t] = c;
                        back[t] = s;
                        heap.push(Reverse((c, t)));
                    }
                }
            }
        }
        None
    }

    /// Lays pipes from `root` to all of `to`: first what stands, then the nearest first.
    pub(crate) fn lay(&mut self, root: Point2, to: &[(usize, Point2, f64)]) -> Laid {
        self.cost = self.prices();
        let root = self.node(root);
        let mut left: Vec<(usize, usize, f64)> =
            to.iter().map(|t| (t.0, self.node(t.1), t.2)).collect();
        let mut run = Run::new(root);
        let old = self.stood.take();
        let sizes = old
            .as_ref()
            .map_or_else(HashMap::new, |s| self.keep(s, &mut run, &mut left));
        let stands = run.ways.len();
        let before = (run.clone(), left.clone());
        self.lay_on(&mut run, &mut left);
        let mut on = OnLevel {
            level: self.level.clone(),
            branches: Vec::new(),
            holes: 0,
            depth: 0.0,
            stood: 0.0,
        };
        let mut apart = None;
        if self.under && stands > 0 {
            let far = old.iter().flat_map(|s| s.far()).map(|x| x.1);
            on.stood = far.fold(0.0, Mm::max);
            // what would come in lower than the foot of what stands has a pipe of its own
            let own = run.deeper(stands, on.stood);
            if !own.is_empty() {
                let (kept, all) = before;
                let (mut its, rest): (Vec<_>, Vec<_>) =
                    all.into_iter().partition(|l| own.contains(&l.0));
                (run, left) = (kept, rest);
                self.lay_on(&mut run, &mut left);
                let taken = run.ways.iter().flat_map(|w| w.1.windows(2));
                self.taken = taken.map(|w| (self.at(w[0]), self.at(w[1]))).collect();
                self.cost = self.prices();
                let mut second = Run::new(root);
                self.lay_on(&mut second, &mut its);
                left.extend(its);
                apart = Some(second);
            }
        }
        let mut fed = run.fed.clone();
        self.legs(&run, &sizes, false, &mut on);
        if let Some(second) = apart {
            self.legs(&second, &HashMap::new(), true, &mut on);
            fed.extend(second.fed);
        }
        (on, fed, left.into_iter().map(|l| l.0).collect())
    }

    /// Goes on to the nearest of those left till no way leads to any.
    fn lay_on(&self, run: &mut Run, left: &mut Vec<(usize, usize, f64)>) {
        while !left.is_empty() {
            let goals: Vec<usize> = left.iter().map(|l| l.1).collect();
            let Some(way) = self.find(&run.laid, &goals) else {
                break;
            };
            let end = way[way.len() - 1];
            let k = left.iter().position(|l| l.1 == end).unwrap_or(0);
            let (who, _, its) = left.remove(k);
            run.take(self, who, its, way);
        }
    }

    /// Takes over the pipes that lie there to all that is still in its place. Returns the size of each
    /// piece of them.
    fn keep(
        &self,
        old: &OnLevel,
        run: &mut Run,
        left: &mut Vec<(usize, usize, f64)>,
    ) -> HashMap<(usize, usize), usize> {
        let mut sizes = HashMap::new();
        let mut before: HashMap<usize, usize> = HashMap::new();
        let root = run.root;
        for b in &old.branches {
            for l in &b.legs {
                let (mut n, end) = (self.node(l.a), self.node(l.b));
                let along = usize::from((l.a.x - l.b.x).abs() < 1.0);
                let on = if along == 0 {
                    l.b.x > l.a.x
                } else {
                    l.b.y > l.a.y
                };
                while n != end {
                    let Some(m) = self.next(n, along, on) else {
                        break;
                    };
                    if m != root {
                        before.entry(m).or_insert(n);
                    }
                    sizes.entry((n, m)).or_insert(l.size(self.medium));
                    n = m;
                }
            }
            let end = b.legs.last().map(|l| self.node(l.b));
            let Some(k) = left.iter().position(|l| Some(l.1) == end) else {
                continue;
            };
            // back to what is laid; not through what stands there now
            let mut way = vec![left[k].1];
            let mut n = left[k].1;
            while !run.laid.contains_key(&n) {
                match before.get(&n) {
                    Some(m) if way.len() <= before.len() && self.open(*m, n) => n = *m,
                    _ => break,
                }
                way.push(n);
            }
            if run.laid.contains_key(&n) {
                way.reverse();
                let (who, _, its) = left.remove(k);
                run.take(self, who, its, way);
            }
        }
        sizes
    }

    /// Whether a pipe can lie between two nodes beside each other.
    fn open(&self, a: usize, b: usize) -> bool {
        let n = a.min(b);
        self.cost[n][usize::from(a.max(b) - n >= self.x.len())].is_finite()
    }

    /// The ways of a run as legs, one for each load and size.
    fn legs(
        &self,
        run: &Run,
        sizes: &HashMap<(usize, usize), usize>,
        apart: bool,
        on: &mut OnLevel,
    ) {
        for (who, way) in &run.ways {
            let mut legs: Vec<Leg> = Vec::new();
            let mut wall = false;
            for w in way.windows(2) {
                let (a, b, watts) = (self.at(w[0]), self.at(w[1]), run.watts[&w[1]]);
                let has = sizes.get(&(w[0], w[1])).copied();
                for g in self.along(a, b) {
                    on.holes += usize::from(g == Ground::Wall && !wall);
                    wall = g == Ground::Wall;
                }
                match legs.last_mut() {
                    Some(l)
                        if (l.a.x == b.x || l.a.y == b.y) && l.watts == watts && l.has == has =>
                    {
                        l.b = b;
                    }
                    _ => legs.push(Leg { a, b, watts, has }),
                }
            }
            let off = way.first().and_then(|n| run.before.get(n)).map(|m| {
                let (a, b) = (self.at(*m), self.at(way[0]));
                let long = (a.x - b.x).abs() + (a.y - b.y).abs();
                Point2::new((b.x - a.x) / long, (b.y - a.y) / long)
            });
            if !legs.is_empty() {
                on.branches.push(Branch {
                    to: *who,
                    legs,
                    off,
                    up: 0.0,
                    apart,
                });
            }
        }
    }
}

/// Pipes laid from one place.
#[derive(Clone)]
struct Run {
    root: usize,
    /// Nodes with pipes: how far from the root they are, the one before each, and what goes there.
    laid: HashMap<usize, Mm>,
    before: HashMap<usize, usize>,
    watts: HashMap<usize, f64>,
    ways: Vec<(usize, Vec<usize>)>,
    fed: Vec<(usize, Mm)>,
}

impl Run {
    fn new(root: usize) -> Run {
        Run {
            root,
            laid: HashMap::from([(root, 0.0)]),
            before: HashMap::new(),
            watts: HashMap::new(),
            ways: Vec::new(),
            fed: Vec::new(),
        }
    }

    /// One more way, from a node with pipes.
    fn take(&mut self, f: &Floor, who: usize, its: f64, way: Vec<usize>) {
        let end = way[way.len() - 1];
        for w in way.windows(2) {
            let (a, b) = (f.at(w[0]), f.at(w[1]));
            let far = self.laid[&w[0]] + (a.x - b.x).abs() + (a.y - b.y).abs();
            self.laid.entry(w[1]).or_insert(far);
            self.before.entry(w[1]).or_insert(w[0]);
        }
        let mut n = end;
        loop {
            *self.watts.entry(n).or_insert(0.0) += its;
            match self.before.get(&n) {
                Some(m) => n = *m,
                None => break,
            }
        }
        self.fed.push((who, self.laid[&end]));
        self.ways.push((who, way));
    }

    /// Whom the ways after the first `stands` lead to that are farther than `most`, with all that
    /// branch off the same new pipe.
    fn deeper(&self, stands: usize, most: Mm) -> Vec<usize> {
        let mut of: HashMap<usize, usize> = HashMap::new();
        let mut each: Vec<(usize, bool, Vec<usize>)> = Vec::new();
        for ((who, way), (_, far)) in self.ways.iter().zip(&self.fed).skip(stands) {
            let k = match of.get(&way[0]) {
                Some(k) => *k,
                None => {
                    each.push((each.len(), false, Vec::new()));
                    each.len() - 1
                }
            };
            for n in &way[1..] {
                of.entry(*n).or_insert(k);
            }
            each[k].1 |= *far > most + 0.5;
            each[k].2.push(*who);
        }
        let low = each.into_iter().filter(|x| x.1);
        low.flat_map(|x| x.2).collect()
    }
}
