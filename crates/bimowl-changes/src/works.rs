// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Work on a building that stands (D-184): how much of each element of the state before is taken
//! down, and how much of each of the state after is built. What stands is told by where it is, at
//! its height over ground, not by its name or level. A wall or floor of the same type in the same
//! plane stands as far as both states have it: a new door takes a piece out of its wall.

use crate::{Body, State, defined};
use bimowl_core::math::Exact;
use bimowl_core::model::{
    ElementData, ElementId, Kind, Mm, OpeningHost, Point2, Project, WallPath,
};
use bimowl_geom::poly::shared;
use bimowl_geom::{Geometry, Item, Prism, Profile};
use bimowl_qto::{Ground, Measure, Row, Sort, Takeoff, takeoff};
use std::collections::{HashMap, HashSet};

/// What is taken down and what is built.
#[derive(Debug, Clone, PartialEq)]
pub struct Works {
    /// How much of each element before goes, from 0 to 1; in the order of its project.
    pub down: Vec<f64>,
    /// How much of each element after is new.
    pub new: Vec<f64>,
    /// Quantities of both: what is built first, holes filled in too; then what goes (`Row::down`).
    /// Holes broken into what stands are openings that go. The finishes of rooms that go are
    /// layers, the rooms no rows.
    pub t: Takeoff,
}

/// The works on a building: those of its model, or none if it is all new.
pub fn of(p: &Project, g: &Geometry) -> Option<Works> {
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
        true => works(that, this),
        false => works(this, that),
    })
}

/// What costs money: the works on a building that stands, else all of it.
pub fn done(p: &Project, g: &Geometry) -> Takeoff {
    of(p, g).map_or_else(|| takeoff(p, g), |w| w.t)
}

/// Less than this share of an element is none, or all of it.
const SHARE: f64 = 0.002;

/// Something flat in its plane, with holes.
struct Flat {
    plane: String,
    outer: Vec<Point2>,
    holes: Vec<Vec<Point2>>,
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
            let off = (u.x * a.y - u.y * a.x).round();
            let turn = (u.x * 1e4).round();
            let holes = it.voids.iter().map(|v| {
                let r = ring(v);
                rect(range(r.iter().map(along)), (v.z0.max(z.0), v.z1.min(z.1)))
            });
            Some(Flat {
                plane: format!("wall {} {turn} {off}", w.wall_type),
                outer: rect(range([a, b].iter().map(along)), z),
                holes: holes.collect(),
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
            })
        }
        _ => None,
    }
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
            // new finishes make another room of it
            ElementData::Space(x) => format!("{} {}", x.usage, defined(s.p, Kind::Space, &x.usage)),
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
        r.q.retain(|x| {
            matches!(
                x.0,
                GrossSideArea | NetSideArea | Area | GlassArea | Volume | CoreVolume
            )
        });
        r.q.iter_mut().for_each(|x| x.1 *= v);
    }
    r
}

/// Adds the rows of `t` as far as `share` says.
fn add(out: &mut Takeoff, t: &Takeoff, share: &[f64], down: bool) {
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
        let v = of.get(&r.id)?;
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

/// What is done between the state `before` and the state `after`.
pub fn works(before: State, after: State) -> Works {
    let (a, b) = (look(before), look(after));
    let (down, new) = (apart(&a, &b), apart(&b, &a));
    let mut t = Takeoff {
        rows: Vec::new(),
        layers: Vec::new(),
        site: Vec::new(),
    };
    add(&mut t, after.t, &new, false);
    add(&mut t, before.t, &down, true);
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
    Works { down, new, t }
}
