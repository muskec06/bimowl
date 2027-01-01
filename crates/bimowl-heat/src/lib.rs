// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How well a building keeps its warmth: the heat transfer coefficient (U, in W/m²K) of what lies between
//! its rooms and the air or the ground, the area of each, and the mean of all. A first estimate from
//! layers and types: no thermal bridges, no yearly demand, no certificate (D-009).
//!
//! U is 1 over the sum of what each layer resists and of both surfaces, as ISO 6946 adds them. Areas are
//! those of rooms: walls as `qto` measures them without their openings, roofs and floors as large as
//! the rooms under and over them, to the axes.

mod areas;
mod cool;
mod damp;
pub mod limits;
pub mod matter;
mod rooms;
mod sizes;
#[cfg(test)]
mod tests;
mod warm;
mod year;

pub use areas::{Areas, Side, areas, compass};
pub use cool::{
    COOLED, Cool, DARK, From as Brings, Mass, SWING, clear, cool, mass, outside, peak, unit,
};
pub use damp::{DAYS, Damp, MOULD, Wet, damp, holds, usual as vapour, wet};
pub use limits::{limit, missing, warnings};
pub use matter::{Stuff, counted, of as known, stuff};
pub use rooms::{AIR, GROUND, Heat, Need, WARM, need};
pub use sizes::{Fit, fits};
pub use warm::{LOOP, MOST, WATER, Warm, as_laid};
pub use year::{Facing, Month, Year, looks, sun_on, year};
/// What `year` assumes where nobody says better.
pub use year::{LONG, sky_at};

pub mod assumed {
    pub use crate::year::{ASLANT, HOLDS, PASSES, PEOPLE, SHADE};
}

use bimowl_core::math::Exact;
use bimowl_core::model::{Element, ElementData, Kind, Layer, Mm, Point2, Project, Wall};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Item, Prism, Profile, outward};
use bimowl_qto::{Measure, Takeoff};
use std::collections::{BTreeMap, BTreeSet};

/// Uses of rooms nobody heats; what lies between them and the others is not counted.
pub const COLD: [&str; 12] = [
    "garage", "parking", "carport", "balcony", "terrace", "loggia", "veranda", "porch", "attic",
    "shaft", "riser", "pool",
];
/// Those of them that are as cold as the air outside.
const OPEN: [&str; 6] = [
    "balcony", "terrace", "loggia", "veranda", "porch", "carport",
];
/// Whether a room of that use is as cold as the air outside.
pub fn open(usage: &str) -> bool {
    OPEN.contains(&usage)
}

/// Places are asked at this distance.
const STEP: Mm = 250.0;
/// The same where a wall is shared out between rooms.
const FINE: Mm = 25.0;
/// Cells of floors are at most so large.
const CELL: Mm = 500.0;
/// So far apart two rooms of a storey may be drawn: the wall between them.
const BETWEEN: Mm = 300.0;
/// A floor or roof lies at most so far from the room under or over it.
const NEAR: Mm = 1000.0;
/// Walls on all sides of a gap are looked for so far over or under the slab (mm).
const HEAD: Mm = 1500.0;

/// A part of the envelope, by what is beyond it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Wall,
    /// A wall with earth behind it.
    Buried,
    Roof,
    /// A floor on the ground.
    Floor,
    /// A floor over the open air.
    Over,
    Window,
    /// A wall of glass.
    Glass,
    Door,
}

impl Part {
    pub fn name(self) -> &'static str {
        match self {
            Part::Wall => "wall",
            Part::Buried => "wall in the ground",
            Part::Roof => "roof",
            Part::Floor => "floor",
            Part::Over => "floor over air",
            Part::Window => "window",
            Part::Glass => "glass wall",
            Part::Door => "door",
        }
    }

    /// What the two surfaces resist, in m²K/W; the ground has none.
    fn surfaces(self) -> f64 {
        match self {
            Part::Wall => 0.13 + 0.04,
            Part::Buried => 0.13,
            Part::Roof => 0.10 + 0.04,
            Part::Floor => 0.17,
            Part::Over => 0.17 + 0.04,
            Part::Window | Part::Glass | Part::Door => 0.0,
        }
    }

    pub fn kind(self) -> Kind {
        match self {
            Part::Wall | Part::Buried | Part::Glass => Kind::Wall,
            Part::Roof | Part::Floor | Part::Over => Kind::Slab,
            Part::Window => Kind::Window,
            Part::Door => Kind::Door,
        }
    }
}

/// Where a U-value comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum From {
    /// Its type says so.
    Own,
    Layers,
    /// Nobody said: what is usual.
    Usual,
}

/// One type in one place of the envelope.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub part: Part,
    pub type_name: String,
    /// W/m²K, or the material nobody knows the conductivity of.
    pub u: Result<(f64, From), String>,
    /// m².
    pub area: f64,
    /// Its elements, in the order of the model.
    pub elements: Vec<usize>,
    /// m² before each room, by its place in `Project::elements`.
    pub rooms: Vec<(usize, f64)>,
    /// Of them m² over or under a place inside that belongs to no room, counted as air outside.
    pub gaps: Vec<(usize, f64)>,
    /// Element, room and m² of each piece.
    pub each: Vec<(usize, usize, f64)>,
}

impl Line {
    /// W/K.
    pub fn loss(&self) -> f64 {
        self.u.as_ref().map_or(0.0, |u| u.0 * self.area)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Envelope {
    /// What loses most first.
    pub lines: Vec<Line>,
    /// Rooms that are left out, by use.
    pub cold: Vec<String>,
    /// m² of rooms with no slab over or under them.
    pub open: f64,
    /// Those rooms, as places in `Project::elements`: whether what lacks is over them, and m².
    pub gaps: Vec<(usize, bool, f64)>,
    /// What lies between heated rooms and those left out; in no sum here.
    pub between: Vec<Line>,
    /// The same where the room left out is open, as a balcony is.
    pub beside: Vec<Line>,
}

impl Envelope {
    /// m² and W/K of what has a U-value.
    pub fn sums(&self) -> (f64, f64) {
        let known = self.lines.iter().filter(|l| l.u.is_ok());
        known.fold((0.0, 0.0), |(a, w), l| (a + l.area, w + l.loss()))
    }

    /// The mean U of all of it.
    pub fn mean(&self) -> Option<f64> {
        let (area, loss) = self.sums();
        (area > 0.0).then_some(loss / area)
    }
}

/// Usual values for what has no layers: double glazing with a coating in a plastic frame, in a
/// window or a door; the same in an aluminium wall; a door of wood.
fn usual(p: &Project, part: Part, name: &str) -> f64 {
    let glass = p.types.door.get(name).is_some_and(|t| t.frame.glass);
    match part {
        Part::Glass => 1.9,
        Part::Door if !glass => 3.0,
        _ => 1.8,
    }
}

/// What the layers resist, or the first material nobody knows.
fn resists(p: &Project, layers: &[Layer]) -> Result<f64, String> {
    let mut sum = 0.0;
    for l in layers {
        // between studs what fills them counts; the studs themselves are a thermal bridge
        let word = l.fill.as_deref().unwrap_or(&l.material);
        sum += match matter::of(p, word) {
            Some(Stuff::Conducts(v)) => l.total() / 1000.0 / v,
            Some(Stuff::Resists(r)) => r,
            None => return Err(word.to_string()),
        };
    }
    Ok(sum)
}

/// U of a type in a place of the envelope.
pub fn u(p: &Project, part: Part, name: &str) -> Result<(f64, From), String> {
    if let Some(v) = p.types.u.get(&(part.kind(), name.to_string())) {
        return Ok((*v, From::Own));
    }
    let of = |material: &str, thickness: Mm, layers: &[Layer]| {
        let one = [Layer {
            material: material.to_string(),
            thickness,
            count: 1,
            fill: None,
        }];
        let r = resists(p, if layers.is_empty() { &one } else { layers })?;
        Ok((1.0 / (part.surfaces() + r), From::Layers))
    };
    match part.kind() {
        Kind::Wall if part != Part::Glass => match p.types.wall.get(name) {
            Some(t) => of(&t.material, t.thickness, &t.layers),
            None => Err(name.to_string()),
        },
        Kind::Slab => match p.types.slab.get(name) {
            Some(t) => of(&t.material, t.thickness, &t.layers),
            None => Err(name.to_string()),
        },
        _ => Ok((usual(p, part, name), From::Usual)),
    }
}

/// A room, with what it is over the plan and from where to where it goes up.
struct Room<'a> {
    at: usize,
    ring: &'a [Point2],
    z0: Mm,
    z1: Mm,
    cold: bool,
    open: bool,
    size: f64,
}

/// A slab, or the plan of a roof that falls with how much larger it is than its plan.
struct Plate<'a> {
    at: usize,
    outer: &'a [Point2],
    holes: &'a [Vec<Point2>],
    z0: Mm,
    z1: Mm,
    faces: Vec<(&'a [Point2], f64)>,
}

impl Plate<'_> {
    fn holds(&self, q: Point2) -> bool {
        inside(q, self.outer) && !self.holes.iter().any(|h| inside(q, h))
    }
    fn steep(&self, q: Point2) -> f64 {
        let on = self.faces.iter().find(|f| inside(q, f.0));
        on.map_or(1.0, |f| f.1)
    }
}

fn parts_of(q: &Profile) -> Option<(&[Point2], &[Vec<Point2>])> {
    match q {
        Profile::Polygon { outer, holes } => Some((outer, holes)),
        Profile::Circle { .. } => None,
    }
}

/// m² in it.
fn area(ring: &[Point2]) -> f64 {
    let next = ring.iter().cycle().skip(1);
    let twice: f64 = (ring.iter().zip(next).map(|(a, b)| a.x * b.y - b.x * a.y)).sum();
    twice.abs() / 2e6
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

/// What gathers for one type in one place.
#[derive(Default)]
struct Sum {
    area: f64,
    elements: Vec<usize>,
    rooms: BTreeMap<usize, f64>,
    gaps: BTreeMap<usize, f64>,
    each: Vec<(usize, usize, f64)>,
}

type Sums = BTreeMap<(Part, String), Sum>;

fn add(sums: &mut Sums, part: Part, name: &str, area: f64, at: usize, room: usize) {
    let x = sums.entry((part, name.to_string())).or_default();
    x.area += area;
    x.each.push((at, room, area));
    *x.rooms.entry(room).or_default() += area;
    if !x.elements.contains(&at) {
        x.elements.push(at);
    }
}

/// Notes that so much of what was added lies at a gap.
fn at_gap(sums: &mut Sums, part: Part, name: &str, area: f64, room: usize) {
    if let Some(x) = sums.get_mut(&(part, name.to_string())) {
        *x.gaps.entry(room).or_default() += area;
    }
}

fn lines(sums: Sums, u: impl Fn(Part, &str) -> Result<(f64, From), String>) -> Vec<Line> {
    let one = |((part, type_name), sum): ((Part, String), Sum)| Line {
        u: u(part, &type_name),
        part,
        type_name,
        area: sum.area,
        elements: sum.elements,
        rooms: sum.rooms.into_iter().collect(),
        gaps: sum.gaps.into_iter().collect(),
        each: sum.each,
    };
    let mut all: Vec<Line> = sums.into_iter().map(one).collect();
    all.sort_by(|a, b| b.loss().total_cmp(&a.loss()));
    all
}

/// The smallest heated room of those, as a flat may be drawn with its rooms in it.
fn own<'a>(rooms: impl Iterator<Item = &'a Room<'a>>) -> Option<&'a Room<'a>> {
    let warm = rooms.filter(|r| !r.cold);
    warm.min_by(|a, b| a.size.total_cmp(&b.size))
}

pub fn envelope(p: &Project, g: &Geometry) -> Envelope {
    envelope_of(p, g, &bimowl_qto::takeoff(p, g))
}

/// The same with the takeoff that is there already.
pub fn envelope_of(p: &Project, g: &Geometry, t: &Takeoff) -> Envelope {
    let mut cold: Vec<String> = Vec::new();
    let mut rooms: Vec<Room> = Vec::new();
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let Some((ring, _)) = it.solids.first().and_then(|x| parts_of(&x.profile)) else {
            continue;
        };
        let is_cold = COLD.contains(&s.usage.as_str());
        if is_cold && !cold.contains(&s.usage) {
            cold.push(s.usage.clone());
        }
        rooms.push(Room {
            at: i,
            ring,
            z0: it.solids.iter().map(|x| x.z0).fold(Mm::MAX, Mm::min),
            z1: it.top(),
            cold: is_cold,
            open: OPEN.contains(&s.usage.as_str()),
            size: area(ring),
        });
    }
    let (mut sums, mut between) = (Sums::new(), [Sums::new(), Sums::new()]);
    walls(p, g, t, &rooms, &mut sums, &mut between);
    let gaps = plates(p, g, &rooms, &mut sums, &mut between);
    cold.sort();
    let [between, beside] = between;
    Envelope {
        lines: lines(sums, |part, name| u(p, part, name)),
        cold,
        open: gaps.iter().map(|x| x.2).sum(),
        gaps,
        between: lines(between, |part, name| within(p, part, name)),
        beside: lines(beside, |part, name| u(p, part, name)),
    }
}

/// U of what lies between two rooms: still air on both sides of it.
fn within(p: &Project, part: Part, name: &str) -> Result<(f64, From), String> {
    let still = match part {
        Part::Roof => 0.10 + 0.10,
        Part::Floor => 0.17 + 0.17,
        _ => 0.13 + 0.13,
    };
    Ok(match u(p, part, name)? {
        (v, From::Layers) => (1.0 / (1.0 / v - part.surfaces() + still), From::Layers),
        other => other,
    })
}

/// The heated room a door or window is of, and the one it leads to that is not (whether that is open).
fn heated<'a>(it: &Item, rooms: &'a [Room<'a>]) -> Option<(&'a Room<'a>, Option<bool>)> {
    let s = it.solids.first()?;
    let (ring, _) = parts_of(&s.profile)?;
    let n = ring.len() as f64;
    let (x, y) = ring
        .iter()
        .fold((0.0, 0.0), |a, q| (a.0 + q.x / n, a.1 + q.y / n));
    let z = f64::midpoint(s.z0, s.z1);
    let near = |w: (f64, f64)| {
        let q = Point2::new(x + 350.0 * w.0, y + 350.0 * w.1);
        let high = |r: &&Room| r.z0 < z + NEAR && z - NEAR < r.z1;
        rooms.iter().filter(high).filter(move |r| inside(q, r.ring))
    };
    let ways = [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
    let there = |r: &&Room| r.cold && r.z0 < z && z < r.z1;
    let cold = ways.iter().find_map(|w| near(*w).find(there));
    let warm = ways.iter().find_map(|w| own(near(*w)))?;
    Some((warm, cold.map(|r| r.open)))
}

/// Which side of a wall under a roof is outside, left or not: of a dormer the one it is made for, of
/// a gable the one without a room.
fn under_a_roof(p: &Project, g: &Geometry, i: usize, w: &Wall, rooms: &[Room]) -> Option<bool> {
    if w.dormer.is_some() {
        return Some(false);
    }
    let line = p.wall_track(&w.path)?;
    let half = p.types.wall.get(&w.wall_type)?.thickness / 2.0;
    let of = |f: fn(&Prism) -> Mm| g.items[i].solids.iter().map(f);
    let z = of(|s| s.z0).fold(Mm::MAX, Mm::min) / 2.0 + of(|s| s.z1).fold(Mm::MIN, Mm::max) / 2.0;
    let room = |by: Mm| {
        [0.25, 0.5, 0.75].iter().any(|t| {
            let q = line.at(line.length() * t, by).0;
            (rooms.iter()).any(|r| r.z0 < z && z < r.z1 && inside(q, r.ring))
        })
    };
    match (room(half + 150.0), room(-half - 150.0)) {
        (false, true) => Some(true),
        (true, false) => Some(false),
        _ => None,
    }
}

/// A door or window: its part, its type and the wall it is in.
fn glazed(e: &Element) -> Option<(Part, &String, &String)> {
    match &e.data {
        ElementData::Door(d) => Some((Part::Door, &d.door_type, &d.wall)),
        ElementData::Window(w) => Some((Part::Window, &w.window_type, &w.wall)),
        _ => None,
    }
}

/// m² of a type of door or window.
fn size_of(p: &Project, part: Part, name: &str) -> f64 {
    let size = match part {
        Part::Door => p.types.door.get(name).map(|t| t.width * t.height),
        _ => p.types.window.get(name).map(|t| t.width * t.height),
    };
    size.unwrap_or(0.0) / 1e6
}

/// Shares of the net area of a wall for the rooms before it, by how much of it (`before`) each has
/// and what is cut out of that (`cut`, m²).
fn shares(net: f64, before: &[(usize, f64)], cut: &[(usize, f64)]) -> Vec<(usize, f64)> {
    let all: f64 = before.iter().map(|b| b.1).sum();
    let gross = net + cut.iter().map(|c| c.1).sum::<f64>();
    let left = |(room, k): &(usize, f64)| {
        let own: f64 = cut.iter().filter(|c| c.0 == *room).map(|c| c.1).sum();
        (*room, (gross * k / all - own).max(0.0))
    };
    let v: Vec<(usize, f64)> = before.iter().map(left).collect();
    let sum: f64 = v.iter().map(|x| x.1).sum();
    v.iter().map(|x| (x.0, x.1 / sum.max(1e-9))).collect()
}

/// Outer walls as far as they stand before rooms that are heated, with what is in them.
fn walls(
    p: &Project,
    g: &Geometry,
    t: &Takeoff,
    rooms: &[Room],
    sums: &mut Sums,
    between: &mut [Sums; 2],
) {
    let rows: BTreeMap<_, _> = t.rows.iter().map(|r| (r.id.clone(), r)).collect();
    // level and name of those that count
    let mut hosts: BTreeSet<(&str, &str)> = BTreeSet::new();
    // those between rooms, one of them heated and one not
    let mut inner: BTreeSet<(&str, &str)> = BTreeSet::new();
    let any_cold = rooms.iter().any(|r| r.cold);
    // what is cut out of each wall, by the room it is of
    let mut cuts: BTreeMap<(&str, &str), Vec<(usize, f64)>> = BTreeMap::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        if let Some((part, name, wall)) = glazed(e)
            && let Some((room, _)) = heated(it, rooms)
        {
            let of = cuts.entry((e.level.as_str(), wall.as_str())).or_default();
            of.push((room.at, size_of(p, part, name)));
        }
    }
    let aloft = g.items.iter().any(|it| !it.loft.is_empty());
    for (i, left) in outward(p, g).into_iter().enumerate() {
        let ElementData::Wall(w) = &p.elements[i].data else {
            continue;
        };
        let left = match w.under && aloft {
            true => under_a_roof(p, g, i, w, rooms),
            false => left,
        };
        if left.is_none() && !any_cold {
            continue;
        }
        let (Some(line), Some(t)) = (p.wall_track(&w.path), p.types.wall.get(&w.wall_type)) else {
            continue;
        };
        let solids = &g.items[i].solids;
        let z0 = solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min);
        let z1 = solids.iter().map(|s| s.z1).fold(Mm::MIN, Mm::max);
        let z = f64::midpoint(z0, z1);
        let l = line.length();
        let n = (l / STEP).ceil().max(1.0);
        let e = &p.elements[i];
        let row = rows.get(&e.id());
        let net = row.and_then(|r| r.get(Measure::NetSideArea)).unwrap_or(0.0);
        let mut before: BTreeMap<(usize, bool), usize> = BTreeMap::new();
        let Some(left) = left else {
            if t.curtain.as_ref().is_some_and(|c| c.blades.is_some()) {
                continue;
            }
            for k in 0..n as usize {
                let u = l * (k as f64 + 0.5) / n;
                let side = |by: Mm| {
                    let q = line.at(u, by * (t.thickness / 2.0 + 150.0)).0;
                    let here = |r: &&Room| r.z0 < z && z < r.z1 && inside(q, r.ring);
                    let cold = rooms.iter().filter(here).find(|r| r.cold);
                    let warm = own(rooms.iter().filter(here)).filter(|_| cold.is_none());
                    (warm, cold)
                };
                if let ((Some(r), _), (_, Some(c))) | ((_, Some(c)), (Some(r), _)) =
                    (side(1.0), side(-1.0))
                {
                    *before.entry((r.at, c.open)).or_default() += 1;
                }
            }
            if !before.is_empty() {
                inner.insert((e.level.as_str(), e.name.as_str()));
            }
            let part = if t.curtain.is_some() {
                Part::Glass
            } else {
                Part::Wall
            };
            for ((room, open), k) in before {
                let between = &mut between[usize::from(open)];
                add(between, part, &w.wall_type, net * k as f64 / n, i, room);
            }
            continue;
        };
        let out = if left { 1.0 } else { -1.0 };
        let (mut warm, mut not, mut earth) = (0, 0, 0);
        for k in 0..n as usize {
            let u = l * (k as f64 + 0.5) / n;
            let q = line.at(u, -out * (t.thickness / 2.0 + 150.0)).0;
            let here = |r: &&Room| r.z0 < z && z < r.z1 && inside(q, r.ring);
            match rooms.iter().find(here) {
                Some(r) if !r.cold => {
                    warm += 1;
                    let r = own(rooms.iter().filter(here)).unwrap_or(r);
                    *before.entry((r.at, false)).or_default() += 1;
                }
                _ => not += 1,
            }
            let q = line.at(u, out * (t.thickness / 2.0 + 150.0)).0;
            earth += usize::from(p.earth_at(q) > z);
        }
        // the ends stand before the walls that cross it
        if not as f64 * STEP <= 2.0 * STEP + t.thickness {
            not = 0;
        }
        if warm == 0 {
            continue;
        }
        let part = f64::from(warm) / f64::from(warm + not);
        let buried = earth as f64 > n / 2.0;
        hosts.insert((e.level.as_str(), e.name.as_str()));
        let area = net * part;
        let part = match &t.curtain {
            Some(c) if c.blades.is_some() => continue,
            Some(_) => Part::Glass,
            None if buried => Part::Buried,
            None => Part::Wall,
        };
        let mut before: Vec<_> = before.iter().map(|(r, k)| (r.0, *k as f64)).collect();
        if before.len() > 1 {
            // who stands before how much of it, to a few centimetres
            let mine = |r: &&Room| before.iter().any(|b| b.0 == r.at);
            let mine: Vec<&Room> = rooms.iter().filter(mine).collect();
            let mut fine: BTreeMap<usize, f64> = BTreeMap::new();
            let n = (l / FINE).ceil().max(1.0);
            for k in 0..n as usize {
                let u = l * (k as f64 + 0.5) / n;
                let q = line.at(u, -out * (t.thickness / 2.0 + 150.0)).0;
                let here = mine.iter().copied().filter(|r| inside(q, r.ring));
                if let Some(r) = own(here) {
                    *fine.entry(r.at).or_default() += 1.0;
                }
            }
            before = fine.into_iter().collect();
        }
        let cut = cuts.get(&(e.level.as_str(), e.name.as_str()));
        for (room, share) in shares(net, &before, cut.map_or(&[], Vec::as_slice)) {
            add(sums, part, &w.wall_type, area * share, i, room);
        }
    }
    for (i, e) in p.elements.iter().enumerate() {
        let Some((part, name, wall)) = glazed(e) else {
            continue;
        };
        let lies = matches!(&e.data, ElementData::Window(w) if w.lies.is_some());
        let host = (e.level.as_str(), wall.as_str());
        let out = lies || hosts.contains(&host);
        if !out && !inner.contains(&host) {
            continue;
        }
        let Some((room, to_cold)) = heated(&g.items[i], rooms) else {
            continue;
        };
        let sums = match (out, to_cold) {
            (true, _) => &mut *sums,
            (_, Some(open)) => &mut between[usize::from(open)],
            _ => continue,
        };
        add(sums, part, name, size_of(p, part, name), i, room.at);
    }
}

/// Whether rooms of the next storey lie over or under this place, or on two opposite sides of it, as
/// they do beside the walls between them and where such walls meet.
fn covers<'a>(rooms: impl Iterator<Item = &'a Room<'a>>, q: Point2) -> bool {
    let ways = [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, -1.0)];
    let mut sides = [[false; 2]; 4];
    for r in rooms {
        if inside(q, r.ring) {
            return true;
        }
        for (side, way) in sides.iter_mut().zip(ways) {
            for (there, by) in side.iter_mut().zip([BETWEEN, -BETWEEN]) {
                let at = Point2::new(q.x + way.0 * by, q.y + way.1 * by);
                *there = *there || inside(at, r.ring);
            }
        }
    }
    sides.contains(&[true, true])
}

/// Whether walls stand on all four sides of a place at that height: a gap between rooms, not air outside.
fn walled(p: &Project, g: &Geometry, q: Point2, z: Mm) -> bool {
    let mut met = [false; 4];
    for (e, it) in p.elements.iter().zip(&g.items) {
        let solids = &it.solids;
        let tall = solids.iter().any(|s| s.z0 < z) && it.top() > z;
        if e.kind() != Kind::Wall || !tall {
            continue;
        }
        for (ring, _) in solids.iter().filter_map(|s| parts_of(&s.profile)) {
            for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                if (a.y > q.y) != (b.y > q.y) {
                    let x = a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x);
                    met[usize::from(x > q.x)] = true;
                }
                if (a.x > q.x) != (b.x > q.x) {
                    let y = a.y + (q.x - a.x) / (b.x - a.x) * (b.y - a.y);
                    met[2 + usize::from(y > q.y)] = true;
                }
            }
        }
        if met == [true; 4] {
            return true;
        }
    }
    false
}

/// Roofs and floors, as large as the heated rooms under and over them. Returns m² with neither.
fn plates(
    p: &Project,
    g: &Geometry,
    rooms: &[Room],
    sums: &mut Sums,
    between: &mut [Sums; 2],
) -> Vec<(usize, bool, f64)> {
    let mut slabs: Vec<Plate> = Vec::new();
    for (i, it) in g.items.iter().enumerate() {
        let ElementData::Slab(s) = &p.elements[i].data else {
            continue;
        };
        if s.balcony {
            continue;
        }
        if let Some(r) = &it.pitched {
            let Some((outer, holes)) = parts_of(&r.plan) else {
                continue;
            };
            let steep = |f: &bimowl_geom::Face| 1.0f64.hypotenuse(f.percent() / 100.0);
            slabs.push(Plate {
                at: i,
                outer,
                holes,
                z0: it.solids.iter().map(|x| x.z0).fold(Mm::MAX, Mm::min),
                z1: it.solids.iter().map(|x| x.z1).fold(Mm::MIN, Mm::max),
                faces: r.whole().iter().map(|f| (&f.ring[..], steep(f))).collect(),
            });
            continue;
        }
        slabs.extend(it.solids.iter().filter_map(|x: &Prism| {
            let (outer, holes) = parts_of(&x.profile)?;
            Some(Plate {
                at: i,
                outer,
                holes,
                z0: x.z0,
                z1: x.z1,
                faces: Vec::new(),
            })
        }));
    }
    let mut open: BTreeMap<(usize, bool), f64> = BTreeMap::new();
    // floor by floor, so that a flat and its rooms count once
    let mut floors: Vec<Mm> = rooms.iter().filter(|r| !r.cold).map(|r| r.z0).collect();
    floors.sort_by(f64::total_cmp);
    floors.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    for z in floors {
        let here: Vec<&Room> = rooms.iter().filter(|r| (r.z0 - z).abs() < 1.0).collect();
        let top = here.iter().map(|r| r.z1).fold(Mm::MIN, Mm::max);
        let meets = |a: Mm, b: Mm| a < top + NEAR && b > z - NEAR;
        let others: Vec<&Room> = rooms.iter().filter(|r| meets(r.z0, r.z1)).collect();
        let plates: Vec<&Plate> = slabs.iter().filter(|s| meets(s.z0, s.z1)).collect();
        let rings = others.iter().map(|r| r.ring);
        let rings = rings.chain(plates.iter().map(|s| s.outer));
        let rings = rings.chain(
            plates
                .iter()
                .flat_map(|s| s.holes.iter().map(Vec::as_slice)),
        );
        let points: Vec<Point2> = rings.flatten().copied().collect();
        let xs = stops(points.iter().map(|q| q.x).collect());
        let ys = stops(points.iter().map(|q| q.y).collect());
        for x in xs.windows(2) {
            // only what this strip meets
            let mid = f64::midpoint(x[0], x[1]);
            let on = |ring: &[Point2]| {
                ring.iter().any(|q| q.x <= mid) && ring.iter().any(|q| q.x >= mid)
            };
            let here: Vec<&Room> = here.iter().copied().filter(|r| on(r.ring)).collect();
            if here.is_empty() {
                continue;
            }
            let plates: Vec<&Plate> = plates.iter().copied().filter(|s| on(s.outer)).collect();
            for y in ys.windows(2) {
                let q = Point2::new(f64::midpoint(x[0], x[1]), f64::midpoint(y[0], y[1]));
                // cold if any of those here is: a garage drawn in a house
                let mut at = here.iter().filter(|r| inside(q, r.ring));
                let Some(first) = at.next() else { continue };
                if first.cold || at.any(|r| r.cold) {
                    continue;
                }
                let Some(room) = own(here.iter().copied().filter(|r| inside(q, r.ring))) else {
                    continue;
                };
                let size = (x[1] - x[0]) * (y[1] - y[0]) / 1e6;
                let (z0, z1) = (first.z0, first.z1);
                let mid = f64::midpoint(z0, z1);
                let above = |r: &&Room| r.z0 > mid && r.z0 < z1 + NEAR && r.z1 > z1 + 300.0;
                let below = |r: &&Room| r.z1 < mid && r.z1 > z0 - NEAR;
                // nobody heats what is there: whether it is open
                let cold = |all: &mut dyn Iterator<Item = &Room>| {
                    let there: Vec<&Room> = all.filter(|r| inside(q, r.ring)).collect();
                    let none = there.iter().all(|r| r.cold);
                    there.first().filter(|_| none).map(|r| r.open)
                };
                let covered = covers(others.iter().copied().filter(above), q);
                let cold_up = match covered {
                    true => cold(&mut others.iter().copied().filter(above)),
                    false => None,
                };
                if !covered || cold_up.is_some() {
                    let on = plates
                        .iter()
                        .filter(|s| s.z1 > mid && s.z0 < z1 + NEAR && s.holds(q));
                    let on = on.min_by(|a, b| a.z0.total_cmp(&b.z0));
                    match on.map(|s| (s, &p.elements[s.at].data)) {
                        Some((s, ElementData::Slab(t))) => {
                            let (sums, by) = match cold_up {
                                Some(open) => (&mut between[usize::from(open)], 1.0),
                                None => (&mut *sums, s.steep(q)),
                            };
                            add(sums, Part::Roof, &t.slab_type, size * by, s.at, room.at);
                            // under another floor or roof, not a terrace
                            let next = |o: &Plate| o.z0 > s.z1 + HEAD && o.holds(q);
                            if cold_up.is_none()
                                && slabs.iter().any(next)
                                && walled(p, g, q, s.z1 + HEAD)
                            {
                                at_gap(sums, Part::Roof, &t.slab_type, size * by, room.at);
                            }
                        }
                        None if cold_up.is_some() => {}
                        _ => *open.entry((room.at, true)).or_default() += size,
                    }
                }
                let covered = covers(others.iter().copied().filter(below), q);
                let cold_down = match covered {
                    true => cold(&mut others.iter().copied().filter(below)),
                    false => None,
                };
                if !covered || cold_down.is_some() {
                    let on = plates.iter().filter(|s| {
                        s.z1 < mid && s.z1 > z0 - NEAR && s.faces.is_empty() && s.holds(q)
                    });
                    let on = on.max_by(|a, b| a.z1.total_cmp(&b.z1));
                    match on.map(|s| (s, &p.elements[s.at].data)) {
                        Some((s, ElementData::Slab(t))) => {
                            let within = cold_down == Some(false);
                            let part = match within || p.earth_at(q) >= s.z0 - 300.0 {
                                true => Part::Floor,
                                false => Part::Over,
                            };
                            let sums = match cold_down {
                                Some(open) => &mut between[usize::from(open)],
                                None => &mut *sums,
                            };
                            add(sums, part, &t.slab_type, size, s.at, room.at);
                            if part == Part::Over
                                && cold_down.is_none()
                                && walled(p, g, q, s.z0 - HEAD)
                            {
                                at_gap(sums, part, &t.slab_type, size, room.at);
                            }
                        }
                        None if cold_down.is_some() => {}
                        _ => *open.entry((room.at, false)).or_default() += size,
                    }
                }
            }
        }
    }
    let all = open.into_iter().map(|((r, up), m2)| (r, up, m2));
    all.collect()
}
