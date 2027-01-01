// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plot and every floor on one raster, and the ways over them with the fewest bars.

use crate::{Bar, CLEAR, LEAF, LONG, Way, slope};
use bimowl_core::math::Exact;
use bimowl_core::model::{Descent, ElementData, Kind, Look, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::terraces::paths;
use bimowl_geom::{Geometry, Prism, Profile};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// Side of a cell, wider where all floors together have more than `CELLS`.
const CELL: Mm = 100.0;
const CELLS: f64 = 6_000_000.0;
/// The middle of a chair keeps so far from what stands: half its width, less half a cell.
const KEEP: Mm = 300.0;
/// A body lower than this is rolled over, one that begins higher is overhead.
pub(crate) const HEAD: Mm = 1700.0;
/// Ground farther from a floor than this has no door to it.
const NEAR: Mm = 1500.0;
/// So far out of a floor one stands before its doors.
const APRON: usize = 6;
/// Round a building without a plot.
const ROUND: Mm = 2000.0;

const SHUT: u8 = 0;
const SLIM: u8 = 1;
const WIDE: u8 = 2;

struct Raster {
    lo: Point2,
    cell: Mm,
    nx: usize,
    ny: usize,
}

impl Raster {
    fn middle(&self, c: usize) -> Point2 {
        let (i, j) = ((c % self.nx) as f64 + 0.5, (c / self.nx) as f64 + 0.5);
        Point2::new(self.lo.x + i * self.cell, self.lo.y + j * self.cell)
    }

    fn at(&self, q: Point2) -> Option<usize> {
        let (i, j) = ((q.x - self.lo.x) / self.cell, (q.y - self.lo.y) / self.cell);
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.nx && (j as usize) < self.ny)
            .then(|| j as usize * self.nx + i as usize)
    }

    /// The cells whose middle lies in a ring.
    fn within(&self, r: &[Point2]) -> Vec<usize> {
        let ends = |f: fn(&Point2) -> f64, lo: Mm, n: usize| {
            let all = || r.iter().map(|q| (f(q) - lo) / self.cell);
            let (a, b) = (
                all().fold(f64::MAX, f64::min),
                all().fold(f64::MIN, f64::max),
            );
            a.max(0.0) as usize..(b.max(0.0).ceil() as usize).min(n)
        };
        let (x, y) = (
            ends(|q| q.x, self.lo.x, self.nx),
            ends(|q| q.y, self.lo.y, self.ny),
        );
        y.flat_map(|j| x.clone().map(move |i| j * self.nx + i))
            .filter(|c| inside(self.middle(*c), r))
            .collect()
    }

    /// The same, and those its edge runs through: a thin body may miss every middle.
    fn touched(&self, r: &[Point2]) -> Vec<usize> {
        let mut out = self.within(r);
        for k in 0..r.len() {
            let (a, b) = (r[k], r[(k + 1) % r.len()]);
            let n = ((b.x - a.x).hypotenuse(b.y - a.y) / (self.cell / 3.0)).ceil();
            let n = n.max(1.0) as usize;
            out.extend((0..=n).filter_map(|j| {
                let t = j as f64 / n as f64;
                self.at(Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t))
            }));
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    fn beside(&self, c: usize) -> impl Iterator<Item = usize> + use<> {
        let (i, j, nx) = (c % self.nx, c / self.nx, self.nx);
        [
            (i > 0).then(|| c - 1),
            (i + 1 < nx).then(|| c + 1),
            (j > 0).then(|| c.wrapping_sub(nx)),
            (j + 1 < self.ny).then(|| c + nx),
        ]
        .into_iter()
        .flatten()
    }
}

/// The plot, or a floor.
struct Layer {
    /// Height of each cell; not a number where nobody stands.
    z: Vec<f32>,
    free: Vec<u8>,
    /// What one meets on entering a cell, by its number from 1; 0: nothing.
    mark: Vec<u16>,
    /// Whether one goes on to the plot, or from it, in the same cell.
    plot: Vec<bool>,
    /// A wall, a column or a railing, no hole.
    solid: Vec<bool>,
}

/// From a cell of a layer up or down to the same cell of others.
type Joins = HashMap<(usize, usize), Vec<usize>>;

/// The bars to a cell, by the last of them: its number, and the place of those before it, from 1.
type Chains = Vec<(u16, u32)>;
/// How many bars a cell has before it, and its place in the chains; 0: none.
type Best = Vec<Vec<(u8, u32)>>;

/// The fewest bars to each cell of each layer, and which.
pub struct Found<'a> {
    p: &'a Project,
    g: &'a Geometry,
    raster: Raster,
    bars: Vec<Bar>,
    chains: Chains,
    layers: Best,
    floors: Vec<Layer>,
    joins: Joins,
}

const NEVER: u8 = u8::MAX;

impl Found<'_> {
    /// The best way into a room of a level.
    pub fn room(&self, level: usize, room: usize) -> Way {
        let all = &self.layers[level + 1];
        let mut best = (NEVER, 0);
        for s in &self.g.items[room].solids {
            for c in self.raster.within(&ring(&s.profile)) {
                if all[c].0 < best.0 {
                    best = all[c];
                }
            }
        }
        debug_assert!(self.p.levels.len() + 1 == self.layers.len());
        match best {
            (0, _) => Way::Free,
            (NEVER, _) => Way::Closed,
            (_, mut at) => {
                let mut all: Vec<Bar> = Vec::new();
                while at > 0 {
                    let (b, before) = self.chains[at as usize - 1];
                    all.insert(0, self.bars[usize::from(b) - 1]);
                    at = before;
                }
                let twice = all.clone();
                let mut k = 0..;
                all.retain(|b| !twice[..k.next().unwrap_or(0)].contains(b));
                Way::Barred(all)
            }
        }
    }
}

impl Found<'_> {
    /// The nearest lift of a level, the metres to it and the way, from one of these rings and over none
    /// of the others, without a bar.
    pub fn to_lift(
        &self,
        level: usize,
        own: &[Point2],
        (shut, me): (&[Vec<Point2>], usize),
    ) -> Option<(usize, f64, Vec<Point2>)> {
        let (r, here) = (&self.raster, &self.floors[level + 1]);
        let mut open: Vec<bool> = (0..r.nx * r.ny)
            .map(|c| here.free[c] == WIDE && here.mark[c] == 0)
            .collect();
        for (k, s) in shut.iter().enumerate() {
            if k != me {
                for c in r.within(s) {
                    open[c] = false;
                }
            }
        }
        let tree = Tree::from(r, &open, &r.within(own));
        let name = &self.p.levels[level].name;
        let mut best: Option<(u32, usize, usize)> = None;
        for (i, e) in self.p.elements.iter().enumerate() {
            let ElementData::Lift(x) = &e.data else {
                continue;
            };
            let Some(s) = self.p.shaft(x) else { continue };
            if !s.levels.contains(name) || x.passes.contains(name) {
                continue;
            }
            for c in r.within(&s.outline(self.p)) {
                let now = (tree.far[c], i, c);
                if now.0 < u32::MAX && best.is_none_or(|b| now < b) {
                    best = Some(now);
                }
            }
        }
        let (far, lift, c) = best?;
        let metres = f64::from(far) / 1000.0 * r.cell / 1000.0;
        Some((lift, metres, tree.way(r, c)))
    }

    /// The ways from where one comes onto a level into each of these rooms.
    pub fn rooms_from_entry(&self, level: usize, rooms: &[usize]) -> Vec<(usize, Vec<Point2>)> {
        let (r, l) = (&self.raster, level + 1);
        let n = r.nx * r.ny;
        let open: Vec<bool> = (0..n).map(|c| self.layers[l][c].0 == 0).collect();
        let doors = (0..n).filter(|c| open[*c] && self.floors[l].plot[*c]);
        let mut from: Vec<usize> = doors.filter(|c| self.layers[0][*c].0 == 0).collect();
        if from.is_empty() {
            // by a lift or a ramp
            let joined = |c: &usize| {
                let to = self.joins.get(&(l, *c));
                open[*c] && to.is_some_and(|all| all.iter().any(|m| self.layers[*m][*c].0 == 0))
            };
            from = (0..n).filter(joined).collect();
        }
        let tree = Tree::from(r, &open, &from);
        let way = |i: &usize| {
            let solids = &self.g.items[*i].solids;
            let m = mean(&ring(&solids.first()?.profile));
            let far = |c: usize| {
                let q = r.middle(c);
                (q.x - m.x).hypotenuse(q.y - m.y)
            };
            let cells = solids.iter().flat_map(|s| r.within(&ring(&s.profile)));
            let at = (cells.filter(|c| tree.far[*c] < u32::MAX))
                .min_by(|a, b| far(*a).total_cmp(&far(*b)).then(a.cmp(b)))?;
            Some((*i, tree.way(r, at)))
        };
        rooms.iter().filter_map(way).collect()
    }
}

/// The shortest ways from some cells to all others, straight on or across.
struct Tree {
    /// Thousandths of a cell.
    far: Vec<u32>,
    before: Vec<u32>,
}

impl Tree {
    fn from(r: &Raster, open: &[bool], starts: &[usize]) -> Tree {
        let n = open.len();
        let mut t = Tree {
            far: vec![u32::MAX; n],
            before: vec![u32::MAX; n],
        };
        let mut next = BinaryHeap::new();
        for c in starts.iter().copied().filter(|c| open[*c]) {
            t.far[c] = 0;
            next.push(Reverse((0u32, c)));
        }
        while let Some(Reverse((far, c))) = next.pop() {
            if far > t.far[c] {
                continue;
            }
            for side in r.beside(c).filter(|k| open[*k]) {
                // over a corner only where both cells beside it are free
                let across = r.beside(side).filter(|k| {
                    let (i, j) = (k % r.nx, k / r.nx);
                    let other = match side / r.nx == c / r.nx {
                        true => j * r.nx + c % r.nx,
                        false => (c / r.nx) * r.nx + i,
                    };
                    i != c % r.nx && j != c / r.nx && open[*k] && open[other]
                });
                for (k, step) in std::iter::once((side, 1000)).chain(across.map(|k| (k, 1414))) {
                    if far + step < t.far[k] {
                        t.far[k] = far + step;
                        t.before[k] = c as u32;
                        next.push(Reverse((far + step, k)));
                    }
                }
            }
        }
        t
    }

    /// The way to a cell, without the points that lie nearly in line.
    fn way(&self, r: &Raster, to: usize) -> Vec<Point2> {
        let mut all = vec![r.middle(to)];
        let mut c = to;
        while self.before[c] != u32::MAX {
            c = self.before[c] as usize;
            all.push(r.middle(c));
        }
        all.reverse();
        plain(&all, r.cell)
    }
}

/// A line without the points less than `off` beside it.
fn plain(all: &[Point2], off: Mm) -> Vec<Point2> {
    let (Some(a), Some(b)) = (all.first(), all.last()) else {
        return Vec::new();
    };
    let l = (b.x - a.x).hypotenuse(b.y - a.y);
    let beside = |q: &Point2| match l < 1e-6 {
        true => (q.x - a.x).hypotenuse(q.y - a.y),
        false => ((q.x - a.x) * (b.y - a.y) - (q.y - a.y) * (b.x - a.x)).abs() / l,
    };
    let most = (all.iter().enumerate()).max_by(|x, y| beside(x.1).total_cmp(&beside(y.1)));
    match most {
        Some((k, q)) if k > 0 && k + 1 < all.len() && beside(q) > off => {
            let mut out = plain(&all[..=k], off);
            out.pop();
            out.extend(plain(&all[k..], off));
            out
        }
        _ => vec![*a, *b],
    }
}

/// Whether a chair goes into the car of a lift, and through its door.
fn takes(p: &Project, name: &str) -> bool {
    let Some(t) = p.types.lift.get(name) else {
        return true;
    };
    let (slim, long) = (t.width.min(t.depth), t.width.max(t.depth));
    let door = p.types.door.get(&t.door).map(|d| d.width);
    slim >= CLEAR && long >= LONG && door.is_none_or(|w| w >= CLEAR)
}

/// The size of a door from jamb to jamb, of one that slides what opens.
pub fn door(p: &Project, i: usize) -> Option<Mm> {
    let ElementData::Door(d) = &p.elements[i].data else {
        return None;
    };
    p.types.door.get(&d.door_type).map(|t| t.passage())
}

pub(crate) fn ring(f: &Profile) -> Vec<Point2> {
    match f {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => (0..16)
            .map(|k| {
                let a = f64::from(k) * std::f64::consts::TAU / 16.0;
                Point2::new(center.x + radius * a.cosine(), center.y + radius * a.sine())
            })
            .collect(),
    }
}

fn holes(f: &Profile) -> &[Vec<Point2>] {
    match f {
        Profile::Polygon { holes, .. } => holes,
        Profile::Circle { .. } => &[],
    }
}

/// What a wall leaves open from the floor up.
fn gate(v: &Prism, z: Mm) -> bool {
    v.z0 <= z + 30.0 && v.z1 >= z + HEAD
}

fn stops(s: &Prism, z: Mm) -> bool {
    s.z0 < z + HEAD && s.z1 > z + 30.0
}

pub fn ways<'a>(p: &'a Project, g: &'a Geometry, step: Mm) -> Found<'a> {
    let raster = raster(p, g);
    let n = raster.nx * raster.ny;
    let mut bars: Vec<Bar> = Vec::new();
    let out = outside(p, g, &raster, &mut bars);
    let mut layers = vec![out];
    for l in 0..p.levels.len() {
        let next = floor(p, g, l, (&raster, &layers[0]), &mut bars, step);
        layers.push(next);
    }
    let joins = climbs(p, g, &raster, &mut layers, &mut bars);
    let (best, chains) = search(p, &raster, (&layers, &joins), &mut bars, step);
    debug_assert!(best.iter().all(|b| b.len() == n));
    Found {
        p,
        g,
        raster,
        bars,
        chains,
        layers: best,
        floors: layers,
        joins,
    }
}

fn raster(p: &Project, g: &Geometry) -> Raster {
    let slabs = g.items.iter().filter(|it| it.kind == Kind::Slab);
    let all: Vec<Point2> = slabs
        .flat_map(|it| &it.solids)
        .flat_map(|s| ring(&s.profile))
        .collect();
    let end = |f: fn(f64, f64) -> f64, from: f64| {
        all.iter().fold(Point2::new(from, from), |a, q| {
            Point2::new(f(a.x, q.x), f(a.y, q.y))
        })
    };
    let (lo, hi) = (end(f64::min, f64::MAX), end(f64::max, f64::MIN));
    let (mut lo, mut hi) = match all.is_empty() {
        true => (Point2::new(0.0, 0.0), Point2::new(0.0, 0.0)),
        false => (
            Point2::new(lo.x - ROUND, lo.y - ROUND),
            Point2::new(hi.x + ROUND, hi.y + ROUND),
        ),
    };
    if let Some((a, b)) = p.plot() {
        lo = Point2::new(lo.x.min(a.x), lo.y.min(a.y));
        hi = Point2::new(hi.x.max(b.x), hi.y.max(b.y));
    }
    let size = (hi.x - lo.x) * (hi.y - lo.y) * (p.levels.len() + 1) as f64;
    let cell = CELL.max((size / CELLS).sqrt());
    Raster {
        lo,
        cell,
        nx: ((hi.x - lo.x) / cell).ceil() as usize + 1,
        ny: ((hi.y - lo.y) / cell).ceil() as usize + 1,
    }
}

fn bar(bars: &mut Vec<Bar>, b: Bar) -> u16 {
    let at = bars.iter().position(|x| *x == b).unwrap_or_else(|| {
        bars.push(b);
        bars.len() - 1
    });
    u16::try_from(at + 1).unwrap_or(u16::MAX)
}

/// Ground, paving with its steps and drives.
fn outside(p: &Project, g: &Geometry, r: &Raster, bars: &mut Vec<Bar>) -> Layer {
    let n = r.nx * r.ny;
    let mut out = Layer {
        z: (0..n).map(|c| p.earth(r.middle(c)) as f32).collect(),
        free: vec![WIDE; n],
        mark: vec![0; n],
        plot: vec![false; n],
        solid: Vec::new(),
    };
    let lie = p.lie().map_or(0.0, |(_, k)| k.x.hypotenuse(k.y) * 100.0);
    if lie > slope(p) {
        out.mark = vec![bar(bars, Bar::Steep(tenth(lie))); n];
    }
    for x in &p.site.patches {
        let (Some((a, b)), Some(top)) = (p.patch(x), p.patch_top(x)) else {
            continue;
        };
        for c in r.within(&[a, Point2::new(b.x, a.y), b, Point2::new(a.x, b.y)]) {
            out.z[c] = if x.rim.is_some() {
                f32::NAN
            } else {
                top as f32
            };
            out.mark[c] = 0;
        }
        for (kind, _, w) in paths(p, x) {
            let steep = w.slope();
            let mark = match kind != Descent::Steps && steep > slope(p) + 0.01 {
                true => bar(bars, Bar::Steep(tenth(steep))),
                false => 0,
            };
            for c in r.within(&w.ring((0.0, w.width), (-1.0, w.reach() + 1.0))) {
                let q = r.middle(c);
                let far = (q.x - w.corner.x) * w.out.x + (q.y - w.corner.y) * w.out.y;
                out.z[c] = w.height(far) as f32;
                out.mark[c] = mark;
            }
        }
    }
    let mut shut = vec![false; n];
    let (low, high) = (out.z.iter()).fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(*z), b.max(*z)));
    let (low, high) = (Mm::from(low), Mm::from(high));
    for it in &g.items {
        let body = matches!(
            it.kind,
            Kind::Wall | Kind::Column | Kind::Railing | Kind::Stair | Kind::Ramp
        );
        if !body {
            continue;
        }
        let gates: Vec<(&Prism, Vec<Point2>)> =
            it.voids.iter().map(|v| (v, ring(&v.profile))).collect();
        let near = |s: &&Prism| s.z0 < high + HEAD && s.z1 > low;
        for s in it.solids.iter().filter(near) {
            for c in r.touched(&ring(&s.profile)) {
                let (z, q) = (Mm::from(out.z[c]), r.middle(c));
                let free = || gates.iter().any(|(v, own)| gate(v, z) && open(r, own, q));
                if stops(s, z) && !free() {
                    shut[c] = true;
                }
            }
        }
    }
    for c in 0..n {
        if out.z[c].is_nan() {
            shut[c] = true;
        }
    }
    keep(r, &shut, &mut out.free);
    // where a floor lies one is on that, not on the earth under it
    for s in (g.items.iter().filter(|it| it.kind == Kind::Slab)).flat_map(|it| &it.solids) {
        for c in r.within(&ring(&s.profile)) {
            let z = Mm::from(out.z[c]);
            if s.z0 < z + HEAD && s.z1 > z - 50.0 {
                out.free[c] = SHUT;
            }
        }
    }
    out
}

fn tenth(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// Whether a place is in an opening, or a cell beside it: bodies shut the cells their edge runs through.
fn open(r: &Raster, own: &[Point2], q: Point2) -> bool {
    let near = |by: Mm| {
        let all = [(by, 0.0), (-by, 0.0), (0.0, by), (0.0, -by)];
        (all.iter()).any(|(x, y)| inside(Point2::new(q.x + x, q.y + y), own))
    };
    // half a cell too, for an opening as thin as a cell
    inside(q, own) || near(0.6 * r.cell) || near(r.cell)
}

/// Where the middle of a chair may be: away from all that is shut.
fn keep(r: &Raster, shut: &[bool], free: &mut [u8]) {
    let round = (KEEP / r.cell).ceil() as isize;
    let near: Vec<(isize, isize)> = (-round..=round)
        .flat_map(|y| (-round..=round).map(move |x| (x, y)))
        .filter(|(x, y)| ((x * x + y * y) as f64).sqrt() * r.cell < KEEP)
        .collect();
    for c in (0..shut.len()).filter(|c| shut[*c]) {
        free[c] = SHUT;
        // what lies amid others keeps nothing off that they do not
        if r.beside(c).all(|n| shut[n]) {
            continue;
        }
        let (i, j) = ((c % r.nx) as isize, (c / r.nx) as isize);
        for (x, y) in &near {
            let (x, y) = (i + x, j + y);
            if x < 0 || y < 0 || x >= r.nx as isize || y >= r.ny as isize {
                continue;
            }
            let k = y as usize * r.nx + x as usize;
            free[k] = free[k].min(if shut[k] { SHUT } else { SLIM });
        }
    }
}

/// A level: its slabs, the ground before its doors, and what stands there.
fn floor(
    p: &Project,
    g: &Geometry,
    l: usize,
    (r, out): (&Raster, &Layer),
    bars: &mut Vec<Bar>,
    step: Mm,
) -> Layer {
    let n = r.nx * r.ny;
    let level = &p.levels[l];
    let z = level.elevation;
    let mut floor = vec![false; n];
    let here = || {
        let all = p.numbered_on(&level.name);
        all.map(|(i, _)| (i, &g.items[i]))
    };
    for (_, it) in here().filter(|x| x.1.kind == Kind::Slab) {
        for s in it.solids.iter().filter(|s| (s.z1 - z).abs() <= NEAR / 5.0) {
            for c in r.within(&ring(&s.profile)) {
                let q = r.middle(c);
                floor[c] |= !holes(&s.profile).iter().any(|h| inside(q, h));
            }
        }
    }
    let mut made = Layer {
        z: vec![z as f32; n],
        free: vec![SHUT; n],
        mark: vec![0; n],
        plot: vec![false; n],
        solid: Vec::new(),
    };
    for c in (0..n).filter(|c| floor[*c]) {
        made.free[c] = WIDE;
    }
    // the ground before it, where one stands outside a door
    let mut edge: Vec<usize> = (0..n).filter(|c| floor[*c]).collect();
    let doors: Vec<(usize, Point2)> = here()
        .filter(|x| x.1.kind == Kind::Door)
        .filter_map(|(i, it)| Some((i, mean(&ring(&it.solids.first()?.profile)))))
        .collect();
    for _ in 0..APRON {
        let mut next = Vec::new();
        for c in edge.iter().flat_map(|c| r.beside(*c)) {
            let dz = Mm::from(out.z[c]) - z;
            if made.free[c] != SHUT || dz.is_nan() || dz.abs() > NEAR {
                continue;
            }
            made.free[c] = WIDE;
            if dz.abs() > step + 1e-3 {
                made.mark[c] = bar(
                    bars,
                    Bar::Step(dz.abs().round(), nearest(&doors, r.middle(c))),
                );
            }
            // in the door itself the plot ends at the sill
            made.plot[c] = out.free[c] != SHUT;
            next.push(c);
        }
        edge = next;
    }
    let mut shut = vec![false; n];
    let stands = g.items.iter().filter(|it| {
        matches!(it.kind, Kind::Wall | Kind::Column | Kind::Railing) && !it.solids.is_empty()
    });
    for it in stands {
        if !it.solids.iter().any(|s| stops(s, z)) {
            continue;
        }
        let gates = it.voids.iter().filter(|v| gate(v, z));
        let gates: Vec<Vec<Point2>> = gates.map(|v| ring(&v.profile)).collect();
        for s in it.solids.iter().filter(|s| stops(s, z)) {
            for c in r.touched(&ring(&s.profile)) {
                let q = r.middle(c);
                shut[c] |= !gates.iter().any(|v| open(r, v, q));
            }
        }
    }
    keep(r, &shut, &mut made.free);
    for (i, it) in here().filter(|x| x.1.kind == Kind::Door) {
        if door(p, i).is_none_or(|w| w - LEAF >= CLEAR) {
            continue;
        }
        let b = bar(bars, Bar::Door(i));
        for s in &it.solids {
            for c in r.touched(&ring(&s.profile)) {
                if !shut[c] {
                    made.free[c] = made.free[c].max(SLIM);
                    made.mark[c] = b;
                }
            }
        }
    }
    made.solid = shut;
    made
}

fn mean(r: &[Point2]) -> Point2 {
    let n = r.len().max(1) as f64;
    let s = r.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
    Point2::new(s.0 / n, s.1 / n)
}

fn nearest(doors: &[(usize, Point2)], q: Point2) -> Option<usize> {
    let far = |d: &Point2| (d.x - q.x).hypotenuse(d.y - q.y);
    let near = doors.iter().filter(|d| far(&d.1) < 3000.0);
    near.min_by(|a, b| far(&a.1).total_cmp(&far(&b.1)))
        .map(|d| d.0)
}

/// Lifts, ramps and stairs join floors.
fn climbs(
    p: &Project,
    g: &Geometry,
    r: &Raster,
    layers: &mut [Layer],
    bars: &mut Vec<Bar>,
) -> Joins {
    let mut joins = Joins::new();
    let number = |name: &str| p.levels.iter().position(|l| l.name == name).map(|l| l + 1);
    let mut lifted: Vec<&str> = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Lift(x) = &e.data else {
            continue;
        };
        if lifted.contains(&x.shaft.as_str()) {
            continue;
        }
        // the best car of a shaft counts
        let fits = |x: &bimowl_core::model::Lift| takes(p, &x.lift_type);
        let others = p.elements.iter().any(|o| match &o.data {
            ElementData::Lift(y) => y.shaft == x.shaft && fits(y),
            _ => false,
        });
        let mark = match others {
            true => 0,
            false => bar(bars, Bar::Lift(i)),
        };
        lifted.push(&x.shaft);
        let Some(s) = p.shaft(x) else { continue };
        let stops: Vec<usize> = (s.levels.iter())
            .filter(|l| !x.passes.contains(l))
            .filter_map(|l| number(l))
            .collect();
        join(r, (layers, &mut joins), &stops, &s.outline(p), mark);
    }
    for (i, e) in p.elements.iter().enumerate() {
        let (to, mark) = match &e.data {
            ElementData::Stair(x) => (&x.to_level, bar(bars, Bar::Stair(i))),
            ElementData::Ramp(x) => {
                let steep = g.items[i].slope.as_ref().map_or(0.0, |s| s.percent());
                let mark = match steep > slope(p) + 0.01 {
                    true => bar(bars, Bar::Ramp(i, tenth(steep))),
                    false => 0,
                };
                (&x.to_level, mark)
            }
            _ => continue,
        };
        let (Some(a), Some(b)) = (number(&e.level), number(to)) else {
            continue;
        };
        for s in &g.items[i].solids {
            join(r, (layers, &mut joins), &[a, b], &ring(&s.profile), mark);
        }
    }
    joins
}

/// One goes from each of these layers to the next within a ring.
fn join(
    r: &Raster,
    (layers, joins): (&mut [Layer], &mut Joins),
    stops: &[usize],
    ring: &[Point2],
    mark: u16,
) {
    let own = r.within(ring);
    // a hole is a little larger than what stands in it
    let mut rim: Vec<usize> = own.clone();
    for _ in 0..3 {
        let more: Vec<usize> = rim.iter().flat_map(|c| r.beside(*c)).collect();
        rim.extend(more);
        rim.sort_unstable();
        rim.dedup();
    }
    for l in stops {
        let at = &mut layers[*l];
        for c in rim.iter().filter(|c| !at.solid[**c]) {
            if at.free[*c] == SHUT {
                at.free[*c] = WIDE;
                at.mark[*c] = mark;
            }
        }
    }
    for c in own {
        for l in stops {
            layers[*l].free[c] = WIDE;
            layers[*l].mark[c] = mark;
        }
        for w in stops.windows(2) {
            for (a, b) in [(w[0], w[1]), (w[1], w[0])] {
                let to = joins.entry((a, c)).or_default();
                if !to.contains(&b) {
                    to.push(b);
                }
            }
        }
    }
}

/// The fewest bars from the street to every cell.
fn search(
    p: &Project,
    r: &Raster,
    (layers, joins): (&[Layer], &Joins),
    bars: &mut Vec<Bar>,
    step: Mm,
) -> (Best, Chains) {
    let n = r.nx * r.ny;
    let mut best = vec![vec![(NEVER, 0u32); n]; layers.len()];
    let mut chains = Chains::new();
    let mut known: HashMap<(u16, u32), u32> = HashMap::new();
    let mut next: VecDeque<(usize, usize, u8, u32)> = VecDeque::new();
    for c in street(p, r) {
        if layers[0].free[c] == WIDE {
            best[0][c] = (0, 0);
            next.push_back((0, c, 0, 0));
        }
    }
    while let Some((l, c, cost, chain)) = next.pop_front() {
        if best[l][c] != (cost, chain) {
            continue;
        }
        let here = &layers[l];
        let beside = r.beside(c).map(|k| (l, k));
        let plot = (l > 0 && here.plot[c]).then_some((0, c));
        let floors = (1..layers.len()).filter(|m| l == 0 && layers[*m].plot[c]);
        let joined = joins.get(&(l, c)).into_iter().flatten();
        let to: Vec<(usize, usize)> = (beside.chain(plot))
            .chain(floors.chain(joined.copied()).map(|m| (m, c)))
            .collect();
        for (m, k) in to {
            let there = &layers[m];
            if there.free[k] == SHUT || best[m][k].0 <= cost {
                continue;
            }
            let mark = there.mark[k];
            let rise = Mm::from((there.z[k] - here.z[c]).abs());
            let met = if mark != 0 && mark != here.mark[c] {
                Some(mark)
            } else if m == 0 && l == 0 && rise > step + 1e-3 {
                Some(0)
            } else if there.free[k] == SLIM && here.free[c] == WIDE && mark == 0 {
                Some(u16::MAX)
            } else {
                None
            };
            let b = match met {
                None => 0,
                Some(_) if cost + 1 >= best[m][k].0 || cost + 1 == NEVER => continue,
                Some(0) => bar(bars, Bar::Step(rise.round(), None)),
                Some(u16::MAX) => bar(
                    bars,
                    Bar::Tight(m.saturating_sub(1), crossing(p, r.middle(k))),
                ),
                Some(b) => b,
            };
            let now = match b {
                0 => (cost, chain),
                _ => {
                    let at = known.entry((b, chain)).or_insert_with(|| {
                        chains.push((b, chain));
                        chains.len() as u32
                    });
                    (cost + 1, *at)
                }
            };
            best[m][k] = now;
            match met {
                None => next.push_front((m, k, now.0, now.1)),
                Some(_) => next.push_back((m, k, now.0, now.1)),
            }
        }
    }
    (best, chains)
}

/// The crossing of axes nearest to a place, so that gaps near one are told once.
fn crossing(p: &Project, q: Point2) -> Point2 {
    let all = p.grid.intersections();
    let at = all.filter_map(|x| p.grid.point(&x));
    let far = |a: &Point2| (a.x - q.x).hypotenuse(a.y - q.y);
    at.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(q)
}

/// The cells along the streets, else all round.
fn street(p: &Project, r: &Raster) -> Vec<usize> {
    let (last, up) = (r.nx * r.ny, r.nx);
    let sides: Vec<Look> = match p.site.streets.is_empty() {
        true => Look::ALL.to_vec(),
        false => p.site.streets.iter().map(|s| s.side).collect(),
    };
    let side = |s: &Look| -> Vec<usize> {
        match s {
            Look::South => (0..up).collect(),
            Look::North => (last - up..last).collect(),
            Look::West => (0..last).step_by(up).collect(),
            Look::East => (up - 1..last).step_by(up).collect(),
        }
    };
    sides.iter().flat_map(side).collect()
}
