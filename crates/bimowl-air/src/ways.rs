// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Ways of the air that goes out: from the ceiling of each room without enough window to its shaft, under
//! the ceiling over doors or through walls that are not of concrete, one duct where they meet; and up the shaft with
//! what all levels bring. Round ducts, sized by speed alone: a first estimate.

use crate::{Room, rooms};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Kind, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};
use bimowl_pipes::{Cables, OUT, Wired};
use std::collections::{BTreeMap, HashMap};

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

/// The ducts of one level to one shaft.
#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    pub shaft: usize,
    pub level: String,
    pub legs: Vec<Leg>,
    /// The rooms it takes air from, and how far each is from the shaft; `None`: no way.
    pub from: Vec<(usize, Option<Mm>)>,
    /// Where the air leaves each of them.
    grilles: Vec<Point2>,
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

/// What goes up in a shaft: from each level to the next one, or out.
#[derive(Debug, Clone, PartialEq)]
pub struct Stack {
    pub shaft: usize,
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
}

/// The ways of all rooms with a `rule room extract` that have no window and no duct of their own.
pub fn ways(p: &Project, g: &Geometry) -> Ways {
    let mut rules = p.rules.iter().filter(|r| r.kind == Kind::Duct);
    let speed = rules.find_map(|r| r.max.filter(|_| r.measure == "speed" && r.types.is_empty()));
    let mut out = Ways {
        speed: speed.unwrap_or(SPEED),
        ..Ways::default()
    };
    let all = rooms(p, g);
    let mut each: BTreeMap<(usize, usize), Vec<(&Room, f64)>> = BTreeMap::new();
    for r in all.iter().filter(|r| !r.aired() && r.duct.is_none()) {
        let level = p
            .levels
            .iter()
            .position(|l| l.name == p.elements[r.room].level);
        if let (Some((shaft, _)), Some(flow), Some(l)) = (r.riser(), r.extract, level) {
            each.entry((shaft, l)).or_default().push((r, flow));
        }
    }
    let lamps = match each.is_empty() {
        true => Vec::new(),
        false => bimowl_points::points(p, g).points,
    };
    // storeys are often alike: their ways are found once
    let mut known: HashMap<Vec<u64>, Wired> = HashMap::new();
    for ((shaft, l), from) in &each {
        let level = &p.levels[*l].name;
        let root = middle(&p.shafts[*shaft].outline(p));
        let to: Vec<Point2> = (from.iter())
            .map(|(r, _)| {
                let here = lamps.iter().filter(|x| x.room == r.room);
                above(g, r.room, root, &hung(p, g, here))
            })
            .collect();
        let mut lattice = Cables::ducts(p, g, level, root, &to);
        let mut key = lattice.key();
        key.extend(
            to.iter()
                .chain([&root])
                .flat_map(|q| [q.x.to_bits(), q.y.to_bits()]),
        );
        let wired = known.entry(key).or_insert_with(|| lattice.lay(root, &to));
        let ends: Vec<(Point2, f64)> = (to.iter().zip(from).zip(&wired.far))
            .filter(|x| x.1.is_some())
            .map(|((q, r), _)| (*q, r.1))
            .collect();
        out.floors.push(Floor {
            shaft: *shaft,
            level: level.clone(),
            legs: legs(root, &wired.branches, &ends),
            from: from
                .iter()
                .map(|(r, _)| r.room)
                .zip(wired.far.iter().copied())
                .collect(),
            grilles: to,
        });
    }
    let mut shafts: Vec<usize> = each.keys().map(|k| k.0).collect();
    shafts.dedup();
    for shaft in shafts {
        let brings = |l: usize| -> f64 {
            let here = each.get(&(shaft, l));
            here.map_or(0.0, |v| v.iter().map(|x| x.1).sum())
        };
        let opens = |l: &usize| p.shafts[shaft].levels.contains(&p.levels[*l].name);
        let first = (0..p.levels.len()).find(|l| brings(*l) > 0.0).unwrap_or(0);
        let on: Vec<usize> = (first..p.levels.len()).filter(opens).collect();
        let (mut flow, mut up) = (0.0, Vec::new());
        for (i, l) in on.iter().enumerate() {
            flow += brings(*l);
            let z = |l: usize| p.levels[l].elevation;
            let high = match on.get(i + 1) {
                Some(n) => z(*n) - z(*l),
                // and over the roof, if there is one yet
                None => {
                    let at = middle(&p.shafts[shaft].outline(p));
                    let next = || p.levels.get(l + 1).map(|n| n.elevation);
                    let roof = bimowl_pipes::cover_at(p, g, *l, at).or_else(next);
                    roof.map_or(0.0, |r| (r - z(*l)).max(0.0)) + OUT
                }
            };
            up.push((p.levels[*l].name.clone(), high, flow));
        }
        let ring = p.shafts[shaft].outline(p);
        let side = |f: fn(&Point2) -> Mm| {
            let all = || ring.iter().map(f);
            all().fold(Mm::MIN, Mm::max) - all().fold(Mm::MAX, Mm::min)
        };
        let narrow = side(|q| q.x).min(side(|q| q.y));
        out.stacks.push(Stack { shaft, narrow, up });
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
    for s in &w.stacks {
        let Some((level, _, flow)) =
            (s.up.iter()).find(|u| w.size(u.2).is_none_or(|d| d + ROOM > s.narrow))
        else {
            continue;
        };
        let from = w.floors.iter().find(|f| f.shaft == s.shaft);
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
            let top = s.up.last().map_or(0.0, |u| u.2);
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
