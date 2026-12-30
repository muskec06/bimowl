// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Lamps for a picture after sunset. They belong to the picture, not to the building: no output
//! but a rendering knows them. Which are on follows from where they are, so every run agrees.

use bimowl_core::math::Exact;
use bimowl_core::model::{COVE, Kind, Mm, Point2, Project};
use bimowl_geom::{Geometry, Item, Prism, Profile, poly, shots};

/// From lamp to lamp.
const PITCH: Mm = 2800.0;
/// Lamps in a square this wide have one switch: three to a side.
const BAY: Mm = 3.0 * PITCH;
/// A space up to this area in mm2 is a room, with small lamps set out in the room itself.
const ROOM: f64 = 60e6;
/// Heights a lamp is hung at.
const LOW: Mm = 2000.0;
const HIGH: Mm = 12_000.0;
/// How far below the slab beams, ducts and trays are looked for.
const UNDER: Mm = 1500.0;
/// Between a lamp and what it hangs from.
const GAP: Mm = 20.0;
/// Percent of the bays with light, and of those the warm ones.
const ON: u64 = 75;
const WARM: u64 = 72;
/// The same up to this height above the ground: shops, halls and houses are lit and warm.
const STREET: Mm = 7000.0;
const ON_STREET: u64 = 95;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    /// Middle of its underside.
    pub at: [Mm; 3],
    /// A small square one of a room, not the long one of a hall.
    pub small: bool,
    pub warm: bool,
    /// One of the model: what it gives in lm, and how wide it shines in mm, 0 for a spot.
    pub own: Option<(f64, Mm)>,
}

/// The lamps with a type that the model hangs under ceilings and on walls, by room. A light of the model
/// that names no type leaves its room to the usual ones.
fn own(p: &Project, g: &Geometry) -> Vec<(usize, Lamp)> {
    if p.types.lamps.is_empty() {
        return Vec::new();
    }
    let one = |x: bimowl_points::Point| {
        let (name, l) = bimowl_points::lamp(p, &x)?;
        let floor = g.items[x.room].solids.first()?.z0;
        if name == COVE {
            return None;
        }
        // before the face of its shape
        let (n, z) = match x.out {
            Some(n) => (n, x.z),
            None => (Point2::default(), x.z - 80.0),
        };
        let out = 80.0;
        let lumens = l.lumens * f64::from(x.count);
        let wide = if l.shape == "spot" { 0.0 } else { l.size };
        Some((
            x.room,
            Lamp {
                at: [x.at.x + n.x * out, x.at.y + n.y * out, floor + z],
                small: true,
                warm: true,
                own: Some((lumens, wide)),
            },
        ))
    };
    let all = bimowl_points::points(p, g).points;
    // the light of a pendant or a floor lamp is its shade
    all.into_iter()
        .filter(|x| !bimowl_glb::is_piece(p, x))
        .filter_map(one)
        .collect()
}

fn over(p: &Prism, q: Point2) -> bool {
    match &p.profile {
        Profile::Polygon { outer, holes } => {
            poly::inside(q, outer) && !holes.iter().any(|h| poly::inside(q, h))
        }
        Profile::Circle { center, radius } => (q.x - center.x).hypotenuse(q.y - center.y) < *radius,
    }
}

/// Lowest and highest x and y.
fn reach(p: &Prism) -> [Mm; 4] {
    match &p.profile {
        Profile::Polygon { outer, .. } => {
            let start = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
            outer.iter().fold(start, |r, q| {
                [r[0].min(q.x), r[1].min(q.y), r[2].max(q.x), r[3].max(q.y)]
            })
        }
        Profile::Circle { center: c, radius } => {
            [c.x - radius, c.y - radius, c.x + radius, c.y + radius]
        }
    }
}

/// A number from 0 to 99 that looks like chance and is not.
fn dice(words: &[i64]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for b in words.iter().flat_map(|w| w.to_le_bytes()) {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    // the low bits of this hash follow the last word too closely
    ((h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9) >> 32) % 100
}

struct Solid<'a> {
    item: &'a Item,
    body: &'a Prism,
    reach: [Mm; 4],
}

impl Solid<'_> {
    fn has(&self, q: Point2) -> bool {
        let r = &self.reach;
        r[0] < q.x && q.x < r[2] && r[1] < q.y && q.y < r[3] && over(self.body, q)
    }

    /// Whether it is solid there, not a hole.
    fn full(&self, q: Point2) -> bool {
        let b = self.body;
        let cut = |v: &Prism| v.z0 < b.z1 && b.z0 < v.z1 && over(v, q);
        !self.item.voids.iter().any(cut)
    }
}

/// Floor and ceiling of every storey at `q` a lamp can hang in; the ceiling less what is in the way.
fn storeys(solids: &[Solid], q: Point2, ground: Mm) -> Vec<(Mm, Mm)> {
    let here: Vec<&Solid> = solids.iter().filter(|s| s.has(q)).collect();
    let slabs = || {
        let slab = |s: &&&Solid| s.item.kind == Kind::Slab && s.full(q);
        here.iter().filter(slab).map(|s| s.body)
    };
    let mut out = Vec::new();
    for top in slabs() {
        let floors = slabs().map(|b| b.z1).chain([ground]);
        let floor = floors
            .filter(|z| *z < top.z0 - 1.0)
            .fold(f64::MIN, f64::max);
        let mut z = top.z0;
        for s in &here {
            let (z0, near) = (s.body.z0, s.body.z1 > top.z0 - UNDER && s.body.z0 < top.z0);
            match s.item.kind {
                Kind::Beam | Kind::Duct | Kind::Pipe | Kind::Tray if near => z = z.min(z0),
                Kind::Space => {
                    let parts = s.item.parts.iter().flat_map(|p| &p.solids);
                    let below = parts.filter(|b| floor < b.z0 && b.z0 < top.z0 && over(b, q));
                    z = below.map(|b| b.z0).fold(z, f64::min);
                }
                _ => {}
            }
        }
        let filled = |s: &&Solid| {
            let kind = matches!(s.item.kind, Kind::Wall | Kind::Column | Kind::Stair);
            kind && s.body.z0 < z && z - 100.0 < s.body.z1
        };
        // what is under the ground nobody sees
        if floor > ground - 1.0 && (LOW..HIGH).contains(&(z - floor)) && !here.iter().any(filled) {
            out.push((floor, z - GAP));
        }
    }
    out
}

/// Every lamp that is on.
pub fn lamps(p: &Project, g: &Geometry) -> Vec<Lamp> {
    let ground = shots::ground(p);
    let wanted = |k: Kind| !matches!(k, Kind::Opening | Kind::Door | Kind::Window | Kind::Railing);
    let items = g.items.iter().filter(|i| wanted(i.kind));
    let solids: Vec<Solid> = items
        .flat_map(|item| {
            item.solids.iter().map(move |body| Solid {
                item,
                body,
                reach: reach(body),
            })
        })
        .collect();
    let rooms: Vec<&Solid> = solids
        .iter()
        .filter(|s| s.item.kind == Kind::Space && s.body.profile.area() <= ROOM)
        .collect();
    // under a slope only what the model hangs there
    let sloped: Vec<&bimowl_geom::Item> = (g.items.iter()).filter(|i| !i.loft.is_empty()).collect();
    let aloft = |q: Point2, floor: Mm| {
        let mut all = sloped.iter();
        all.any(|i| (i.solids[0].z0 - floor).abs() < 500.0 && i.over(q).is_some())
    };
    let typed = own(p, g);
    let lit: Vec<&Item> = typed.iter().map(|x| &g.items[x.0]).collect();
    // where the model says which lamps hang the picture has no others
    let said = |q: Point2, floor: Mm| {
        let of = |i: &&Item| {
            let body = i.solids.first();
            body.is_some_and(|b| over(b, q) && (b.z0 - floor).abs() < 500.0)
        };
        lit.iter().any(of)
    };
    let mut out: Vec<Lamp> = typed.iter().map(|x| x.1).collect();
    let mut hang = |q: Point2, floor: Mm, z: Mm, small: bool, switch: [i64; 3]| {
        if aloft(q, floor) || said(q, floor) {
            return;
        }
        let street = floor < ground + STREET;
        let key = |what: i64| dice(&[switch[0], switch[1], switch[2], floor.round() as i64, what]);
        if key(1) < if street { ON_STREET } else { ON } {
            out.push(Lamp {
                at: [q.x, q.y, z],
                small,
                warm: street || key(2) < WARM,
                own: None,
            });
        }
    };
    for (i, r) in rooms.iter().enumerate() {
        let [x0, y0, x1, y1] = r.reach;
        let set = |a: Mm, b: Mm| {
            let n = ((b - a) / PITCH).round().max(1.0);
            (0..n as usize).map(move |i| a + (b - a) * (i as f64 + 0.5) / n)
        };
        for q in set(y0, y1).flat_map(|y| set(x0, x1).map(move |x| Point2::new(x, y))) {
            if !r.has(q) {
                continue;
            }
            for (floor, z) in storeys(&solids, q, ground) {
                if r.body.z0 < z && floor < r.body.z1 - 1.0 && floor > r.body.z0 - 500.0 {
                    hang(q, floor, z, true, [-1, i as i64, 0]);
                }
            }
        }
    }
    let slabs = solids.iter().filter(|s| s.item.kind == Kind::Slab);
    let Some([x0, y0, x1, y1]) = slabs.map(|s| s.reach).reduce(|a, b| {
        [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ]
    }) else {
        return out;
    };
    let count = |a: Mm, b: Mm| ((b - a) / PITCH).ceil() as usize;
    for (j, i) in (0..count(y0, y1)).flat_map(|j| (0..count(x0, x1)).map(move |i| (j, i))) {
        let at = |a: Mm, k: usize| a + PITCH * (k as f64 + 0.5);
        let q = Point2::new(at(x0, i), at(y0, j));
        let taken: Vec<&&Solid> = rooms.iter().filter(|r| r.has(q)).collect();
        let bay = |v: usize| (v as f64 * PITCH / BAY + 1e-6).floor() as i64;
        for (floor, z) in storeys(&solids, q, ground) {
            if !taken
                .iter()
                .any(|r| r.body.z0 < z && floor < r.body.z1 - 1.0)
            {
                hang(q, floor, z, false, [bay(i), bay(j), 0]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    fn of(src: &str) -> Vec<Lamp> {
        let l = MemLoader([("t.bimowl".to_string(), src.to_string())].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        lamps(&p, &bimowl_geom::build(&p))
    }

    const HALL: &str = "grid x A..C every 8400\ngrid y 1..3 every 4200\n\
        level L00 at 0 use t\nlevel L01 at 4000 use t\nlevel L02 at 8000 use t\n\
        level L03 at 12000 use t\n\
        type slab S thickness 200 material concrete\ntype beam B section 300x500 material concrete\n";

    #[test]
    fn a_hall_has_lamps_under_its_slab_by_whole_bays() {
        let all = of(&format!("{HALL}template t\n  slab S within A/1 .. C/3\n"));
        assert_eq!(
            all,
            of(&format!("{HALL}template t\n  slab S within A/1 .. C/3\n"))
        );
        assert!(all.iter().all(|l| !l.small));
        // nothing is under the lowest slab, nine to a bay under the others
        let at = |z: Mm| all.iter().filter(|l| l.at[2] == z).count();
        assert_eq!(at(3780.0), 18, "{all:?}");
        assert!(at(7780.0).is_multiple_of(9) && at(11780.0).is_multiple_of(9));
        assert_eq!(at(3780.0) + at(7780.0) + at(11780.0), all.len());
    }

    #[test]
    fn a_lamp_hangs_below_a_beam_and_a_room_has_its_own() {
        let all = of(&format!(
            "{HALL}template t\n  slab S within A/1 .. C/3\n  beam B along 2 from A to C\n  \
             space small within A/1 .. A/1+(3000,3000) as store\n"
        ));
        let low: Vec<&Lamp> = all.iter().filter(|l| l.at[2] < 3700.0).collect();
        assert!(
            low.iter().all(|l| l.at[1] == 4200.0) && low.len() == 6,
            "{low:?}"
        );
        let small: Vec<&Lamp> = all.iter().filter(|l| l.small).collect();
        assert_eq!(small[0].at[..2], [1500.0, 1500.0], "{small:?}");
        let near = |l: &&Lamp| l.at[2] == 3780.0 && l.at[0] < 3000.0 && l.at[1] < 3000.0;
        assert_eq!(all.iter().filter(near).count(), 1);
    }

    /// Six spots and one panel where the model has them, and nothing beside them; the other room has the
    /// usual ones of a picture.
    #[test]
    fn a_room_with_lamps_has_just_those() {
        let all = of(&format!(
            "{HALL}type lamp SPOT lumens 600 watts 7\ntype lamp TILE lumens 3000 watts 24 shape panel\n\
             points hall: SPOT x6, TILE centre\npoints side: light centre\ntemplate t\n  slab S within A/1 .. C/3\n\
             override L00\n  space hall within A/1 .. B/3 as hall\n  space side within B/1 .. C/2 as side\n"
        ));
        let own: Vec<(f64, Mm)> = all.iter().filter_map(|l| l.own).collect();
        assert_eq!(own.iter().filter(|x| **x == (600.0, 0.0)).count(), 6);
        assert_eq!(own.iter().filter(|x| **x == (3000.0, 600.0)).count(), 1);
        let low = all.iter().filter(|l| l.at[2] < 4000.0);
        let (hall, side): (Vec<&Lamp>, Vec<&Lamp>) = low.partition(|l| l.at[0] < 8400.0);
        assert_eq!(hall.len(), 7, "{hall:?}");
        assert!(!side.is_empty() && side.iter().all(|l| l.own.is_none()));
    }

    #[test]
    fn the_dice_are_fair_enough() {
        let on = (0..1000)
            .filter(|i| dice(&[*i, 3, 0, 4000, 1]) < ON)
            .count();
        assert!((700..800).contains(&on), "{on}");
    }
}
