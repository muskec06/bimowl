// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Which rooms burn together: rooms belong to one compartment where nothing between them holds a fire,
//! that is where they lie open to each other, a wall ends under the ceiling, a floor has a hole, or the type of a wall, floor, door or
//! window between them says fewer minutes than asked, or none. Smoke, sprinklers and what is put round
//! pipes and ducts where they pass are not looked at.

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Fire, Kind, Mm, OpeningHost, Point2, Project, Track};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};
use bimowl_qto::{Measure, Takeoff};
use bimowl_sides::Side;
use std::collections::{BTreeMap, BTreeSet};

/// Edges of rooms are asked at this distance, floors on a raster of twice as much.
const STEP: Mm = 125.0;
/// So far over the edge of a room the next is looked for.
const OVER: Mm = 100.0;
/// A floor lies at most so far from the room under or over it.
const NEAR: Mm = 1000.0;
/// Rooms with less than this open between them (mm, m²) only touch, or a pipe goes through.
const GAP: Mm = 400.0;
const HOLE: f64 = 0.25;
/// A joint under the ceiling is left for a slab that bends; more is open.
const JOINT: Mm = 60.0;

/// Why two rooms burn together.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// No wall between them.
    Open,
    /// A wall that ends so many mm under the ceiling, no beam on it.
    Low(u32),
    /// No floor between them; the stair that goes through, if one does.
    Hole(Option<String>),
    /// A hole in a wall.
    Gap,
    /// A wall, floor, door or window that holds less than asked, by its type.
    Weak(Kind, String),
}

/// One thing between two rooms that does not hold.
#[derive(Debug, Clone, PartialEq)]
pub struct Join {
    pub why: Why,
    pub rooms: [usize; 2],
    pub element: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Compartment {
    /// Places in `Project::elements`, in the order of the model.
    pub rooms: Vec<usize>,
    /// m² of its rooms, to the middle of their walls as drawn.
    pub area: f64,
    /// In the order of the building.
    pub levels: Vec<String>,
    /// What within it does not hold.
    pub joins: Vec<Join>,
}

/// What a border has to hold: `EI 30` where no `rule compartment fire` says more.
pub fn asked(p: &Project) -> Fire {
    let own = p.compartments.iter().find_map(|r| r.least.clone());
    own.unwrap_or(Fire {
        r: false,
        e: true,
        i: true,
        minutes: 30,
        by: None,
    })
}

/// Doors may hold 30 minutes less where 90 or more are asked, as building codes have it.
pub fn asked_of(kind: Kind, wall: &Fire) -> Fire {
    let less = kind == Kind::Door && wall.minutes >= 90;
    Fire {
        r: wall.r && kind != Kind::Door && kind != Kind::Window,
        minutes: wall.minutes - if less { 30 } else { 0 },
        ..wall.clone()
    }
}

struct Room<'a> {
    at: usize,
    ring: &'a [Point2],
    z0: Mm,
    z1: Mm,
    size: f64,
    /// xmin, ymin, xmax, ymax
    extent: [Mm; 4],
    /// The ceiling is level: not under a roof.
    level: bool,
}

impl Room<'_> {
    fn meets(&self, o: &Room, by: Mm) -> bool {
        let (a, b) = (&self.extent, &o.extent);
        a[0] <= b[2] + by && b[0] <= a[2] + by && a[1] <= b[3] + by && b[1] <= a[3] + by
    }

    fn high(&self, o: &Room) -> Mm {
        self.z1.min(o.z1) - self.z0.max(o.z0)
    }
}

fn extent(ring: &[Point2]) -> [Mm; 4] {
    let start = [Mm::MAX, Mm::MAX, Mm::MIN, Mm::MIN];
    ring.iter().fold(start, |[a, b, c, d], q| {
        [a.min(q.x), b.min(q.y), c.max(q.x), d.max(q.y)]
    })
}

fn outer(q: &Profile) -> Option<(&[Point2], &[Vec<Point2>])> {
    match q {
        Profile::Polygon { outer, holes } => Some((outer, holes)),
        Profile::Circle { .. } => None,
    }
}

fn signed(ring: &[Point2]) -> f64 {
    let next = ring.iter().cycle().skip(1);
    ring.iter()
        .zip(next)
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum::<f64>()
        / 2e6
}

fn rooms<'a>(p: &Project, g: &'a Geometry) -> Vec<Room<'a>> {
    let all = p.elements.iter().zip(&g.items).enumerate();
    all.filter_map(|(at, (e, it))| {
        let ElementData::Space(s) = &e.data else {
            return None;
        };
        let (ring, _) = outer(&it.solids.first()?.profile)?;
        (!s.massing).then(|| Room {
            at,
            ring,
            z0: it.solids.iter().map(|x| x.z0).fold(Mm::MAX, Mm::min),
            z1: it.top(),
            size: signed(ring).abs(),
            extent: extent(ring),
            level: it.pitched.is_none() && it.solids.len() == 1,
        })
    })
    .collect()
}

/// A wall as a line with what it covers.
struct Line {
    at: usize,
    track: Track,
    length: Mm,
    half: Mm,
    z0: Mm,
    z1: Mm,
}

fn lines(p: &Project, g: &Geometry) -> Vec<Line> {
    let all = p.elements.iter().zip(&g.items).enumerate();
    all.filter_map(|(at, (e, it))| {
        let ElementData::Wall(w) = &e.data else {
            return None;
        };
        let track = p.wall_track(&w.path)?;
        Some(Line {
            at,
            length: track.length(),
            track,
            half: p.types.wall.get(&w.wall_type)?.thickness / 2.0,
            z0: it.solids.iter().map(|x| x.z0).fold(Mm::MAX, Mm::min),
            z1: it.solids.iter().map(|x| x.z1).fold(Mm::MIN, Mm::max),
        })
    })
    .collect()
}

/// Rooms that share an edge with no wall on it, or one that leaves the ceiling free.
fn open(p: &Project, g: &Geometry, rooms: &[Room], lines: &[Line], out: &mut Vec<Join>) {
    // beams and columns close what a wall under them leaves
    let bars: Vec<(&[Point2], [Mm; 4], Mm, Mm)> = p
        .elements
        .iter()
        .zip(&g.items)
        .filter(|(e, _)| matches!(e.kind(), Kind::Beam | Kind::Column))
        .flat_map(|(_, it)| &it.solids)
        .filter_map(|s| outer(&s.profile).map(|(q, _)| (q, extent(q), s.z0, s.z1)))
        .collect();
    let decks: Vec<(&[Point2], [Mm; 4], Mm)> = (p.elements.iter().zip(&g.items))
        .filter(|(e, it)| e.kind() == Kind::Slab && it.pitched.is_none())
        .flat_map(|(_, it)| &it.solids)
        .filter_map(|s| outer(&s.profile).map(|(q, _)| (q, extent(q), s.z0)))
        .collect();
    let over = |q: Point2, e: &[Mm; 4], ring: &[Point2]| {
        q.x >= e[0] && q.x <= e[2] && q.y >= e[1] && q.y <= e[3] && inside(q, ring)
    };
    for (i, a) in rooms.iter().enumerate() {
        let next: Vec<&Room> = (rooms.iter().enumerate())
            .filter(|(k, b)| *k != i && a.high(b) > NEAR && a.meets(b, OVER))
            .map(|(_, b)| b)
            .collect();
        if next.is_empty() {
            continue;
        }
        let side = signed(a.ring).signum();
        let mut free: BTreeMap<usize, Mm> = BTreeMap::new();
        let mut low: BTreeMap<(usize, usize), (Mm, Mm)> = BTreeMap::new();
        for (q, r) in a.ring.iter().zip(a.ring.iter().cycle().skip(1)) {
            let l = (r.x - q.x).hypotenuse(r.y - q.y);
            if l < 1.0 {
                continue;
            }
            let d = Point2::new((r.x - q.x) / l, (r.y - q.y) / l);
            let n = (l / STEP).ceil();
            for k in 0..n as usize {
                let u = l * (k as f64 + 0.5) / n;
                let on = Point2::new(q.x + d.x * u, q.y + d.y * u);
                let to = Point2::new(on.x + d.y * OVER * side, on.y - d.x * OVER * side);
                // the smallest: a flat may be drawn with its rooms in it
                let there = next.iter().filter(|b| inside(to, b.ring));
                let Some(b) = there.min_by(|x, y| x.size.total_cmp(&y.size)) else {
                    continue;
                };
                // a wall as high as a person closes, a rail does not
                let z = a.z0.max(b.z0) + 1500.0;
                let here = lines.iter().filter(|w| {
                    if w.z0 > z || w.z1 < z {
                        return false;
                    }
                    let (along, off) = w.track.local(on);
                    off.abs() <= w.half + OVER && along > -OVER && along < w.length + OVER
                });
                let Some(w) = here.max_by(|x, y| x.z1.total_cmp(&y.z1)) else {
                    *free.entry(b.at).or_default() += l / n;
                    continue;
                };
                if a.at > b.at || !a.level || !b.level || w.z1 >= a.z1.min(b.z1) - JOINT {
                    continue;
                }
                let deck = decks
                    .iter()
                    .filter(|(r, e, low)| *low > z && over(on, e, r));
                let top = deck.map(|d| d.2).fold(Mm::MAX, Mm::min);
                // where no floor is over it nothing is said
                if top - w.z1 <= JOINT || top > a.z1.min(b.z1) {
                    continue;
                }
                let back = Point2::new(2.0 * on.x - to.x, 2.0 * on.y - to.y);
                let under = bars.iter().any(|(ring, e, z0, z1)| {
                    *z0 - w.z1 <= JOINT
                        && top - *z1 <= JOINT
                        && [on, to, back].into_iter().any(|q| over(q, e, ring))
                });
                if !under {
                    let x = low.entry((w.at, b.at)).or_default();
                    *x = (x.0 + l / n, x.1.max(top - w.z1));
                }
            }
        }
        for ((wall, b), (l, under)) in low {
            if l >= GAP {
                out.push(Join {
                    why: Why::Low(under.round() as u32),
                    rooms: [a.at, b],
                    element: Some(wall),
                });
            }
        }
        for (b, l) in free {
            let one = [a.at.min(b), a.at.max(b)];
            let known = out.iter().any(|j| j.why == Why::Open && j.rooms == one);
            if l >= GAP && !known {
                out.push(Join {
                    why: Why::Open,
                    rooms: one,
                    element: None,
                });
            }
        }
    }
}

struct Plate<'a> {
    ring: &'a [Point2],
    holes: &'a [Vec<Point2>],
    z0: Mm,
    z1: Mm,
}

/// Rooms over each other with no floor between them.
fn holes(p: &Project, g: &Geometry, rooms: &[Room], out: &mut Vec<Join>) {
    let mut plates: Vec<Plate> = Vec::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        if e.kind() != Kind::Slab {
            continue;
        }
        let whole = it.pitched.as_ref().map(|r| (&r.plan, it.top()));
        let low = it.solids.iter().map(|x| x.z0).fold(Mm::MAX, Mm::min);
        let of: Vec<(&Profile, Mm, Mm)> = match whole {
            Some((q, top)) => vec![(q, low, top)],
            None => it.solids.iter().map(|s| (&s.profile, s.z0, s.z1)).collect(),
        };
        for (q, z0, z1) in of {
            if let Some((ring, holes)) = outer(q) {
                plates.push(Plate {
                    ring,
                    holes,
                    z0,
                    z1,
                });
            }
        }
    }
    let stairs: Vec<(String, Vec<Point2>, Mm)> = (p.elements.iter().enumerate())
        .filter_map(|(i, e)| {
            let ElementData::Stair(s) = &e.data else {
                return None;
            };
            let foot = g.items[i].solids.iter().map(|x| x.z0);
            let foot = foot.fold(Mm::MAX, Mm::min);
            Some((e.id().to_string(), p.climb(&e.level, s)?.walk, foot))
        })
        .collect();
    // a shaft no stair goes through is closed by what stands round it, or where pipes pass
    let shafts: Vec<Vec<Point2>> = (p.shafts.iter())
        .map(|s| s.outline(p))
        .filter(|o| !stairs.iter().any(|s| s.1.iter().any(|q| inside(*q, o))))
        .collect();
    for a in rooms {
        for b in rooms {
            let over = b.z0 > a.z0 + NEAR && (b.z0 - a.z1).abs() < NEAR;
            if !over || !a.meets(b, 0.0) {
                continue;
            }
            let (x, y) = (&a.extent, &b.extent);
            let (x0, y0) = (x[0].max(y[0]), x[1].max(y[1]));
            let (x1, y1) = (x[2].min(y[2]), x[3].min(y[3]));
            let between: Vec<&Plate> = (plates.iter())
                .filter(|s| s.z1 > a.z1 - NEAR && s.z0 < b.z0 + NEAR && s.z0 > a.z0 && s.z1 < b.z1)
                .collect();
            let cell = STEP * 2.0;
            let (n, m) = (((x1 - x0) / cell).ceil(), ((y1 - y0) / cell).ceil());
            let mut free: Vec<Point2> = Vec::new();
            for i in 0..n.max(0.0) as usize {
                for j in 0..m.max(0.0) as usize {
                    let q = Point2::new(
                        x0 + (x1 - x0) * (i as f64 + 0.5) / n,
                        y0 + (y1 - y0) * (j as f64 + 0.5) / m,
                    );
                    let shut =
                        |s: &&Plate| inside(q, s.ring) && !s.holes.iter().any(|h| inside(q, h));
                    if !between.iter().any(shut)
                        && inside(q, a.ring)
                        && inside(q, b.ring)
                        && !shafts.iter().any(|o| inside(q, o))
                    {
                        free.push(q);
                    }
                }
            }
            let one = (x1 - x0) / n * (y1 - y0) / m / 1e6;
            if free.is_empty() || (free.len() as f64) * one < HOLE {
                continue;
            }
            let by = stairs.iter().find(|(_, walk, foot)| {
                (foot - a.z0).abs() < NEAR
                    && walk.iter().any(|w| {
                        let far = |q: &Point2| (q.x - w.x).hypotenuse(q.y - w.y);
                        free.iter().any(|q| far(q) < 600.0)
                    })
            });
            out.push(Join {
                why: Why::Hole(by.map(|s| s.0.clone())),
                rooms: [a.at, b.at],
                element: None,
            });
        }
    }
}

/// Openings in walls that nothing closes.
fn gaps(p: &Project, g: &Geometry, rooms: &[Room], out: &mut Vec<Join>) {
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Opening(o) = &e.data else {
            continue;
        };
        let OpeningHost::Wall {
            wall,
            at,
            width,
            height,
            sill,
        } = &o.host
        else {
            continue;
        };
        let host = p.elements.iter().zip(&g.items).find_map(|(x, it)| {
            let ElementData::Wall(w) = &x.data else {
                return None;
            };
            let own = x.level == e.level && x.name == *wall;
            own.then_some((w, it.solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min)))
        });
        let Some((w, foot)) = host else { continue };
        let (Some(track), Some(ty)) = (p.wall_track(&w.path), p.types.wall.get(&w.wall_type))
        else {
            continue;
        };
        let z = foot + sill + height / 2.0;
        let off = ty.thickness / 2.0 + OVER;
        let side = |by: Mm| {
            let q = track.at(at + width / 2.0, by * off).0;
            let here = rooms.iter().filter(|r| r.z0 < z && z < r.z1);
            let here = here.filter(|r| inside(q, r.ring));
            here.min_by(|a, b| a.size.total_cmp(&b.size)).map(|r| r.at)
        };
        if let (Some(a), Some(b)) = (side(1.0), side(-1.0))
            && a != b
        {
            out.push(Join {
                why: Why::Gap,
                rooms: [a, b],
                element: Some(i),
            });
        }
    }
}

/// Rooms with nothing between them: no wall, a wall that ends under the ceiling, a hole in a floor or
/// an opening in a wall.
pub fn open_between(p: &Project, g: &Geometry) -> Vec<Join> {
    openings(p, g, &rooms(p, g))
}

fn openings(p: &Project, g: &Geometry, all: &[Room]) -> Vec<Join> {
    let mut joins: Vec<Join> = Vec::new();
    open(p, g, all, &lines(p, g), &mut joins);
    holes(p, g, all, &mut joins);
    gaps(p, g, all, &mut joins);
    joins
}

/// The compartments of a building where their borders hold what is asked, the largest first.
pub fn compartments(p: &Project, g: &Geometry, t: &Takeoff, asked: &Fire) -> Vec<Compartment> {
    let all = rooms(p, g);
    let mut joins = openings(p, g, &all);
    for x in bimowl_sides::pieces(p, g, t) {
        let [Side::Room(a), Side::Room(b)] = x.sides else {
            continue;
        };
        let e = &p.elements[x.element];
        let ty = e.type_name().unwrap_or_default().to_string();
        let said = p.types.fire.get(&(e.kind(), ty.clone()));
        if a != b && !said.is_some_and(|f| f.meets(&asked_of(e.kind(), asked))) {
            joins.push(Join {
                why: Why::Weak(e.kind(), ty),
                rooms: [a, b],
                element: Some(x.element),
            });
        }
    }
    // a room drawn within another is the same place
    let within = |a: &Room, b: &Room| {
        a.size < b.size && a.high(b) > NEAR && a.meets(b, 0.0) && {
            let mid = a
                .ring
                .iter()
                .fold((0.0, 0.0), |m, q| (m.0 + q.x, m.1 + q.y));
            let n = a.ring.len() as f64;
            let mid = Point2::new(mid.0 / n, mid.1 / n);
            let near =
                |q: &Point2| Point2::new(q.x + (mid.x - q.x) * 0.02, q.y + (mid.y - q.y) * 0.02);
            a.ring.iter().all(|q| inside(near(q), b.ring))
        }
    };
    let mut nested: BTreeSet<usize> = BTreeSet::new();
    let mut root: BTreeMap<usize, usize> = all.iter().map(|r| (r.at, r.at)).collect();
    let tie = |a: usize, b: usize, root: &mut BTreeMap<usize, usize>| {
        let find = |mut x: usize| {
            while root[&x] != x {
                x = root[&x];
            }
            x
        };
        let (a, b) = (find(a), find(b));
        root.insert(a.max(b), a.min(b));
    };
    for a in &all {
        if let Some(b) = all.iter().find(|b| within(a, b)) {
            nested.insert(a.at);
            tie(a.at, b.at, &mut root);
        }
    }
    for j in &joins {
        tie(j.rooms[0], j.rooms[1], &mut root);
    }
    let of = |mut x: usize| {
        while root[&x] != x {
            x = root[&x];
        }
        x
    };
    let mut out: BTreeMap<usize, Compartment> = BTreeMap::new();
    let mut place: Vec<&Room> = all.iter().collect();
    place.sort_by(|a, b| a.z0.total_cmp(&b.z0).then(a.at.cmp(&b.at)));
    let sizes: BTreeMap<_, _> = (t.rows.iter())
        .filter_map(|r| Some((r.id.clone(), r.get(Measure::Area)?)))
        .collect();
    for r in place {
        let c = out.entry(of(r.at)).or_insert(Compartment {
            rooms: Vec::new(),
            area: 0.0,
            levels: Vec::new(),
            joins: Vec::new(),
        });
        c.rooms.push(r.at);
        let e = &p.elements[r.at];
        if !nested.contains(&r.at) {
            c.area += sizes.get(&e.id()).copied().unwrap_or(r.size);
        }
        if !c.levels.contains(&e.level) {
            c.levels.push(e.level.clone());
        }
    }
    for j in joins {
        if let Some(c) = out.get_mut(&of(j.rooms[0])) {
            c.joins.push(j);
        }
    }
    let mut out: Vec<Compartment> = out.into_values().collect();
    for c in &mut out {
        c.rooms.sort_unstable();
    }
    out.sort_by(|a, b| b.area.total_cmp(&a.area).then(a.rooms.cmp(&b.rooms)));
    out
}

impl Compartment {
    /// Uses of its rooms, those with the most m² first.
    pub fn uses(&self, p: &Project, t: &Takeoff) -> Vec<String> {
        let mut m2: BTreeMap<&str, f64> = BTreeMap::new();
        for r in &self.rooms {
            let e = &p.elements[*r];
            let ElementData::Space(s) = &e.data else {
                continue;
            };
            let row = t.rows.iter().find(|x| x.id == e.id());
            let size = row.and_then(|r| r.get(Measure::Area)).unwrap_or(0.0);
            *m2.entry(&s.usage).or_default() += size;
        }
        let mut v: Vec<(&str, f64)> = m2.into_iter().collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
        v.into_iter().map(|x| x.0.to_string()).collect()
    }

    /// What joins its rooms, each cause once with how often and where first: holes in floors, rooms
    /// that lie open, then types.
    pub fn why(&self, p: &Project) -> Vec<String> {
        let mut all: BTreeMap<Why, Vec<&Join>> = BTreeMap::new();
        for j in &self.joins {
            let why = match &j.why {
                Why::Hole(Some(_)) => Why::Hole(Some(String::new())),
                w => w.clone(),
            };
            all.entry(why).or_default().push(j);
        }
        let id = |i: usize| p.elements[i].id().to_string();
        let order = |w: &Why| match w {
            Why::Hole(Some(_)) => 0,
            Why::Hole(None) => 1,
            Why::Open => 2,
            Why::Low(_) => 3,
            Why::Gap => 4,
            Why::Weak(..) => 5,
        };
        let mut all: Vec<(Why, Vec<&Join>)> = all.into_iter().collect();
        all.sort_by_key(|x| order(&x.0));
        let say = |(why, of): (Why, Vec<&Join>)| {
            let [a, b] = of[0].rooms.map(id);
            let elements: BTreeSet<usize> = of.iter().filter_map(|j| j.element).collect();
            let n = match elements.len() {
                0 => of.len(),
                n => n,
            };
            let times = if n > 1 {
                format!(" x{n}, first")
            } else {
                String::new()
            };
            match &why {
                Why::Hole(Some(_)) => {
                    let Why::Hole(Some(stair)) = &of[0].why else {
                        return String::new();
                    };
                    format!("open round a stair{times} {stair} from {a} to {b}")
                }
                Why::Hole(None) => format!("a hole in the floor{times} between {a} and {b}"),
                Why::Open => format!("no wall{times} between {a} and {b}"),
                Why::Low(mm) => {
                    let first = elements.first().map_or(String::new(), |i| id(*i));
                    format!(
                        "a wall that ends {mm} mm under the ceiling{times} {first} between {a} and {b}"
                    )
                }
                Why::Gap => {
                    let first = elements.first().map_or(String::new(), |i| id(*i));
                    format!("an opening{times} {first} between {a} and {b}")
                }
                Why::Weak(kind, ty) => {
                    let said = match p.types.fire.get(&(*kind, ty.clone())) {
                        Some(f) => format!("holds {f}"),
                        None => "says no fire".into(),
                    };
                    let first = elements.first().map_or(String::new(), |i| id(*i));
                    format!("{kind} {ty} {said}: {}", (times + " " + &first).trim())
                }
            }
        };
        all.into_iter().map(say).collect()
    }
}
