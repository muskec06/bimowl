// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! From room to room: all that lies between two rooms added up by area, and what it makes in the room
//! that listens, with what goes round it. A first estimate from numbers for all tones together.

use crate::round::Shell;
use crate::steps::{Step, steps};
use bimowl_core::math::Exact;
use bimowl_core::model::{Kind, Mm, Project, Sound};
use bimowl_fire::Why;
use bimowl_geom::Geometry;
use bimowl_qto::{Measure, Takeoff};
use bimowl_sides::{Names, Piece, Side};
use std::collections::{BTreeMap, BTreeSet};

/// A wall, floor, door or window between two rooms.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub element: usize,
    pub kind: Kind,
    pub type_name: String,
    /// m² of it between the two.
    pub area: f64,
    pub sound: Option<Sound>,
}

/// Two rooms with something between them.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair {
    /// Places in `Project::elements`; the second listens.
    pub rooms: [usize; 2],
    pub parts: Vec<Part>,
    /// Why nothing closes them off from each other somewhere.
    pub open: Option<Why>,
    /// What goes round, as m² that let all through, by Rw and by Rw + C.
    pub round: [f64; 2],
    /// Types by which sound goes round that are light or say no dB: these ways are not in it.
    pub left: Vec<String>,
    /// m³ of the one that listens: a room of a home beside one that is none, else the smaller of the two, the
    /// worse case.
    pub volume: f64,
}

/// dB of parts of some m² side by side: what they let through is added up, not their dB.
pub fn through(parts: impl Iterator<Item = (f64, f64)>) -> f64 {
    let (mut all, mut passed) = (0.0, 0.0);
    for (area, db) in parts {
        all += area;
        passed += area * share(db);
    }
    -10.0 * (passed / all).decades()
}

/// The part of the sound that passes: 0.001 at 30 dB.
pub(crate) fn share(db: f64) -> f64 {
    (-db / 10.0 * std::f64::consts::LN_10).exponential()
}

/// `DnT,w = R - 10 lg(3.1 S / V)`: how much quieter it is beside, for a room that sounds for half a second.
pub fn level(r: f64, area: f64, volume: f64) -> f64 {
    r - 10.0 * (3.1 * area / volume).decades()
}

impl Pair {
    pub fn area(&self) -> f64 {
        self.parts.iter().map(|x| x.area).sum()
    }

    /// R of all parts together, with C or Ctr if asked; `None` where one does not say it.
    pub fn r(&self, with: Option<&str>) -> Option<f64> {
        let all: Option<Vec<(f64, f64)>> = (self.parts.iter())
            .map(|x| {
                Some((
                    x.area,
                    f64::from(x.sound.as_ref().and_then(|s| s.value(with))?),
                ))
            })
            .collect();
        Some(through(all?.into_iter()))
    }

    /// DnT,w with ways round; `None` where a part says no dB or the rooms are open to each other. With
    /// types in `left` it is this at most.
    pub fn dnt(&self, with: Option<&str>) -> Option<f64> {
        let r = self.r(with).filter(|_| self.open.is_none())?;
        let round = self.round[usize::from(with.is_some())];
        let all = share(r) + round / self.area();
        Some(level(-10.0 * all.decades(), self.area(), self.volume))
    }

    /// The part of what arrives that went round.
    pub fn by_round(&self) -> Option<f64> {
        let direct = share(self.r(None)?) * self.area();
        Some(self.round[0] / (self.round[0] + direct))
    }

    /// DnT,w through what lies between alone.
    pub fn direct(&self, with: Option<&str>) -> Option<f64> {
        let r = self.r(with).filter(|_| self.open.is_none())?;
        Some(level(r, self.area(), self.volume))
    }

    /// The type that lets most through, and its share of all that passes.
    pub fn weakest(&self) -> Option<(&Part, f64)> {
        let mut by: BTreeMap<(Kind, &str), (f64, &Part)> = BTreeMap::new();
        for x in &self.parts {
            let passed = x.area * share(f64::from(x.sound.as_ref()?.rw));
            by.entry((x.kind, &x.type_name)).or_insert((0.0, x)).0 += passed;
        }
        let all: f64 = by.values().map(|x| x.0).sum();
        let (most, part) = by.into_values().max_by(|a, b| a.0.total_cmp(&b.0))?;
        Some((part, most / all))
    }
}

/// m³ of air in each room: its net floor up to the floor over it.
fn volumes(p: &Project, g: &Geometry, t: &Takeoff, pieces: &[Piece]) -> BTreeMap<usize, f64> {
    let rows: BTreeMap<String, _> = t.rows.iter().map(|r| (r.id.to_string(), r)).collect();
    let mut over: BTreeMap<usize, Mm> = BTreeMap::new();
    for x in pieces {
        if let (Kind::Slab, Side::Room(r)) = (p.elements[x.element].kind(), x.sides[0]) {
            let under = (g.items[x.element].solids.iter().map(|s| s.z0)).fold(Mm::MAX, Mm::min);
            let least = over.entry(r).or_insert(Mm::MAX);
            *least = least.min(under);
        }
    }
    let mut out = BTreeMap::new();
    for x in pieces.iter().flat_map(|x| x.sides) {
        let Side::Room(r) = x else { continue };
        let Some(row) = rows.get(&p.elements[r].id().to_string()) else {
            continue;
        };
        let it = &g.items[r];
        let (area, volume) = (
            row.get(Measure::Area).unwrap_or(0.0),
            row.get(Measure::Volume).unwrap_or(0.0),
        );
        let foot = it.solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min);
        let high = volume / area.max(1e-9);
        // a sloped or missing ceiling: as the room is drawn
        let clear = over.get(&r).map_or(high, |z| (z - foot) / 1000.0);
        let clear = if clear > 1.0 { clear.min(high) } else { high };
        let net = row.get(Measure::NetArea).unwrap_or(area);
        out.insert(r, net * clear);
    }
    out
}

/// What lies between the rooms of a building.
pub(crate) struct Rooms<'a> {
    pub(crate) pieces: Vec<Piece>,
    pub(crate) shell: Shell<'a>,
    pub(crate) volumes: BTreeMap<usize, f64>,
}

/// Every two rooms with a wall or floor between them, in the order of the model, and the floors between
/// those over each other.
pub fn rooms(p: &Project, g: &Geometry, t: &Takeoff) -> (Vec<Pair>, Vec<Step>) {
    let pieces = bimowl_sides::pieces(p, g, t);
    let volumes = volumes(p, g, t, &pieces);
    let shell = Shell::of(p, g);
    let of = Rooms {
        pieces,
        shell,
        volumes,
    };
    (pairs(p, g, &of), steps(p, &of))
}

fn pairs(p: &Project, g: &Geometry, of: &Rooms) -> Vec<Pair> {
    let Rooms {
        pieces,
        shell,
        volumes,
    } = of;
    let mut open: BTreeMap<[usize; 2], Why> = BTreeMap::new();
    for j in bimowl_fire::open_between(p, g) {
        open.entry(sorted(j.rooms)).or_insert(j.why);
    }
    let mut by: BTreeMap<[usize; 2], Vec<Part>> = BTreeMap::new();
    let mut round: BTreeMap<[usize; 2], ([f64; 2], BTreeSet<String>)> = BTreeMap::new();
    for x in pieces {
        let [Side::Room(a), Side::Room(b)] = x.sides else {
            continue;
        };
        if a == b {
            continue;
        }
        let own = round.entry(sorted([a, b])).or_default();
        // where nothing says dB there is nothing to add up
        let ask = if p.types.sound.is_empty() {
            &[][..]
        } else {
            &[None, Some("C")][..]
        };
        for (k, with) in ask.iter().copied().enumerate() {
            // what says Rw and no C is not left out of Rw
            let mut none = BTreeSet::new();
            let left = if k == 0 { &mut own.1 } else { &mut none };
            own.0[k] += shell.ways(x.element, x.sides, with, left);
        }
        let e = &p.elements[x.element];
        let type_name = e.type_name().unwrap_or("-").to_string();
        let sound = p.types.sound.get(&(e.kind(), type_name.clone())).cloned();
        by.entry(sorted([a, b])).or_default().push(Part {
            element: x.element,
            kind: e.kind(),
            type_name,
            area: x.area,
            sound,
        });
    }
    let volume = |r: usize| volumes.get(&r).copied().unwrap_or(0.0);
    let names = Names::of(p, g, &bimowl_homes::homes(p, g));
    let one = |(rooms, parts): ([usize; 2], Vec<Part>)| {
        let [a, b] = rooms;
        let first = match rooms.map(|r| names.home(r).is_some()) {
            [true, false] => true,
            [false, true] => false,
            _ => volume(a) < volume(b),
        };
        let rooms = if first { [b, a] } else { rooms };
        Pair {
            open: open.get(&[a, b]).cloned(),
            round: round[&[a, b]].0,
            left: round[&[a, b]].1.iter().cloned().collect(),
            volume: volume(rooms[1]),
            rooms,
            parts,
        }
    };
    let all = by.into_iter().map(one);
    all.filter(|x| x.volume > 0.0 && x.area() > 0.0).collect()
}

fn sorted([a, b]: [usize; 2]) -> [usize; 2] {
    [a.min(b), a.max(b)]
}
