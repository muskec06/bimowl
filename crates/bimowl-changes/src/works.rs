// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Work on a building that stands (D-184): how much of each element of the state before is taken
//! down, and how much of each of the state after is built. What stands is told by where it is, at
//! its height over ground, not by its name or level. A wall or floor of the same type in the same
//! plane stands as far as both states have it: a new door takes a piece out of its wall.

use crate::{Body, State};
use bimowl_core::math::Exact;
use bimowl_core::model::{
    Element, ElementData, ElementId, Kind, Level, Mm, OpeningHost, Point2, Project, Shaft, WallPath,
};
use bimowl_geom::poly::shared;
use bimowl_geom::{Geometry, Item, Prism, Profile};
use bimowl_qto::{Face, Ground, Measure, Row, Sort, Takeoff, takeoff};
use std::collections::{HashMap, HashSet};

/// What is taken down and what is built.
#[derive(Debug, Clone, PartialEq)]
pub struct Works {
    /// How much of each element before goes, from 0 to 1; in the order of its project.
    pub down: Vec<f64>,
    /// How much of each element after is new.
    pub new: Vec<f64>,
    /// The same of the pipes that were found, before and after, by their names.
    pub pipes: [Vec<(ElementId, f64)>; 2],
    /// Quantities of both: what is built first, holes filled in too; then what goes (`Row::down`).
    /// Holes broken into what stands are openings that go. The finishes of rooms that go are
    /// layers, the rooms no rows; of a room that stands only what is hung or painted anew.
    pub t: Takeoff,
    /// Lifts and shafts that stand, but stop at other levels or go further.
    pub altered: Vec<Altered>,
    /// What is asked of the electrician.
    pub power: crate::electric::Electric,
}

/// A lift, or a shaft of another kind, and the levels it serves before and after.
#[derive(Debug, Clone, PartialEq)]
pub struct Altered {
    pub kind: &'static str,
    pub name: String,
    pub levels: (Vec<String>, Vec<String>),
}

/// Both states of the model, before and after, each with its geometry and quantities.
fn both_states<T>(p: &Project, g: &Geometry, f: impl Fn(State, State) -> T) -> Option<T> {
    let (other, before) = match p.works.as_deref()? {
        bimowl_core::model::Works::Before(x) => (x, true),
        bimowl_core::model::Works::After(x) => (x, false),
    };
    let h = bimowl_geom::build(other);
    let (t, u) = (takeoff(p, g), takeoff(other, &h));
    let this = State { p, g, t: &t };
    let that = State {
        p: other,
        g: &h,
        t: &u,
    };
    Some(match before {
        true => f(that, this),
        false => f(this, that),
    })
}

/// The works on a building: those of its model, or none if it is all new.
pub fn of(p: &Project, g: &Geometry) -> Option<Works> {
    both_states(p, g, works)
}

/// What becomes of a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    Stands,
    Down,
    New,
}

/// An element, or what is left of it, as it comes down, stands or is new.
#[derive(Debug, Clone)]
pub struct Bodied {
    pub fate: Fate,
    pub item: Item,
    /// The level it is shown with: that of the state after at the height of its own.
    pub level: String,
    /// Where the other state has some of it: its own outline, and those there.
    pub apart: Option<(Flat, Vec<Flat>)>,
}

/// Levels and how high they are.
pub type Heights = Vec<(String, Mm)>;

/// Everything that is there before or after, once; what stands as it is after. Rooms and
/// furniture one carries out are left out. With the levels that go altogether, and their heights.
pub fn bodies(p: &Project, g: &Geometry) -> Option<(Vec<Bodied>, Heights)> {
    both_states(p, g, |before, after| {
        let (bp, ap) = (before.p, after.p);
        let gone: Vec<(String, String, Mm)> = (lost(bp, ap).into_iter())
            .map(|(l, name)| (l.name.clone(), name, l.elevation))
            .collect();
        let shown = |level: &str| {
            let own = gone.iter().find(|x| x.0 == level).map(|x| x.1.clone());
            let kept = || {
                let is = |l: &&Level| level_of(bp, l).is_some_and(|x| x.name == level);
                ap.levels.iter().find(is).map(|l| l.name.clone())
            };
            own.or_else(kept).unwrap_or_else(|| level.to_string())
        };
        let (a, b) = (look(before), look(after));
        let shares = [apart(&b, &a), apart(&a, &b)];
        let mut out = Vec::new();
        for (x, y, share, fate) in [
            (&b, &a, &shares[0], Fate::New),
            (&a, &b, &shares[1], Fate::Down),
        ] {
            let left = loose(x.s.p);
            let items: HashMap<_, _> = x.s.g.items.iter().map(|i| (&i.id, i)).collect();
            for (i, e) in x.s.p.elements.iter().enumerate() {
                let id = e.id();
                let Some(item) = items
                    .get(&id)
                    .filter(|_| e.kind() != Kind::Space && !left.contains(&id.to_string()))
                else {
                    continue;
                };
                let some = share[i] > 0.0 && share[i] < 1.0;
                let there = x.flats[i].as_ref().filter(|_| some).map(|f| {
                    let same = y.flats.iter().flatten().filter(|o| o.plane == f.plane);
                    (f.clone(), same.cloned().collect())
                });
                let one = |fate| Bodied {
                    fate,
                    item: (*item).clone(),
                    level: if fate == Fate::Down {
                        shown(&e.level)
                    } else {
                        e.level.clone()
                    },
                    apart: there.clone(),
                };
                if fate == Fate::New && share[i] < 1.0 {
                    out.push(one(Fate::Stands));
                }
                if share[i] > 0.0 {
                    out.push(one(fate));
                }
            }
        }
        let gone = gone.into_iter().map(|(_, name, z)| (name, z));
        (out, gone.collect())
    })
}

/// Furniture one carries out: no part of the works. What is built in and what has water is.
pub fn loose(p: &Project) -> HashSet<String> {
    let fixed = |e: &Element| match &e.data {
        ElementData::Piece(x) => {
            (p.types.piece(&x.piece_type)).is_some_and(|t| t.sanitary() || t.fitted())
        }
        _ => true,
    };
    let all = p.elements.iter().filter(|e| !fixed(e));
    all.map(|e| e.id().to_string()).collect()
}

/// The level of `p` that is where `l` of the other state is.
pub fn level_of<'a>(p: &'a Project, l: &Level) -> Option<&'a Level> {
    let near = |x: &&Level| (x.elevation - l.elevation).abs() < 1.0 && x.part == l.part;
    p.levels.iter().find(near).or_else(|| p.level(&l.name))
}

/// Levels of the state before that no level of the one after stands for, with a name for their plan: a
/// roof that comes to lie lower leaves `RF-before` where it was.
pub fn lost<'a>(b: &'a Project, a: &Project) -> Vec<(&'a Level, String)> {
    let kept: HashSet<&str> = (a.levels.iter())
        .filter_map(|l| level_of(b, l))
        .map(|l| l.name.as_str())
        .collect();
    let gone = b.levels.iter().filter(|l| !kept.contains(l.name.as_str()));
    let named = |l: &'a Level| match a.level(&l.name) {
        Some(_) => (l, format!("{}-before", l.name)),
        None => (l, l.name.clone()),
    };
    gone.map(named).collect()
}

/// What costs money: the works on a building that stands, else all of it.
pub fn done(p: &Project, g: &Geometry) -> Takeoff {
    of(p, g).map_or_else(|| takeoff(p, g), |w| w.t)
}

/// Less than this share of an element is none, or all of it.
const SHARE: f64 = 0.002;

/// Something flat in its plane, with holes: a wall from the side (along, up), a slab from above.
#[derive(Debug, Clone)]
pub struct Flat {
    plane: String,
    pub outer: Vec<Point2>,
    pub holes: Vec<Vec<Point2>>,
    /// Of a wall: which way it runs, and how far beside the origin.
    pub way: Option<(Point2, Mm)>,
}

impl Flat {
    fn net(&self) -> f64 {
        let holes = self.holes.iter().map(|h| shared(h, &self.outer));
        shared(&self.outer, &self.outer) - holes.sum::<f64>()
    }

    /// Area that is in both.
    fn both(&self, o: &Flat) -> f64 {
        let own: f64 = self.holes.iter().map(|h| shared(h, &o.outer)).sum();
        let other: f64 = o.holes.iter().map(|h| shared(h, &self.outer)).sum();
        let pairs = self
            .holes
            .iter()
            .flat_map(|h| o.holes.iter().map(move |k| (h, k)));
        // a hole of both counts once
        let twice: f64 = pairs.map(|(h, k)| shared(h, k)).sum();
        shared(&self.outer, &o.outer) - own - other + twice
    }
}

fn rect(s: (Mm, Mm), z: (Mm, Mm)) -> Vec<Point2> {
    [(s.0, z.0), (s.1, z.0), (s.1, z.1), (s.0, z.1)]
        .map(|q| Point2::new(q.0, q.1))
        .to_vec()
}

fn range(all: impl Iterator<Item = Mm>) -> (Mm, Mm) {
    all.fold((Mm::MAX, Mm::MIN), |r, v| (r.0.min(v), r.1.max(v)))
}

fn ring(p: &Prism) -> Vec<Point2> {
    match &p.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => {
            let (c, r) = (*center, *radius);
            let at = |x: Mm, y: Mm| Point2::new(c.x + x * r, c.y + y * r);
            vec![at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)]
        }
    }
}

/// A straight upright wall seen from the side, or a level slab from above.
fn flat(s: &State, i: usize, it: &Item) -> Option<Flat> {
    let e = &s.p.elements[i];
    if it.solids.is_empty() || it.pitched.is_some() {
        return None;
    }
    let z = (
        range(it.solids.iter().map(|x| x.z0)).0,
        range(it.solids.iter().map(|x| x.z1)).1,
    );
    match &e.data {
        ElementData::Wall(w) if w.lean == 0.0 && !matches!(w.path, WallPath::Arc { .. }) => {
            let (a, b) = s.p.wall_endpoints(&w.path)?;
            let far = (b.x - a.x).hypotenuse(b.y - a.y);
            let mut u = Point2::new((b.x - a.x) / far.max(1e-9), (b.y - a.y) / far.max(1e-9));
            if u.x < -1e-6 || (u.x.abs() <= 1e-6 && u.y < 0.0) {
                u = Point2::new(-u.x, -u.y);
            }
            let along = |q: &Point2| q.x * u.x + q.y * u.y;
            let beside = u.x * a.y - u.y * a.x;
            let off = beside.round();
            let turn = (u.x * 1e4).round();
            let holes = it.voids.iter().map(|v| {
                let r = ring(v);
                rect(range(r.iter().map(along)), (v.z0.max(z.0), v.z1.min(z.1)))
            });
            Some(Flat {
                plane: format!("wall {} {turn} {off}", w.wall_type),
                outer: rect(range([a, b].iter().map(along)), z),
                holes: holes.collect(),
                way: Some((u, beside)),
            })
        }
        // a room that grows needs a floor and paint only for what it grows by; another floor makes
        // another room of it, its walls and ceiling are told on their own
        ElementData::Space(x) => {
            let [one] = &it.solids[..] else { return None };
            let made = floor(s.p, &s.p.elements[i]);
            Some(Flat {
                plane: format!("space {} {made} {}", x.usage, z.0.round()),
                outer: ring(one),
                holes: Vec::new(),
                way: None,
            })
        }
        ElementData::Slab(x) => {
            let [one] = &it.solids[..] else { return None };
            let inner = match &one.profile {
                Profile::Polygon { holes, .. } => holes.clone(),
                Profile::Circle { .. } => Vec::new(),
            };
            Some(Flat {
                plane: format!("slab {} {}", x.slab_type, z.1.round()),
                outer: ring(one),
                holes: inner.into_iter().chain(it.voids.iter().map(ring)).collect(),
                way: None,
            })
        }
        _ => None,
    }
}

/// The corners of a car in plan, in tenths of a millimetre.
fn plan(it: &Item) -> Vec<(i64, i64)> {
    let corners = it.solids.iter().flat_map(ring);
    let tenth = |v: Mm| (v * 10.0).round() as i64;
    corners.map(|q| (tenth(q.x), tenth(q.y))).collect()
}

/// Lifts and shafts of both states, by name, that serve other levels than they did. Levels are the same
/// where they are at one height.
fn altered(a: &Project, b: &Project) -> Vec<Altered> {
    let stops = |p: &Project, s: &Shaft| -> Vec<(i64, String)> {
        let passed = p.elements.iter().find_map(|e| match &e.data {
            ElementData::Lift(x) if x.shaft == s.name => Some(&x.passes),
            _ => None,
        });
        let served = s
            .levels
            .iter()
            .filter(|l| !passed.is_some_and(|x| x.contains(l)));
        let each = served.filter_map(|l| {
            let at = p.level(l)?.elevation;
            Some((at.round() as i64, l.clone()))
        });
        each.collect()
    };
    let is_lift = |p: &Project, name: &str| {
        let mut all = p.elements.iter();
        all.any(|e| matches!(&e.data, ElementData::Lift(x) if x.shaft == name))
    };
    let mut out = Vec::new();
    for s in &b.shafts {
        // elsewhere it is another one
        let same = |x: &&Shaft| x.name == s.name && x.outline(a) == s.outline(b);
        let Some(was) = a.shafts.iter().find(same) else {
            continue;
        };
        let (x, y) = (stops(a, was), stops(b, s));
        if !x.iter().map(|l| l.0).eq(y.iter().map(|l| l.0)) {
            let names = |v: Vec<(i64, String)>| v.into_iter().map(|l| l.1).collect();
            out.push(Altered {
                kind: if is_lift(b, &s.name) { "lift" } else { "shaft" },
                name: s.name.clone(),
                levels: (names(x), names(y)),
            });
        }
    }
    out
}

/// The floor a room wears.
fn floor<'a>(p: &'a Project, room: &Element) -> &'a str {
    let f = p.worn(room).and_then(|f| f.floor.as_deref());
    f.unwrap_or("-")
}

/// How much of what each room of `a` wears on a face is not in `b`: there as much of it stands as rooms
/// that wear the same lie in its place.
fn coats(a: &Looked, b: &Looked) -> HashMap<(ElementId, Face), f64> {
    let worn = |x: &Looked, i: usize, face: Face| -> Option<String> {
        let f = x.s.p.worn(&x.s.p.elements[i])?;
        match face {
            Face::Floor => f.floor.clone(),
            Face::Walls => f.walls.clone(),
            Face::Skirting => f.skirting.clone(),
            Face::Ceiling => f.ceiling.as_ref().map(|c| {
                let edge = f
                    .border
                    .map(|b| format!(" border {:?} {} {} {}", b.side, b.width, b.drop, b.cove));
                format!("{c} {}{}", f.drop, edge.unwrap_or_default())
            }),
            _ => None,
        }
    };
    let rooms = |x: &Looked| -> Vec<usize> {
        let all = x.s.p.elements.iter().zip(&x.flats).enumerate();
        let all = all.filter(|(_, (e, f))| e.kind() == Kind::Space && f.is_some());
        all.map(|x| x.0).collect()
    };
    // rooms by the height of their floor
    let mut there: HashMap<i64, Vec<usize>> = HashMap::new();
    let height = |x: &Looked, i: usize| {
        let z = x.s.g.items[i].solids.first().map_or(0.0, |s| s.z0);
        z.round() as i64
    };
    for j in rooms(b) {
        there.entry(height(b, j)).or_default().push(j);
    }
    let mut out = HashMap::new();
    for i in rooms(a) {
        let Some(f) = &a.flats[i] else { continue };
        for face in [Face::Floor, Face::Walls, Face::Skirting, Face::Ceiling] {
            let Some(has) = worn(a, i, face) else {
                continue;
            };
            let same = there.get(&height(a, i)).into_iter().flatten();
            let same = same.filter(|j| worn(b, **j, face).as_ref() == Some(&has));
            let same = same.filter_map(|j| b.flats[*j].as_ref());
            let gone = 1.0 - same.map(|o| f.both(o)).sum::<f64>() / f.net().max(1.0);
            let share = match gone {
                v if v < SHARE => 0.0,
                v if v > 1.0 - SHARE => 1.0,
                v => v,
            };
            out.insert((a.s.p.elements[i].id(), face), share);
        }
    }
    out
}

/// One state, looked at for what of it is in the other.
struct Looked<'a> {
    s: State<'a>,
    flats: Vec<Option<Flat>>,
    /// What the others are and where.
    keys: Vec<String>,
}

fn look(s: State) -> Looked {
    let items: HashMap<_, _> = s.g.items.iter().map(|i| (&i.id, i)).collect();
    let mut flats = Vec::new();
    let mut keys = Vec::new();
    for (i, e) in s.p.elements.iter().enumerate() {
        let it = items.get(&e.id()).copied();
        flats.push(it.and_then(|it| flat(&s, i, it)));
        let name = match &e.data {
            ElementData::Space(x) => format!("{} {}", x.usage, floor(s.p, e)),
            // one that goes further down stands on another level
            ElementData::Lift(x) => format!("{} {:?}", x.lift_type, it.map(plan)),
            _ => e.type_name().unwrap_or("").to_string(),
        };
        let mut body = it.map_or_else(Body::default, |i| Body::of(i, 0.0));
        if let (Kind::Opening, Some(it)) = (e.kind(), it) {
            // a hole is where its middle is; it has no body in a wall
            body.points.retain(|_| !it.solids.is_empty());
        }
        let place = match &e.data {
            ElementData::Opening(o) => match &o.host {
                OpeningHost::Wall {
                    wall,
                    at,
                    width,
                    height,
                    sill,
                } => {
                    let z = s.p.level(&e.level).map_or(0.0, |l| l.elevation);
                    format!("{z} {wall} {at} {width} {height} {sill}")
                }
                OpeningHost::Slab { .. } => body.key(),
            },
            ElementData::Lift(_) => String::new(),
            _ => body.key(),
        };
        keys.push(format!("{} {name} {place}", e.kind()));
    }
    Looked { s, flats, keys }
}

/// How much of each element of `a` is not in `b`.
fn apart(a: &Looked, b: &Looked) -> Vec<f64> {
    let mut planes: HashMap<&str, Vec<&Flat>> = HashMap::new();
    for f in b.flats.iter().flatten() {
        planes.entry(&f.plane).or_default().push(f);
    }
    let there: HashSet<&str> = b.keys.iter().map(String::as_str).collect();
    let snap = |v: f64| match v {
        v if v < SHARE => 0.0,
        v if v > 1.0 - SHARE => 1.0,
        v => v,
    };
    let mut out: Vec<f64> = (a.flats.iter().zip(&a.keys))
        .zip(&a.s.t.rows)
        .map(|((f, key), row)| match f {
            Some(f) => {
                let same = planes.get(f.plane.as_str()).into_iter().flatten();
                let gone = f.net() - same.map(|o| f.both(o)).sum::<f64>();
                if snap(gone / f.net().max(1.0)) == 1.0 {
                    return 1.0;
                }
                // of its own area: corners of walls belong to one of the two
                let own = row
                    .get(Measure::NetSideArea)
                    .or_else(|| row.get(Measure::Area));
                if row.kind == Kind::Space {
                    return snap(gone / f.net().max(1.0));
                }
                snap(gone / (own.unwrap_or(0.0) * 1e6).max(1.0))
            }
            None => f64::from(u8::from(!there.contains(key.as_str()))),
        })
        .collect();
    // doors and windows go with their wall
    let elements = &a.s.p.elements;
    let walls: HashMap<(&str, &str), f64> = (elements.iter().zip(&out))
        .filter(|(e, _)| e.kind() == Kind::Wall)
        .map(|(e, v)| ((e.level.as_str(), e.name.as_str()), *v))
        .collect();
    for (e, v) in elements.iter().zip(&mut out) {
        let wall = match &e.data {
            ElementData::Door(d) => &d.wall,
            ElementData::Window(w) => &w.wall,
            ElementData::Parking(_) => {
                *v = 0.0;
                continue;
            }
            _ => continue,
        };
        if walls.get(&(e.level.as_str(), wall.as_str())) == Some(&1.0) {
            *v = 1.0;
        }
    }
    out
}

/// The part `v` of a row: a hole has no length and is no piece.
fn part(r: &Row, v: f64) -> Row {
    use Measure::*;
    let mut r = r.clone();
    if v < 1.0 {
        // a pipe or a duct has a length by its share too
        let runs = matches!(r.kind, Kind::Pipe | Kind::Duct);
        r.q.retain(|x| {
            runs || matches!(
                x.0,
                GrossSideArea | NetSideArea | Area | GlassArea | Volume | CoreVolume
            )
        });
        r.q.iter_mut().for_each(|x| x.1 *= v);
    }
    r
}

/// Adds the rows of `t` as far as `share` says.
fn add(
    out: &mut Takeoff,
    t: &Takeoff,
    share: &[f64],
    coats: &HashMap<(ElementId, Face), f64>,
    down: bool,
) {
    let takes = |r: &Row| r.kind != Kind::Opening && !(down && r.kind == Kind::Space);
    let first = out.rows.len();
    let mut at: Vec<Option<usize>> = Vec::new();
    let mut of = HashMap::new();
    for (r, v) in t.rows.iter().zip(share).map(|x| (x.0, *x.1)) {
        let some = v > 0.0 && takes(r);
        at.push(some.then_some(out.rows.len()));
        if v > 0.0 {
            of.insert(&r.id, v);
        }
        if some {
            out.rows.push(Row { down, ..part(r, v) });
        }
    }
    for r in &mut out.rows[first..] {
        r.within = r.within.and_then(|i| at[i]);
    }
    let layers = t.layers.iter().filter_map(|(f, r)| {
        let own = coats
            .get(&(r.id.clone(), *f))
            .filter(|_| r.kind == Kind::Space);
        let v = own.or_else(|| of.get(&r.id)).filter(|v| **v > 0.0)?;
        Some((
            *f,
            Row {
                down,
                ..part(r, *v)
            },
        ))
    });
    out.layers.extend(layers);
}

/// Pipes and ducts that were found (D-224), each part with its lines at their height over ground.
struct Laid(Vec<Found>);

struct Found {
    id: ElementId,
    diameter: Mm,
    level: String,
    of: (String, bool),
    lines: Vec<Line>,
}

pub(crate) type Line = [[Mm; 3]; 2];

impl Laid {
    fn of(p: &Project, g: &Geometry) -> Laid {
        let mut nets = bimowl_pipes::nets(p, g);
        nets.extend(bimowl_pipes::water(p, g));
        let all = bimowl_pipes::straight(p, &nets).into_iter().map(|x| {
            let up = p.level(&x.level).map_or(0.0, |l| l.elevation);
            let at = |(q, z): (Point2, Mm)| [q.x, q.y, up + z];
            let lines = x.lines.iter().map(|l| l.map(at)).collect();
            Found {
                id: x.id,
                diameter: x.diameter,
                level: x.level,
                of: (x.type_name, x.back),
                lines,
            }
        });
        let ducts = bimowl_air::parts(p, g).into_iter().map(|x| {
            let up = p.level(&x.level).map_or(0.0, |l| l.elevation);
            let at = |(q, z): (Point2, Mm)| [q.x, q.y, up + z];
            Found {
                id: x.id,
                diameter: x.diameter,
                level: x.level,
                of: (x.type_name, false),
                lines: x.lines.iter().map(|l| l.map(at)).collect(),
            }
        });
        Laid(all.chain(ducts).collect())
    }

    /// How much of each part has none of its type and size in its place in `other`.
    fn beyond(&self, other: &Laid) -> Vec<(ElementId, f64)> {
        // as `along` measures: the fall of a pipe is no length of its own
        let long = |l: &Line| (l[1][longest(l)] - l[0][longest(l)]).abs();
        let each = self.0.iter().map(|Found { id, of, lines, .. }| {
            let same = other.0.iter().filter(|x| x.of == *of);
            let same: Vec<_> = same.flat_map(|x| &x.lines).collect();
            let stands = |l: &Line| {
                let on: f64 = same.iter().map(|x| along(l, x)).sum();
                on.min(long(l))
            };
            let all: f64 = lines.iter().map(long).sum();
            let on: f64 = lines.iter().map(stands).sum();
            let share = 1.0 - on / all.max(1.0);
            let share = match share {
                v if v < 1e-3 => 0.0,
                v if v > 1.0 - 1e-3 => 1.0,
                v => v,
            };
            (id.clone(), share)
        });
        each.collect()
    }
}

/// A straight piece of a pipe that was found, and what becomes of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Piped {
    pub fate: Fate,
    /// Of the part it is a piece of, in its own state.
    pub id: ElementId,
    pub diameter: Mm,
    /// As the state after has it; of a level that goes, as its plan is named.
    pub level: String,
    /// `heating-16x2`
    pub type_name: String,
    pub back: bool,
    /// East, north and height over ground.
    pub line: [[Mm; 3]; 2],
}

/// Every pipe nobody wrote, before or after, once: where only a part of its way is the same, that part
/// stands. `None` without works.
pub fn pipes(p: &Project, g: &Geometry) -> Option<Vec<Piped>> {
    let (other, before) = match p.works.as_deref()? {
        bimowl_core::model::Works::Before(x) => (x, true),
        bimowl_core::model::Works::After(x) => (x, false),
    };
    let h = bimowl_geom::build(other);
    let ((bp, bg), (ap, ag)) = match before {
        true => ((other, &h), (p, g)),
        false => ((p, g), (other, &h)),
    };
    let (old, now) = (Laid::of(bp, bg), Laid::of(ap, ag));
    let gone = lost(bp, ap);
    let named = |l: &str| -> String {
        let of = gone.iter().find(|x| x.0.name == l).map(|x| x.1.clone());
        let same = || Some(level_of(ap, bp.level(l)?)?.name.clone());
        of.or_else(same).unwrap_or_else(|| l.to_string())
    };
    let mut out = Vec::new();
    for (here, there, fate) in [(&now, &old, Fate::New), (&old, &now, Fate::Down)] {
        for x in &here.0 {
            let level = match fate {
                Fate::Down => named(&x.level),
                _ => x.level.clone(),
            };
            let same = there.0.iter().filter(|y| y.of == x.of);
            let same: Vec<&Line> = same.flat_map(|y| &y.lines).collect();
            for l in &x.lines {
                for (line, stands) in pieces(l, &same) {
                    // what stands is told by the state after
                    if stands && fate == Fate::Down {
                        continue;
                    }
                    out.push(Piped {
                        fate: if stands { Fate::Stands } else { fate },
                        id: x.id.clone(),
                        diameter: x.diameter,
                        level: level.clone(),
                        type_name: x.of.0.clone(),
                        back: x.of.1,
                        line,
                    });
                }
            }
        }
    }
    Some(out)
}

/// The pieces of a line, and whether one of `same` lies on each.
pub(crate) fn pieces(l: &Line, same: &[&Line]) -> Vec<(Line, bool)> {
    let on = same.iter().filter(|x| along(l, x) > 0.0);
    let runs = longest(l);
    let long = l[1][runs] - l[0][runs];
    if long.abs() < 1.0 {
        return vec![(*l, on.count() > 0)];
    }
    // where each begins and ends, as shares of the line
    let share = |v: Mm| ((v - l[0][runs]) / long).clamp(0.0, 1.0);
    let spans: Vec<(f64, f64)> = on
        .map(|x| {
            let (a, b) = (share(x[0][runs]), share(x[1][runs]));
            (a.min(b), a.max(b))
        })
        .collect();
    let mut cuts: Vec<f64> = spans.iter().flat_map(|s| [s.0, s.1]).collect();
    cuts.extend([0.0, 1.0]);
    cuts.sort_by(f64::total_cmp);
    let at = |k: f64| -> [Mm; 3] { std::array::from_fn(|i| l[0][i] + (l[1][i] - l[0][i]) * k) };
    let mut out: Vec<(f64, f64, bool)> = Vec::new();
    for w in cuts.windows(2).filter(|w| (w[1] - w[0]) * long.abs() > 1.0) {
        let mid = (w[0] + w[1]) / 2.0;
        let stands = spans.iter().any(|s| s.0 <= mid && mid <= s.1);
        match out.last_mut() {
            Some(x) if x.2 == stands => x.1 = w[1],
            _ => out.push((w[0], w[1], stands)),
        }
    }
    out.iter().map(|x| ([at(x.0), at(x.1)], x.2)).collect()
}

/// The axis a line goes along.
fn longest(l: &Line) -> usize {
    let long = |i: usize| (l[1][i] - l[0][i]).abs();
    (0..3)
        .max_by(|i, j| long(*i).total_cmp(&long(*j)))
        .unwrap_or(0)
}

/// How far two lines along the axes lie on each other.
fn along(l: &Line, x: &Line) -> Mm {
    let span = |l: &Line, i: usize| (l[0][i].min(l[1][i]), l[0][i].max(l[1][i]));
    let runs = longest(l);
    let mut on = 0.0;
    for i in 0..3 {
        let ((a, b), (c, d)) = (span(l, i), span(x, i));
        if i == runs {
            on = (b.min(d) - a.max(c)).max(0.0);
        } else if (a - c).abs() > 1.0 || (b - d).abs() > 1.0 {
            return 0.0;
        }
    }
    on
}

/// What is done between the state `before` and the state `after`.
pub fn works(before: State, after: State) -> Works {
    let (a, b) = (look(before), look(after));
    let (down, new) = (apart(&a, &b), apart(&b, &a));
    let worn = [coats(&a, &b), coats(&b, &a)];
    let mut t = Takeoff {
        rows: Vec::new(),
        layers: Vec::new(),
        site: Vec::new(),
    };
    // pipes nobody wrote come after the elements in both takeoffs
    let (old, now) = (Laid::of(before.p, before.g), Laid::of(after.p, after.g));
    let pipes = [old.beyond(&now), now.beyond(&old)];
    let with = |v: &[f64], more: &[(ElementId, f64)]| -> Vec<f64> {
        let more = more.iter().map(|x| x.1);
        v.iter().copied().chain(more).collect()
    };
    add(&mut t, after.t, &with(&new, &pipes[1]), &worn[1], false);
    add(&mut t, before.t, &with(&down, &pipes[0]), &worn[0], true);
    // a terrace that stands as it stood is no work, whatever its number; earth is not put back
    let same = |x: &Ground, y: &Ground| (x.sort, &x.material, &x.q) == (y.sort, &y.material, &y.q);
    let mut stood = before.t.site.clone();
    for x in &after.t.site {
        match stood.iter().position(|y| same(x, y)) {
            Some(i) => drop(stood.remove(i)),
            None => t.site.push(x.clone()),
        }
    }
    stood.retain(|x| !matches!(x.sort, Sort::Cut | Sort::Fill));
    t.site
        .extend(stood.into_iter().map(|x| Ground { down: true, ..x }));
    // breaking through is part of taking down, where the wall or floor stands
    let elements = &after.p.elements;
    let hosts: HashMap<_, f64> = (elements.iter().map(|e| e.id()))
        .zip(new.iter().copied())
        .collect();
    for ((e, r), v) in elements.iter().zip(&after.t.rows).zip(&new) {
        let ElementData::Opening(o) = &e.data else {
            continue;
        };
        let host = match &o.host {
            OpeningHost::Wall { wall, .. } => (Kind::Wall, wall),
            OpeningHost::Slab { slab, .. } => (Kind::Slab, slab),
        };
        let host = ElementId::new(&e.level, host.0, host.1);
        if *v > 0.0 && hosts.get(&host).is_some_and(|h| *h < 1.0) {
            t.rows.push(Row {
                down: true,
                ..r.clone()
            });
        }
    }
    let altered = altered(before.p, after.p);
    let power = crate::electric::between((before.p, before.g), (after.p, after.g));
    t.rows.extend(power.rows());
    Works {
        down,
        new,
        pipes,
        t,
        altered,
        power,
    }
}
