// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Homes: which rooms are one, how large they are, and which of them are the same.
//!
//! A home is the rooms with the same words before the last dot of their name, if one of them is a
//! living room or a `home` line speaks of it; a space of the use `flat` that nobody has divided
//! yet; or, in a house without dots, all rooms. Areas follow the planning regulation of Turkey
//! (docs/RULES.md, Homes): net between the walls, gross to the outside of the facade and to the
//! middle of what is shared.

mod area;
pub mod state;
pub mod sun;
#[cfg(test)]
mod tests;

pub use area::{Light, Owned, Shared, Size, highs, measure, nets, under};

use bimowl_core::model::{ElementData, HomeLine, Kind, Point2, Project, room_group};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Prism, Profile};
use std::collections::BTreeMap;

/// Uses that make a home of the rooms around them.
pub(crate) const LIVING: [&str; 3] = ["living", "lounge", "day"];
/// Uses of a building that is no house, beside offices, shops and schools.
const PUBLIC: [&str; 4] = ["cafe", "restaurant", "gallery", "auditorium"];
/// Rooms of a home that its net area leaves out, as the regulation says.
const ASIDE: [&str; 3] = ["garage", "parking", "plant"];
/// The name of a house whose rooms have no dots.
pub const HOUSE: &str = "home";

/// The words before the last dot in the name of a room. Two rooms of a use in one `rooms` line are
/// numbered (`flat-1.bedroom.2`): they belong to `flat-1` too.
pub fn home_of<'a>(name: &'a str, usage: &str) -> Option<&'a str> {
    let (home, last) = name.rsplit_once('.')?;
    let number = last.bytes().all(|b| b.is_ascii_digit());
    let of = home.strip_suffix(usage).and_then(|h| h.strip_suffix('.'));
    Some(of.filter(|_| number).unwrap_or(home))
}

/// The home a room belongs to, also where the whole building is one and its rooms have no dots.
pub fn home_at(p: &Project, room: usize) -> Option<&str> {
    let ElementData::Space(s) = &p.elements[room].data else {
        return None;
    };
    home_of(&p.elements[room].name, &s.usage).or_else(|| one_house(p).then_some(HOUSE))
}

/// Whether the building is one house: rooms to live in, none of them in a home with a name, and nothing public.
fn one_house(p: &Project) -> bool {
    let mut lives = false;
    for e in &p.elements {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let u = s.usage.as_str();
        if public(u) || room_group(u) == Some("home") {
            return false;
        }
        if LIVING.contains(&u) {
            if home_of(&e.name, u).is_some() {
                return false;
            }
            lives = true;
        }
    }
    lives
}

/// A lounge does not make a home of an office.
fn public(u: &str) -> bool {
    PUBLIC.contains(&u) || u != "study" && matches!(room_group(u), Some("work" | "meet" | "trade"))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Home {
    /// `flat-1`.
    pub name: String,
    /// One, or those a `home` line joins.
    pub levels: Vec<String>,
    /// `type A` of a `home` line.
    pub kind: Option<String>,
    /// Its rooms, as places in `Project::elements`.
    pub rooms: Vec<usize>,
    /// Its balconies and terraces that are spaces.
    pub open: Vec<usize>,
    /// Bedrooms and studies, and living rooms: `(2, 1)` is a 2+1. `None` while it has no rooms.
    pub mix: Option<(usize, usize)>,
}

impl Home {
    /// `L01/flat-1`, `L04..L05/loft`.
    pub fn id(&self) -> String {
        match self.levels.as_slice() {
            [] => self.name.clone(),
            [one] => format!("{one}/{}", self.name),
            [a, .., b] => format!("{a}..{b}/{}", self.name),
        }
    }

    /// `2+1`, or `-` while it is not divided.
    pub fn plan(&self) -> String {
        self.mix.map_or("-".into(), |(a, b)| format!("{a}+{b}"))
    }
}

pub(crate) fn ring(s: &Prism) -> Vec<Point2> {
    let mut v = match &s.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center: c, radius } => round(*c, *radius),
    };
    let twice: f64 = (0..v.len())
        .map(|i| (v[i], v[(i + 1) % v.len()]))
        .map(|(p, q)| p.x * q.y - q.x * p.y)
        .sum();
    if twice < 0.0 {
        v.reverse();
    }
    v
}

fn round(c: Point2, r: f64) -> Vec<Point2> {
    use bimowl_core::math::Exact;
    (0..24)
        .map(|i| {
            let (s, k) = (f64::from(i) * std::f64::consts::TAU / 24.0).sine_cosine();
            Point2::new(c.x + r * k, c.y + r * s)
        })
        .collect()
}

fn centre(v: &[Point2]) -> Point2 {
    let n = v.len().max(1) as f64;
    let sum = |f: fn(&Point2) -> f64| v.iter().map(f).sum::<f64>() / n;
    Point2::new(sum(|q| q.x), sum(|q| q.y))
}

/// Whether a room of a home counts in its net area: garages and plant rooms do not.
pub fn in_net(p: &Project, room: usize) -> bool {
    !matches!(&p.elements[room].data, ElementData::Space(s) if ASIDE.contains(&s.usage.as_str()))
}

/// Every home, level by level in the order its first room is written.
pub fn homes(p: &Project, g: &Geometry) -> Vec<Home> {
    let usage = |i: usize| match &p.elements[i].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    let line = |name: &str| -> Option<&HomeLine> {
        // the line that names it goes before one for all
        let own = p
            .homes
            .iter()
            .rev()
            .find(|h| !h.names.is_empty() && h.names(name));
        own.or_else(|| p.homes.iter().rev().find(|h| h.names.is_empty()))
    };
    let named = |name: &str| p.homes.iter().any(|h| !h.names.is_empty() && h.names(name));
    let rank: BTreeMap<&str, usize> = p
        .levels
        .iter()
        .enumerate()
        .map(|(i, l)| (l.name.as_str(), i))
        .collect();
    let level = |i: usize| rank.get(p.elements[i].level.as_str()).copied().unwrap_or(0);
    let spaces: Vec<usize> = (0..p.elements.len())
        .filter(|i| matches!(&p.elements[*i].data, ElementData::Space(s) if !s.massing))
        .collect();
    let whole = |i: usize| room_group(usage(i)) == Some("home");

    // a name made of grid references, as in `A-1.C-2`, is nobody's word
    let words = |i: usize| -> Option<&str> {
        let home = home_of(&p.elements[i].name, usage(i))?;
        let axis = |v: &[bimowl_core::model::Axis], w: &str| v.iter().any(|a| a.name == w);
        let all = || {
            p.grid
                .turned
                .iter()
                .map(|t| (&t.x, &t.y))
                .chain([(&p.grid.x, &p.grid.y)])
        };
        let corner = home
            .split_once('-')
            .is_some_and(|(x, y)| all().any(|(ax, ay)| axis(ax, x) && axis(ay, y)));
        (!corner).then_some(home)
    };
    // rooms by the words before the last dot
    let mut parts: Vec<((usize, &str), Vec<usize>)> = Vec::new();
    for &i in spaces.iter().filter(|i| !whole(**i)) {
        let Some(home) = words(i) else {
            continue;
        };
        let key = (level(i), home);
        match parts.iter_mut().find(|x| x.0 == key) {
            Some(x) => x.1.push(i),
            None => parts.push((key, vec![i])),
        }
    }
    parts.retain(|((_, name), rooms)| {
        named(name) || rooms.iter().any(|i| LIVING.contains(&usage(*i)))
    });
    // an outline of its own is a home while no room lies in it
    let outline = |i: usize| g.items[i].solids.first().map(ring).unwrap_or_default();
    for &i in spaces.iter().filter(|i| whole(**i)) {
        let v = outline(i);
        let divided = parts.iter().any(|((l, _), rooms)| {
            *l == level(i)
                && rooms
                    .iter()
                    .any(|r| *r != i && inside(centre(&outline(*r)), &v))
        });
        if !divided {
            parts.push(((level(i), p.elements[i].name.as_str()), vec![i]));
        }
    }
    if parts.is_empty() {
        let rooms: Vec<usize> = spaces
            .iter()
            .copied()
            .filter(|i| words(*i).is_none())
            .collect();
        if rooms.iter().any(|i| LIVING.contains(&usage(*i)))
            && !spaces.iter().any(|i| public(usage(*i)))
        {
            return vec![home(p, HOUSE, rooms, line(HOUSE), &usage, &level)];
        }
    }
    // the levels that a line joins
    let mut all: Vec<(usize, &str, Vec<usize>)> = Vec::new();
    for ((l, name), rooms) in parts {
        let joins = line(name).map_or(&[][..], |h| &h.joins);
        let one = |l: usize| joins.iter().any(|j| rank.get(j.as_str()) == Some(&l));
        let with = all.iter_mut().find(|x| x.1 == name && one(x.0) && one(l));
        match with {
            Some(x) => x.2.extend(rooms),
            None => all.push((l, name, rooms)),
        }
    }
    all.sort_by_key(|x| (x.2.iter().map(|i| level(*i)).min(), x.2[0]));
    all.into_iter()
        .map(|(_, name, rooms)| home(p, name, rooms, line(name), &usage, &level))
        .collect()
}

fn home<'a>(
    p: &'a Project,
    name: &str,
    all: Vec<usize>,
    line: Option<&HomeLine>,
    usage: &impl Fn(usize) -> &'a str,
    level: &impl Fn(usize) -> usize,
) -> Home {
    let mut levels: Vec<usize> = all.iter().map(|i| level(*i)).collect();
    levels.sort_unstable();
    levels.dedup();
    let group = |i: &usize| room_group(usage(*i)).unwrap_or_default();
    let (open, rooms): (Vec<usize>, Vec<usize>) = all.into_iter().partition(|i| group(i) == "out");
    let count = |f: &dyn Fn(&usize) -> bool| rooms.iter().filter(|i| f(i)).count();
    let divided = rooms.iter().any(|i| group(i) != "home");
    Home {
        name: name.to_string(),
        levels: levels.iter().map(|l| p.levels[*l].name.clone()).collect(),
        kind: line.and_then(|h| h.kind.clone()),
        mix: divided.then(|| {
            (
                count(&|i| group(i) == "night" || usage(*i) == "study"),
                count(&|i| LIVING.contains(&usage(*i))),
            )
        }),
        rooms,
        open,
    }
}

/// Rooms one sleeps or lives in that belong to no home, in a model that has some with a
/// `home` line.
pub fn strays(p: &Project, homes: &[Home]) -> Vec<usize> {
    if p.homes.is_empty() {
        return Vec::new();
    }
    let lived = |u: &str| {
        LIVING.contains(&u) || (u != "guest" && u != "room" && room_group(u) == Some("night"))
    };
    p.elements
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind() == Kind::Space)
        .filter(|(_, e)| matches!(&e.data, ElementData::Space(s) if !s.massing && lived(&s.usage)))
        .map(|(i, _)| i)
        .filter(|i| !homes.iter().any(|h| h.rooms.contains(i)))
        .collect()
}

/// Homes of one type; without a type, those that are the same.
pub struct Group<'a> {
    pub kind: Option<&'a str>,
    /// At least one.
    pub all: Vec<(&'a Home, &'a Size)>,
}

/// The types of a building, in the order in which their first home comes.
pub fn groups<'a>(
    p: &Project,
    g: &Geometry,
    homes: &'a [Home],
    sizes: &'a [Size],
) -> Vec<Group<'a>> {
    let mut out: Vec<Group> = Vec::new();
    for one in homes.iter().zip(sizes) {
        let kind = one.0.kind.as_deref();
        let is = |x: &&mut Group| {
            x.kind == kind && (kind.is_some() || same(p, g, x.all[0], one).is_ok())
        };
        match out.iter_mut().find(is) {
            Some(x) => x.all.push(one),
            None => out.push(Group {
                kind,
                all: vec![one],
            }),
        }
    }
    out
}

/// Whether two homes are the same, turned and mirrored allowed: the first room that says no.
/// `Ok(true)`: mirrored.
pub fn same(
    p: &Project,
    g: &Geometry,
    a: (&Home, &Size),
    b: (&Home, &Size),
) -> Result<bool, String> {
    use bimowl_core::math::Exact;
    type Room<'a> = (&'a str, f64, Point2);
    let list = |(h, s): (&Home, &Size)| -> Vec<(String, f64, Point2)> {
        let one = |(i, a): (&usize, &f64)| {
            let ElementData::Space(x) = &p.elements[*i].data else {
                return None;
            };
            let at = g.items[*i].solids.first().map(ring)?;
            Some((x.usage.clone(), *a, centre(&at)))
        };
        h.rooms.iter().zip(&s.rooms).filter_map(one).collect()
    };
    let (la, lb) = (list(a), list(b));
    let far = |v: &[(String, f64, Point2)]| -> Vec<Vec<f64>> {
        let d = |a: &Point2, b: &Point2| (a.x - b.x).hypotenuse(a.y - b.y);
        v.iter()
            .map(|x| v.iter().map(|y| d(&x.2, &y.2)).collect())
            .collect()
    };
    let (da, db) = (far(&la), far(&lb));
    let alike = |x: &(String, f64, Point2), y: &(String, f64, Point2)| {
        x.0 == y.0 && (x.1 - y.1).abs() < 0.05 + 0.005 * x.1
    };
    // rooms that have no partner of their size
    let mut free: Vec<usize> = (0..lb.len()).collect();
    for x in &la {
        match free.iter().position(|j| alike(x, &lb[*j])) {
            Some(k) => {
                free.remove(k);
            }
            None => {
                let near = |y: &&(String, f64, Point2)| y.0 == x.0;
                let there = free.iter().map(|j| &lb[*j]).filter(near).map(|y| y.1);
                let there = there.min_by(|p, q| (p - x.1).abs().total_cmp(&(q - x.1).abs()));
                return Err(match there {
                    Some(y) => format!("{} {:.1} m2, there {y:.1}", x.0, x.1),
                    None => format!("no {} there", x.0),
                });
            }
        }
    }
    if let Some(j) = free.first() {
        return Err(format!("one more {} there", lb[*j].0));
    }
    // and stand to each other in the same way
    let mut found: Vec<usize> = Vec::new();
    if !seat(&la, &lb, &da, &db, &alike, &mut found) {
        return Err("rooms of the same sizes, laid out otherwise".into());
    }
    let turn = |v: &[Room], k: [usize; 3]| {
        let [a, b, c] = k.map(|i| v[i].2);
        (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
    };
    let ra: Vec<Room> = la.iter().map(|x| (x.0.as_str(), x.1, x.2)).collect();
    let rb: Vec<Room> = lb.iter().map(|x| (x.0.as_str(), x.1, x.2)).collect();
    for k in 2..ra.len() {
        let here = turn(&ra, [0, 1, k]);
        if here.abs() > 1e5 {
            let there = turn(&rb, [found[0], found[1], found[k]]);
            return Ok((here > 0.0) != (there > 0.0));
        }
    }
    Ok(false)
}

type Listed = (String, f64, Point2);

/// Partners in `b` for the rooms of `a` that keep every distance.
fn seat(
    a: &[Listed],
    b: &[Listed],
    da: &[Vec<f64>],
    db: &[Vec<f64>],
    alike: &impl Fn(&Listed, &Listed) -> bool,
    found: &mut Vec<usize>,
) -> bool {
    let i = found.len();
    if i == a.len() {
        return true;
    }
    for j in 0..b.len() {
        let fits = !found.contains(&j)
            && alike(&a[i], &b[j])
            && found
                .iter()
                .enumerate()
                .all(|(k, f)| (da[i][k] - db[j][*f]).abs() < 60.0);
        if fits {
            found.push(j);
            if seat(a, b, da, db, alike, found) {
                return true;
            }
            found.pop();
        }
    }
    false
}
