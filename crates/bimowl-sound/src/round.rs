// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Ways round: sound that enters a floor or side wall in one room and leaves it, or what parts the two,
//! in the other. The simplified method of ISO 15712-1 (EN 12354-1) as the National Research Council
//! Canada prints it with worked examples (RR-331, 2nd edition 2016, section 2.4), for masonry and
//! concrete joined stiffly. Light parts follow other rules: ways by them are named, not reckoned.

use crate::rooms::share;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Layer, Mm, Point2, Project, Track, core, density};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};
use bimowl_sides::Side;
use std::collections::{BTreeMap, BTreeSet};

/// Places along an edge are asked at this distance.
const STEP: Mm = 200.0;
/// So far off the face of a wall a room is looked for.
const OFF: Mm = 150.0;
/// Things nearer than this touch.
const TOUCH: Mm = 150.0;

/// How parts meet at an edge of what parts two rooms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Meet {
    /// Both go on past each other.
    Cross,
    /// One of them ends there.
    Tee,
}

/// One edge of what parts two rooms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    /// m.
    pub length: f64,
    pub meet: Meet,
    /// What bounds the first room there, and the second: Rw and kg/m².
    pub sides: [Option<(f64, f64)>; 2],
}

/// How much the corner itself keeps back, in dB, by the lg of what crosses over what goes through.
/// The coefficients are those widely given for Annex E of the standard; they make every value the
/// guide prints (tests).
fn corner(meet: Meet, straight: bool, m: f64) -> f64 {
    match (meet, straight) {
        (Meet::Cross, true) => 8.7 + 17.1 * m + 5.7 * m * m,
        (Meet::Cross, false) => 8.7 + 5.7 * m * m,
        (Meet::Tee, true) => 5.7 + 14.1 * m + 5.7 * m * m,
        (Meet::Tee, false) => 5.7 + 5.7 * m * m,
    }
}

/// What gets round by an edge, as m² that let all through. `parts`: Rw and kg/m² of what parts the rooms.
pub fn round(parts: (f64, f64), e: &Edge) -> f64 {
    let (r, mass) = parts;
    let over = |m: f64| (mass / m).decades();
    let way = |a: f64, b: f64, k: f64| e.length * share(f64::midpoint(a, b) + k);
    let bent = |x: (f64, f64)| way(x.0, r, corner(e.meet, false, over(x.1)));
    match e.sides {
        [Some(a), Some(b)] => {
            let straight = corner(e.meet, true, over((a.1 * b.1).sqrt()));
            way(a.0, b.0, straight) + bent(a) + bent(b)
        }
        [Some(x), None] | [None, Some(x)] => bent(x),
        [None, None] => 0.0,
    }
}

/// kg/m² of a type of masonry or concrete, with plaster on it; `None` for a light one.
fn mass(p: &Project, kind: Kind, name: &str) -> Option<f64> {
    let (layers, thick, word): (&[Layer], Mm, &str) = match kind {
        Kind::Wall => {
            let t = p.types.wall.get(name).filter(|t| t.curtain.is_none())?;
            (&t.layers, t.thickness, &t.material)
        }
        _ => {
            let t = p.types.slab.get(name)?;
            (&t.layers, t.thickness, &t.material)
        }
    };
    let heart = core(layers).map(|i| layers[i].material.as_str());
    if !["concrete", "masonry", "brick", "stone"].contains(&heart.unwrap_or(word)) {
        return None;
    }
    if let Some(d) = p.types.density.get(&(kind, name.to_string())) {
        return Some(thick / 1000.0 * d);
    }
    if layers.is_empty() {
        return Some(thick / 1000.0 * density(word)?);
    }
    let own = Some(layers[core(layers)?].material.as_str());
    let stuck = |l: &&Layer| {
        Some(l.material.as_str()) == own || l.material == "plaster" || l.material == "render"
    };
    let all = layers.iter().filter(stuck);
    Some(
        all.map(|l| l.total() / 1000.0 * density(&l.material).unwrap_or(0.0))
            .sum(),
    )
}

struct Wall {
    at: usize,
    line: Track,
    half: Mm,
    z0: Mm,
    z1: Mm,
    low: Point2,
    high: Point2,
}

impl Wall {
    /// Whether it stands at a place, or ends beside it.
    fn holds(&self, q: Point2, z: Mm, by: Mm) -> bool {
        let far = self.half + by;
        let near = q.x > self.low.x - far
            && q.x < self.high.x + far
            && q.y > self.low.y - far
            && q.y < self.high.y + far;
        near && self.z0 < z && z < self.z1 && {
            let (u, v) = self.line.local(q);
            v.abs() < far && u > -far && u < self.line.length() + far
        }
    }
}

struct Plate<'a> {
    at: usize,
    ring: &'a [Point2],
    holes: &'a [Vec<Point2>],
    z0: Mm,
    z1: Mm,
}

struct Room<'a> {
    at: usize,
    ring: &'a [Point2],
    size: f64,
    z0: Mm,
    z1: Mm,
}

/// The shell of a building, to ask what stands where.
pub(crate) struct Shell<'a> {
    p: &'a Project,
    walls: Vec<Wall>,
    plates: Vec<Plate<'a>>,
    rooms: Vec<Room<'a>>,
}

/// An edge by its elements, before their dB are looked up.
type Found = BTreeMap<(Option<usize>, Option<usize>, Meet), f64>;

fn ring(q: &Profile) -> Option<(&[Point2], &[Vec<Point2>])> {
    match q {
        Profile::Polygon { outer, holes } => Some((outer, holes)),
        Profile::Circle { .. } => None,
    }
}

fn size(r: &[Point2]) -> f64 {
    let next = r.iter().cycle().skip(1);
    let twice: f64 = r.iter().zip(next).map(|(a, b)| a.x * b.y - b.x * a.y).sum();
    twice.abs()
}

impl<'a> Shell<'a> {
    pub(crate) fn of(p: &'a Project, g: &'a Geometry) -> Shell<'a> {
        let (mut walls, mut plates, mut rooms) = (Vec::new(), Vec::new(), Vec::new());
        for (at, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
            let z0 = it.solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min);
            let z1 = it.solids.iter().map(|s| s.z1).fold(Mm::MIN, Mm::max);
            match &e.data {
                ElementData::Wall(w) => {
                    let ty = p.types.wall.get(&w.wall_type);
                    let (Some(line), Some(ty)) = (p.wall_track(&w.path), ty) else {
                        continue;
                    };
                    let half = ty.thickness / 2.0;
                    let l = line.length();
                    let on = (0..=8).map(|k| line.at(l * f64::from(k) / 8.0, 0.0).0);
                    let (mut low, mut high) =
                        (Point2::new(Mm::MAX, Mm::MAX), Point2::new(Mm::MIN, Mm::MIN));
                    for q in on {
                        (low.x, low.y) = (low.x.min(q.x), low.y.min(q.y));
                        (high.x, high.y) = (high.x.max(q.x), high.y.max(q.y));
                    }
                    walls.push(Wall {
                        at,
                        line,
                        half,
                        z0,
                        z1,
                        low,
                        high,
                    });
                }
                ElementData::Slab(_) => {
                    for s in &it.solids {
                        if let Some((ring, holes)) = ring(&s.profile) {
                            plates.push(Plate {
                                at,
                                ring,
                                holes,
                                z0: s.z0,
                                z1: s.z1,
                            });
                        }
                    }
                }
                ElementData::Space(s) if !s.massing => {
                    let own = it.solids.first().and_then(|s| ring(&s.profile));
                    if let Some((ring, _)) = own {
                        rooms.push(Room {
                            at,
                            ring,
                            size: size(ring),
                            z0,
                            z1,
                        });
                    }
                }
                _ => {}
            }
        }
        Shell {
            p,
            walls,
            plates,
            rooms,
        }
    }

    pub(crate) fn room(&self, q: Point2, z: Mm) -> Option<usize> {
        let here = self
            .rooms
            .iter()
            .filter(|r| r.z0 < z && z < r.z1 && inside(q, r.ring));
        here.min_by(|a, b| a.size.total_cmp(&b.size)).map(|r| r.at)
    }

    fn heights(&self, room: usize) -> Option<(Mm, Mm)> {
        let r = self.rooms.iter().find(|r| r.at == room)?;
        Some((r.z0, r.z1))
    }

    /// The slab that is the floor (or the ceiling) at a place of a room.
    fn plate(&self, q: Point2, (z0, z1): (Mm, Mm), up: bool) -> Option<&Plate<'a>> {
        let mid = f64::midpoint(z0, z1);
        let here = self.plates.iter().filter(|s| {
            let by = if up {
                s.z1 > mid && s.z0 < z1 + TOUCH
            } else {
                s.z0 < mid && s.z1 > z0 - TOUCH
            };
            by && inside(q, s.ring) && !s.holes.iter().any(|h| inside(q, h))
        });
        match up {
            true => here.min_by(|a, b| a.z0.total_cmp(&b.z0)),
            false => here.max_by(|a, b| a.z1.total_cmp(&b.z1)),
        }
    }

    /// The wall at a place.
    pub(crate) fn stands(&self, q: Point2, z: Mm) -> Option<usize> {
        self.wall(q, z).map(|w| w.at)
    }

    /// The rooms of some levels, each with the height of its middle.
    pub(crate) fn on(&self, p: &Project, levels: &[String]) -> Vec<(usize, Mm)> {
        let of = self.rooms.iter();
        of.filter(|r| levels.contains(&p.elements[r.at].level))
            .map(|r| (r.at, f64::midpoint(r.z0, r.z1)))
            .collect()
    }

    fn wall(&self, q: Point2, z: Mm) -> Option<&Wall> {
        self.walls.iter().find(|w| w.holds(q, z, TOUCH / 3.0))
    }

    /// Edges of a wall between two rooms of one storey.
    fn beside(&self, wall: usize, [a, b]: [usize; 2], out: &mut Found) {
        let Some(w) = self.walls.iter().find(|w| w.at == wall) else {
            return;
        };
        let (Some(ha), Some(hb)) = (self.heights(a), self.heights(b)) else {
            return;
        };
        let (z0, z1) = (ha.0.max(hb.0).max(w.z0), ha.1.min(hb.1).min(w.z1));
        if z1 <= z0 {
            return;
        }
        let z = f64::midpoint(z0, z1);
        let (l, off) = (w.line.length(), w.half + OFF);
        let n = (l / STEP).ceil().max(1.0);
        // +1 where `a` is on the left, -1 where it is on the right
        let way = |k: i64| {
            let u = l * (k as f64 + 0.5) / n;
            let sides = [1.0, -1.0].map(|v| self.room(w.line.at(u, v * off).0, z));
            match sides {
                [Some(x), Some(y)] if [x, y] == [a, b] => 1.0,
                [Some(x), Some(y)] if [x, y] == [b, a] => -1.0,
                _ => 0.0,
            }
        };
        let ways: Vec<f64> = (0..n as i64).map(way).collect();
        for (k, v) in ways.iter().copied().enumerate().filter(|x| x.1 != 0.0) {
            let u = l * (k as f64 + 0.5) / n;
            let on = w.line.at(u, 0.0).0;
            for up in [false, true] {
                let of = |v: f64, h| self.plate(w.line.at(u, v * off).0, h, up);
                let sides = [of(v, ha), of(-v, hb)];
                let Some(s) = sides[0].or(sides[1]) else {
                    continue;
                };
                // the wall goes on over the ceiling or under the floor
                let past = if up { s.z1 + OFF } else { s.z0 - OFF };
                let meet = match self.wall(on, past) {
                    Some(_) if sides.iter().all(Option::is_some) => Meet::Cross,
                    _ => Meet::Tee,
                };
                let key = (sides[0].map(|s| s.at), sides[1].map(|s| s.at), meet);
                *out.entry(key).or_default() += l / n / 1000.0;
            }
            for (next, end, on) in [
                (k.checked_sub(1).map(|i| ways[i]), l * k as f64 / n, -1.0),
                (ways.get(k + 1).copied(), l * (k as f64 + 1.0) / n, 1.0),
            ] {
                if next == Some(v) {
                    continue;
                }
                self.end(w, (end, on), z, v, (z1 - z0) / 1000.0, out);
            }
        }
    }

    /// The upright edge where a wall, or its stretch between two rooms, ends.
    fn end(&self, w: &Wall, (u, on): (Mm, f64), z: Mm, v: f64, high: f64, out: &mut Found) {
        let (q, d) = w.line.at(u, 0.0);
        let cross = |x: &&Wall| {
            let (at, _) = x.line.local(q);
            let e = x.line.at(at.clamp(0.0, x.line.length()), 0.0).1;
            x.at != w.at
                && x.holds(q, z, w.half + STEP + TOUCH / 3.0)
                && (d.x * e.y - d.y * e.x).abs() > 0.5
        };
        let there: Vec<&Wall> = self.walls.iter().filter(cross).collect();
        let Some(first) = there.first() else { return };
        // a wall that goes on beside the first room, and beside the second
        let side = |v: f64| {
            let reach = w.half + 2.0 * OFF;
            let far = |x: &&&Wall| {
                let place = w.line.at(u, v * reach).0;
                let (along, _) = x.line.local(place);
                let q = x.line.at(along.clamp(0.0, x.line.length()), 0.0).0;
                (q.x - place.x).hypotenuse(q.y - place.y) < x.half + STEP + TOUCH
            };
            there.iter().find(far).map(|x| x.at)
        };
        let beyond = w
            .line
            .at(u + on * (2.0 * first.half + STEP + 2.0 * OFF), 0.0)
            .0;
        let sides = [side(v), side(-v)];
        let meet = match self.wall(beyond, z) {
            Some(_) if sides.iter().all(Option::is_some) => Meet::Cross,
            _ => Meet::Tee,
        };
        *out.entry((sides[0], sides[1], meet)).or_default() += high;
    }

    /// Edges of a floor between a room below and one above.
    fn over(&self, slab: usize, [below, above]: [usize; 2], out: &mut Found) {
        let (Some(hb), Some(ha)) = (self.heights(below), self.heights(above)) else {
            return;
        };
        let (zb, za) = (f64::midpoint(hb.0, hb.1), f64::midpoint(ha.0, ha.1));
        let mine = |q: Point2| {
            let on = |s: &&Plate| s.at == slab && inside(q, s.ring);
            self.plates
                .iter()
                .any(|s| on(&s) && !s.holes.iter().any(|h| inside(q, h)))
        };
        let any = |q: Point2| {
            let own = self.plates.iter().find(|s| s.at == slab);
            let level = |s: &&Plate| own.is_some_and(|o| s.z0 < o.z1 && s.z1 > o.z0);
            self.plates.iter().filter(level).any(|s| inside(q, s.ring))
        };
        for (z, other, low) in [(zb, za, true), (za, zb, false)] {
            for w in self.walls.iter().filter(|w| w.z0 < z && z < w.z1) {
                let (l, off) = (w.line.length(), w.half + OFF);
                let n = (l / STEP).ceil().max(1.0);
                for k in 0..n as usize {
                    let u = l * (k as f64 + 0.5) / n;
                    let beside = |v: f64| {
                        let q = w.line.at(u, v * off).0;
                        self.room(q, zb) == Some(below)
                            && self.room(q, za) == Some(above)
                            && mine(q)
                    };
                    let (left, right) = (beside(1.0), beside(-1.0));
                    if left == right {
                        continue;
                    }
                    let there = self.wall(w.line.at(u, 0.0).0, other).map(|x| x.at);
                    // walls over each other are met once, from below
                    if !low && there.is_some() {
                        continue;
                    }
                    let past = any(w.line.at(u, if left { -off } else { off }).0);
                    let meet = if past && there.is_some() {
                        Meet::Cross
                    } else {
                        Meet::Tee
                    };
                    let key = if low {
                        (Some(w.at), there, meet)
                    } else {
                        (None, Some(w.at), meet)
                    };
                    *out.entry(key).or_default() += l / n / 1000.0;
                }
            }
        }
    }

    /// What walls under a floor add to steps on it, by their mean mass along the edge, light ones left
    /// out; `None` for a light floor.
    pub(crate) fn under(&self, slab: usize, rooms: [usize; 2]) -> Option<f64> {
        let mass = |i: usize| {
            let e = &self.p.elements[i];
            mass(self.p, e.kind(), e.type_name().unwrap_or("-"))
        };
        let floor = mass(slab)?;
        let mut found = Found::new();
        self.over(slab, rooms, &mut found);
        let (mut long, mut all) = (0.0, 0.0);
        for ((below, _, _), l) in found {
            if let Some(m) = below.and_then(mass) {
                (long, all) = (long + l, all + l * m);
            }
        }
        Some(crate::steps::by_walls(
            floor,
            if long > 0.0 { all / long } else { 0.0 },
        ))
    }

    /// What goes round a wall or floor between two rooms, as m² that let all through, and what of the
    /// ways cannot be reckoned: light types and those that say no dB.
    pub(crate) fn ways(
        &self,
        element: usize,
        sides: [Side; 2],
        with: Option<&str>,
        left: &mut BTreeSet<String>,
    ) -> f64 {
        let [Side::Room(a), Side::Room(b)] = sides else {
            return 0.0;
        };
        let mut found = Found::new();
        match self.p.elements[element].kind() {
            Kind::Wall => self.beside(element, [a, b], &mut found),
            Kind::Slab => self.over(element, [a, b], &mut found),
            _ => return 0.0,
        }
        let mut told = |i: usize| {
            let e = &self.p.elements[i];
            let name = e.type_name().unwrap_or("-");
            let db = self.p.types.sound.get(&(e.kind(), name.to_string()));
            // a way round by what says Rw and no C is loud by its Rw, not silent
            let db = db.and_then(|s| s.value(with).or(s.value(None)));
            let db = db.map(f64::from);
            let own = db.zip(mass(self.p, e.kind(), name));
            if own.is_none() {
                left.insert(format!("{} {name}", e.kind()));
            }
            own
        };
        let own = told(element);
        let mut sum = 0.0;
        for ((a, b, meet), length) in found {
            let sides = [a, b].map(|x| x.and_then(&mut told));
            if let Some(own) = own {
                sum += round(
                    own,
                    &Edge {
                        length,
                        meet,
                        sides,
                    },
                );
            }
        }
        sum
    }
}
