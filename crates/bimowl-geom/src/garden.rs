// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Lamps of the garden, each by the thing it lights: posts beside paving, a spot at the foot of a tree, a
//! lamp under the water of a pool and one beside a door.

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Lights, Look, Mm, Outdoors, Patch, Point2, Project};

use crate::site::{FREE, Piece, ends, outer};
use crate::terraces::{Part, Sort};
use crate::{Item, Prism, Profile, poly::inside};

/// How high a post is, and its side.
const POST: (Mm, Mm) = (700.0, 90.0);
/// Its glowing part under the cap, and the cap.
const GLOW: (Mm, Mm) = (80.0, 40.0);
/// From the edge of the paving to its middle.
const BESIDE: Mm = 150.0;
/// The head of a spot: its side, how high, and how far from the trunk it stands.
const HEAD: (Mm, Mm, Mm) = (110.0, 160.0, 900.0);
/// How deep under the water a lamp is, and how wide.
const UNDER: Mm = 500.0;
const ROUND: Mm = 220.0;
/// Beside a door: how high, from its jamb, and the size of the lamp (wide, deep, high).
const HIGH: Mm = 1900.0;
const JAMB: Mm = 250.0;
const BRACKET: (Mm, Mm, Mm) = (100.0, 90.0, 220.0);
/// A door farther over the ground than this leads to a balcony.
const STOREY: Mm = 1500.0;

/// One lamp outside.
#[derive(Debug, Clone, PartialEq)]
pub struct Lit {
    pub kind: Outdoors,
    /// Where its light comes from, and the way it shines.
    pub at: Point2,
    pub z: Mm,
    pub way: [f64; 3],
    pub lumens: f64,
    pub watts: f64,
    /// Its type, if the line names one.
    pub lamp: Option<String>,
    /// Which line of the model it is from.
    pub line: usize,
    strip: Vec<Point2>,
    body: Vec<Piece>,
}

/// A square or box round `at`, `u` along its width.
fn ring(at: Point2, u: Point2, (w, d): (Mm, Mm)) -> Vec<Point2> {
    let on = |a: Mm, b: Mm| Point2::new(at.x + u.x * a - u.y * b, at.y + u.y * a + u.x * b);
    let (a, b) = (w / 2.0, d / 2.0);
    vec![on(-a, -b), on(a, -b), on(a, b), on(-a, b)]
}

fn block(ring: Vec<Point2>, z0: Mm, z1: Mm) -> Piece {
    Piece {
        solid: Prism {
            profile: Profile::poly(ring),
            z0,
            z1,
        },
        lean: None,
        band: false,
    }
}

/// Places about `every` apart from `lo` to `hi`, half of that from its ends.
fn steps(lo: Mm, hi: Mm, every: Mm) -> impl Iterator<Item = Mm> {
    let n = ((hi - lo) / every).round().max(1.0);
    (0..n as usize).map(move |i| lo + (hi - lo) * (i as Mm + 0.5) / n)
}

/// Along the longer side of a paving: of a path the western or southern one, of a terrace the one away from
/// the building.
fn beside(p: &Project, x: &Patch, every: Mm) -> Vec<Point2> {
    let Some(ring) = outer(p, x) else {
        return Vec::new();
    };
    let (w, e) = ends(ring.iter().map(|q| q.x));
    let (s, n) = ends(ring.iter().map(|q| q.y));
    let flat = e - w >= n - s;
    let v = match (flat, x.side) {
        (true, Look::North) => n + BESIDE,
        (true, _) => s - BESIDE,
        (false, Look::East) => e + BESIDE,
        (false, _) => w - BESIDE,
    };
    let at = |u: Mm| match flat {
        true => Point2::new(u, v),
        false => Point2::new(v, u),
    };
    let (lo, hi) = if flat { (w, e) } else { (s, n) };
    let all = steps(lo, hi, every).map(at);
    let (a, b) = match p.plot() {
        Some(x) => x,
        None => return Vec::new(),
    };
    // not in the street, in a pool or on other paving
    let free = |q: &Point2| {
        let mut all = p.site.patches.iter().filter_map(|x| outer(p, x));
        q.x > a.x && q.x < b.x && q.y > a.y && q.y < b.y && !all.any(|r| inside(*q, &r))
    };
    all.filter(free).collect()
}

/// The doors one enters from the garden on a side: the place of a lamp beside each, the way out of the house,
/// and the floor.
fn doors(p: &Project, items: &[Item], side: Option<Look>) -> Vec<(Point2, Point2, Mm)> {
    let rooms: Vec<(&str, &Vec<Point2>)> = (p.elements.iter().zip(items))
        .filter(|(e, _)| match &e.data {
            ElementData::Space(s) => !crate::furniture::open_air(&s.usage),
            _ => false,
        })
        .filter_map(|(e, it)| match &it.solids.first()?.profile {
            Profile::Polygon { outer, .. } => Some((e.level.as_str(), outer)),
            Profile::Circle { .. } => None,
        })
        .collect();
    let mut out = Vec::new();
    for (e, it) in p.elements.iter().zip(items) {
        let (true, Some(s)) = (it.kind == Kind::Door, it.solids.first()) else {
            continue;
        };
        let Profile::Polygon { outer, .. } = &s.profile else {
            continue;
        };
        let [a, b, c, ..] = outer[..] else { continue };
        // the longer edge of its hole runs along the wall
        let (a, b, c) = match long(a, b) >= long(b, c) {
            true => (a, b, c),
            false => (b, c, a),
        };
        let (wide, thick) = (long(a, b), long(b, c));
        let u = Point2::new((b.x - a.x) / wide, (b.y - a.y) / wide);
        let mid = Point2::new(f64::midpoint(a.x, c.x), f64::midpoint(a.y, c.y));
        let on = |along: Mm, off: Mm| {
            Point2::new(
                mid.x + u.x * along - u.y * off,
                mid.y + u.y * along + u.x * off,
            )
        };
        let within = |off: Mm| {
            let q = on(0.0, off);
            rooms.iter().any(|r| r.0 == e.level && inside(q, r.1))
        };
        let off = thick / 2.0 + 300.0;
        let k = match (within(off), within(-off)) {
            (false, true) => 1.0,
            (true, false) => -1.0,
            _ => continue,
        };
        let n = Point2::new(-u.y * k, u.x * k);
        let asked = side.is_none_or(|l| n.x * l.dir().x + n.y * l.dir().y > 0.7);
        if !asked || (s.z0 - p.earth(on(0.0, off * k))).abs() > STOREY {
            continue;
        }
        let at = on(wide / 2.0 + JAMB, k * (thick + BRACKET.1) / 2.0);
        out.push((at, n, s.z0));
    }
    out
}

/// What one line of the model lights.
fn line(p: &Project, items: &[Item], x: &Lights) -> Vec<Lit> {
    let (lumens, watts) = x.kind.usual();
    let own = x.lamp.as_ref().and_then(|n| p.types.lamps.get(n));
    let (lumens, watts) = own.map_or((lumens, watts), |l| (l.lumens, l.watts));
    let lit = |at: Point2, z: Mm, way: [f64; 3], strip: Vec<Point2>, body: Vec<Piece>| Lit {
        kind: x.kind,
        at,
        z,
        way,
        lumens,
        watts,
        lamp: x.lamp.clone(),
        line: 0,
        strip,
        body,
    };
    let here = |s: Look| x.side.is_none_or(|l| l == s);
    let every = x.every.unwrap_or(3000.0);
    let east = Point2::new(1.0, 0.0);
    let patches = |pool: bool| {
        let all = p.site.patches.iter();
        all.filter(move |q| q.rim.is_some() == pool && here(q.side))
    };
    match x.kind {
        Outdoors::Paving => patches(false)
            .flat_map(|q| beside(p, q, every))
            .map(|at| {
                let (high, side) = POST;
                let (z, face) = (p.earth(at), high - GLOW.0 - GLOW.1);
                let all = ring(at, east, (side, side));
                let core = ring(at, east, (side / 3.0, side / 3.0));
                let body = vec![
                    block(all.clone(), z, z + face),
                    block(core, z + face, z + face + GLOW.0),
                    block(all.clone(), z + face + GLOW.0, z + high),
                ];
                lit(at, z + face + GLOW.0 / 2.0, [0.0, 0.0, -1.0], all, body)
            })
            .collect(),
        Outdoors::Trees => {
            let Some((a, b)) = p.plot() else {
                return Vec::new();
            };
            let house = p.axes().unwrap_or((a, b));
            let house = Point2::new(
                f64::midpoint(house.0.x, house.1.x),
                f64::midpoint(house.0.y, house.1.y),
            );
            let all = crate::site::trees(p).into_iter().filter(|t| here(t.side));
            all.map(|t| {
                // on the side from where one looks at it: the street, or else the house
                let l = long(t.at, house).max(1.0);
                let u = match p.site.streets.iter().any(|x| x.side == t.side) {
                    true => t.side.dir(),
                    false => Point2::new((house.x - t.at.x) / l, (house.y - t.at.y) / l),
                };
                let (side, high, far) = HEAD;
                let at = Point2::new(t.at.x + u.x * far, t.at.y + u.y * far);
                let z = p.earth(at);
                let all = ring(at, u, (side, side));
                let body = vec![block(all.clone(), z, z + high)];
                lit(
                    at,
                    z + high + 10.0,
                    [-u.x * 0.35, -u.y * 0.35, 0.94],
                    all,
                    body,
                )
            })
            .collect()
        }
        Outdoors::Pool => {
            let mut out = Vec::new();
            for q in patches(true) {
                let (Some((c, d)), Some(top)) = (p.patch(q), p.patch_top(q)) else {
                    continue;
                };
                // in the long wall on the side of the house: it shines away from who sits there
                let flat = d.x - c.x >= d.y - c.y;
                let near = matches!(q.side, Look::South | Look::West);
                let (lo, hi) = if flat { (c.x, d.x) } else { (c.y, d.y) };
                let down = q.depth.map_or(0.0, |x| UNDER.min(x / 2.0));
                let z = top - FREE - down;
                for v in steps(lo, hi, every) {
                    let (wall, way) = match (flat, near) {
                        (true, true) => (Point2::new(v, d.y), Point2::new(0.0, -1.0)),
                        (true, false) => (Point2::new(v, c.y), Point2::new(0.0, 1.0)),
                        (false, true) => (Point2::new(d.x, v), Point2::new(-1.0, 0.0)),
                        (false, false) => (Point2::new(c.x, v), Point2::new(1.0, 0.0)),
                    };
                    let on = |by: Mm| Point2::new(wall.x + way.x * by, wall.y + way.y * by);
                    let u = Point2::new(-way.y, way.x);
                    let all = ring(on(15.0), u, (ROUND, 30.0));
                    let body = vec![block(all.clone(), z - ROUND / 2.0, z + ROUND / 2.0)];
                    out.push(lit(on(60.0), z, [way.x, way.y, 0.0], all, body));
                }
            }
            out
        }
        Outdoors::Doors => (doors(p, items, x.side).into_iter())
            .map(|(at, n, floor)| {
                let (wide, deep, high) = BRACKET;
                let z = floor + HIGH;
                let all = ring(at, Point2::new(-n.y, n.x), (wide, deep));
                let body = vec![block(all.clone(), z, z + high)];
                lit(at, z - 10.0, [0.0, 0.0, -1.0], all, body)
            })
            .collect(),
    }
}

fn long(a: Point2, b: Point2) -> Mm {
    (b.x - a.x).hypotenuse(b.y - a.y)
}

/// Every lamp outside, in the order of the lines; `light.3` is the third.
pub fn lamps(p: &Project, items: &[Item]) -> Vec<Lit> {
    let mut out: Vec<Lit> = Vec::new();
    for (i, x) in p.site.lights.iter().enumerate() {
        let all = line(p, items, x).into_iter();
        // where two lines name one thing one lamp is there
        let new = all.filter(|l| !out.iter().any(|o| long(o.at, l.at) < 200.0));
        let new: Vec<Lit> = new.map(|l| Lit { line: i, ..l }).collect();
        out.extend(new);
    }
    out
}

/// The lamps as things that are bought and built.
pub(crate) fn parts(p: &Project, items: &[Item]) -> Vec<Part> {
    let all = lamps(p, items).into_iter().enumerate();
    all.map(|(i, x)| Part {
        name: format!("light.{}", i + 1),
        sort: Sort::Light,
        look: match x.kind {
            Outdoors::Pool => "glass",
            _ => "steel",
        }
        .to_string(),
        strip: x.strip,
        pieces: x.body,
        length: 0.0,
        area: 0.0,
        volume: 0.0,
        risers: 0,
        plants: 0,
    })
    .collect()
}

/// So near a lamp one still sees where one goes.
const SEEN: Mm = 5000.0;

/// Paving from the house to a street that stays dark though the garden has lamps, by its place among
/// `site.patches`, and the farthest point of it from a lamp.
pub fn dark(p: &Project, items: &[Item]) -> Option<(usize, Mm)> {
    let all = lamps(p, items);
    if all.is_empty() {
        return None;
    }
    let (a, b) = p.plot()?;
    for (i, x) in p.site.patches.iter().enumerate() {
        let (true, Some((c, d))) = (x.rim.is_none() && x.gap < 500.0, p.patch(x)) else {
            continue;
        };
        let out = match x.side {
            Look::South => c.y - a.y,
            Look::North => b.y - d.y,
            Look::West => c.x - a.x,
            Look::East => b.x - d.x,
        };
        if out > 500.0 || !p.site.streets.iter().any(|s| s.side == x.side) {
            continue;
        }
        let along = |t: f64| match x.side {
            Look::South | Look::North => {
                Point2::new(f64::midpoint(c.x, d.x), c.y + (d.y - c.y) * t)
            }
            Look::West | Look::East => Point2::new(c.x + (d.x - c.x) * t, f64::midpoint(c.y, d.y)),
        };
        let near = |q: Point2| all.iter().map(|l| long(l.at, q)).fold(f64::MAX, f64::min);
        let worst = (0..=10).map(|k| near(along(f64::from(k) / 10.0)));
        let worst = worst.fold(0.0, f64::max);
        if worst > SEEN {
            return Some((i, worst));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    fn of(lines: &str) -> (Project, Vec<Lit>) {
        let src = format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nsite ground 8000 at -100\n\
             site street north width 7000\nsite paving north size 1500x8000\nsite trees east every 6000\n\
             site pool south gap 2000 size 6000x3000 depth 1400\n{lines}\n\
             type slab S thickness 200 material concrete\ntype wall W thickness 200 material masonry\n\
             type door D size 1000x2200\ntemplate t\n  slab S within A/1 .. B/2\n  wall W along *\n\
             \x20 door D on 2 between A and B at 2500\n  space living within A/1 .. B/2 as all\n"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = crate::build(&p);
        let all = lamps(&p, &g.items);
        (p, all)
    }

    #[test]
    fn lamps_stand_by_what_they_light() {
        let (_, all) = of(
            "site lights paving north every 4000\nsite lights pool\nsite lights trees\nsite lights doors",
        );
        let n = |k| all.iter().filter(|l| l.kind == k).count();
        assert_eq!((n(Outdoors::Paving), n(Outdoors::Pool)), (2, 2));
        assert_eq!((n(Outdoors::Trees), n(Outdoors::Doors)), (3, 1));
        // the lamp at the door is outside, under two metres over the floor, and shines down
        let door = all.iter().find(|l| l.kind == Outdoors::Doors).unwrap();
        assert!(
            door.at.y > 5100.0 && door.z < 2000.0 && door.way[2] < 0.0,
            "{door:?}"
        );
        // those of the pool are under its water
        let pool = all.iter().find(|l| l.kind == Outdoors::Pool).unwrap();
        assert!(pool.z < -500.0, "{pool:?}");
    }

    #[test]
    fn a_way_without_a_lamp_is_dark() {
        let of = |s: &str| {
            let (p, _) = of(s);
            dark(&p, &crate::build(&p).items).map(|x| x.0)
        };
        assert_eq!(of(""), None);
        assert_eq!(of("site lights pool"), Some(0));
        assert_eq!(of("site lights paving north"), None);
    }
}
