// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How well a building keeps its warmth: the heat transfer coefficient (U, in W/m²K) of what lies between
//! its rooms and the air or the ground, the area of each, and the mean of all. A first estimate from
//! layers and types: no thermal bridges, no yearly demand, no certificate (D-009).
//!
//! U is 1 over the sum of what each layer resists and of both surfaces, as ISO 6946 adds them. Areas are
//! those of rooms: walls as `qto` measures them without their openings, roofs and floors as large as
//! the rooms under and over them, to the axes.

pub mod limits;
pub mod matter;
#[cfg(test)]
mod tests;

pub use limits::{limit, missing, warnings};
pub use matter::{Stuff, counted, stuff};

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Layer, Mm, Point2, Project, Wall};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Item, Prism, Profile, outward};
use bimowl_qto::{Measure, Takeoff};
use std::collections::{BTreeMap, BTreeSet};

/// Uses of rooms nobody heats; what lies between them and the others is not counted.
pub const COLD: [&str; 12] = [
    "garage", "parking", "carport", "balcony", "terrace", "loggia", "veranda", "porch", "attic",
    "shaft", "riser", "pool",
];
/// Places are asked at this distance.
const STEP: Mm = 250.0;
/// Cells of floors are at most so large.
const CELL: Mm = 500.0;
/// So far apart two rooms of a storey may be drawn: the wall between them.
const BETWEEN: Mm = 300.0;
/// A floor or roof lies at most so far from the room under or over it.
const NEAR: Mm = 1000.0;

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

    fn kind(self) -> Kind {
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
    ring: &'a [Point2],
    z0: Mm,
    z1: Mm,
    cold: bool,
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

type Sums = BTreeMap<(Part, String), (f64, Vec<usize>)>;

fn add(sums: &mut Sums, part: Part, name: &str, area: f64, at: usize) {
    let x = sums.entry((part, name.to_string())).or_default();
    x.0 += area;
    if !x.1.contains(&at) {
        x.1.push(at);
    }
}

pub fn envelope(p: &Project, g: &Geometry) -> Envelope {
    envelope_of(p, g, &bimowl_qto::takeoff(p, g))
}

/// The same with the takeoff that is there already.
pub fn envelope_of(p: &Project, g: &Geometry, t: &Takeoff) -> Envelope {
    let mut cold: Vec<String> = Vec::new();
    let mut rooms: Vec<Room> = Vec::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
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
            ring,
            z0: it.solids.iter().map(|x| x.z0).fold(Mm::MAX, Mm::min),
            z1: it.top(),
            cold: is_cold,
        });
    }
    let mut sums: Sums = BTreeMap::new();
    walls(p, g, t, &rooms, &mut sums);
    let open = plates(p, g, &rooms, &mut sums);
    let mut lines: Vec<Line> = sums
        .into_iter()
        .map(|((part, type_name), (area, elements))| Line {
            u: u(p, part, &type_name),
            part,
            type_name,
            area,
            elements,
        })
        .collect();
    lines.sort_by(|a, b| b.loss().total_cmp(&a.loss()));
    cold.sort();
    Envelope { lines, cold, open }
}

/// Whether a door or window is that of a heated room.
fn heated(it: &Item, rooms: &[Room]) -> bool {
    let Some(s) = it.solids.first() else {
        return false;
    };
    let Some((ring, _)) = parts_of(&s.profile) else {
        return false;
    };
    let n = ring.len() as f64;
    let (x, y) = ring
        .iter()
        .fold((0.0, 0.0), |a, q| (a.0 + q.x / n, a.1 + q.y / n));
    let z = f64::midpoint(s.z0, s.z1);
    rooms.iter().any(|r| {
        let ways = [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
        let near = |w: &(f64, f64)| inside(Point2::new(x + 350.0 * w.0, y + 350.0 * w.1), r.ring);
        !r.cold && r.z0 < z + NEAR && z - NEAR < r.z1 && ways.iter().any(near)
    })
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

/// Outer walls as far as they stand before rooms that are heated, with what is in them.
fn walls(p: &Project, g: &Geometry, t: &Takeoff, rooms: &[Room], sums: &mut Sums) {
    let rows: BTreeMap<_, _> = t.rows.iter().map(|r| (r.id.clone(), r)).collect();
    // level and name of those that count
    let mut hosts: BTreeSet<(&str, &str)> = BTreeSet::new();
    let aloft = g.items.iter().any(|it| !it.loft.is_empty());
    for (i, left) in outward(p, g).into_iter().enumerate() {
        let ElementData::Wall(w) = &p.elements[i].data else {
            continue;
        };
        let left = match w.under && aloft {
            true => under_a_roof(p, g, i, w, rooms),
            false => left,
        };
        let Some(left) = left else { continue };
        let (Some(line), Some(t)) = (p.wall_track(&w.path), p.types.wall.get(&w.wall_type)) else {
            continue;
        };
        let solids = &g.items[i].solids;
        let z0 = solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min);
        let z1 = solids.iter().map(|s| s.z1).fold(Mm::MIN, Mm::max);
        let z = f64::midpoint(z0, z1);
        let l = line.length();
        let n = (l / STEP).ceil().max(1.0);
        let out = if left { 1.0 } else { -1.0 };
        let (mut warm, mut not, mut earth) = (0, 0, 0);
        for k in 0..n as usize {
            let u = l * (k as f64 + 0.5) / n;
            let q = line.at(u, -out * (t.thickness / 2.0 + 150.0)).0;
            let here = |r: &&Room| r.z0 < z && z < r.z1 && inside(q, r.ring);
            match rooms.iter().find(here) {
                Some(r) if !r.cold => warm += 1,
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
        let e = &p.elements[i];
        hosts.insert((e.level.as_str(), e.name.as_str()));
        let row = rows.get(&p.elements[i].id());
        let area = row.and_then(|r| r.get(Measure::NetSideArea)).unwrap_or(0.0) * part;
        let part = match &t.curtain {
            Some(c) if c.blades.is_some() => continue,
            Some(_) => Part::Glass,
            None if buried => Part::Buried,
            None => Part::Wall,
        };
        add(sums, part, &w.wall_type, area, i);
    }
    for (i, e) in p.elements.iter().enumerate() {
        let (part, name, wall) = match &e.data {
            ElementData::Door(d) => (Part::Door, &d.door_type, &d.wall),
            ElementData::Window(w) => (Part::Window, &w.window_type, &w.wall),
            _ => continue,
        };
        let lies = matches!(&e.data, ElementData::Window(w) if w.lies.is_some());
        if !lies && !hosts.contains(&(e.level.as_str(), wall.as_str())) {
            continue;
        }
        if !heated(&g.items[i], rooms) {
            continue;
        }
        let size = match part {
            Part::Door => p.types.door.get(name).map(|t| t.width * t.height),
            _ => p.types.window.get(name).map(|t| t.width * t.height),
        };
        add(sums, part, name, size.unwrap_or(0.0) / 1e6, i);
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

/// Roofs and floors, as large as the heated rooms under and over them. Returns m² with neither.
fn plates(p: &Project, g: &Geometry, rooms: &[Room], sums: &mut Sums) -> f64 {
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
    let mut open = 0.0;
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
                let size = (x[1] - x[0]) * (y[1] - y[0]) / 1e6;
                let (z0, z1) = (first.z0, first.z1);
                let mid = f64::midpoint(z0, z1);
                let above = |r: &&Room| r.z0 > mid && r.z0 < z1 + NEAR && r.z1 > z1 + 300.0;
                let below = |r: &&Room| r.z1 < mid && r.z1 > z0 - NEAR;
                if !covers(others.iter().copied().filter(above), q) {
                    let on = plates
                        .iter()
                        .filter(|s| s.z1 > mid && s.z0 < z1 + NEAR && s.holds(q));
                    let on = on.min_by(|a, b| a.z0.total_cmp(&b.z0));
                    match on.map(|s| (s, &p.elements[s.at].data)) {
                        Some((s, ElementData::Slab(t))) => {
                            add(sums, Part::Roof, &t.slab_type, size * s.steep(q), s.at);
                        }
                        _ => open += size,
                    }
                }
                if !covers(others.iter().copied().filter(below), q) {
                    let on = plates.iter().filter(|s| {
                        s.z1 < mid && s.z1 > z0 - NEAR && s.faces.is_empty() && s.holds(q)
                    });
                    let on = on.max_by(|a, b| a.z1.total_cmp(&b.z1));
                    match on.map(|s| (s, &p.elements[s.at].data)) {
                        Some((s, ElementData::Slab(t))) => {
                            let part = match p.earth_at(q) >= s.z0 - 300.0 {
                                true => Part::Floor,
                                false => Part::Over,
                            };
                            add(sums, part, &t.slab_type, size, s.at);
                        }
                        _ => open += size,
                    }
                }
            }
        }
    }
    open
}
