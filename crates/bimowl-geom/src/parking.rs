// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Rows of parking bays (D-082): as many bays as fit on the floor beside a line, between the
//! columns, walls, ramps, stairs, voids and other rows that stand there. On the storey that meets the ground a
//! row may also lie on the plot beside the building, between its trees.

use crate::poly::inside;
use crate::{Geometry, Item, Mm, Point2, Prism, Profile, dist};
use bimowl_core::math::Exact;
use bimowl_core::model::{Element, ElementData, ElementId, Kind, Parking, Project};

/// Height of a bay: what stands lower or hangs higher is not in the way.
const TALL: Mm = 2000.0;
const TOL: Mm = 1.0;
/// A storey so far over the ground beside it still has its bays out there.
const OVER: Mm = 1500.0;

/// The line of a row: `u` along it, `v` towards the aisle.
struct Line {
    o: Point2,
    u: Point2,
    v: Point2,
    length: Mm,
}

impl Line {
    fn of(p: &Project, x: &Parking) -> Option<Line> {
        let (a, b) = p.wall_endpoints(&x.path)?;
        let (length, look) = (dist(a, b), x.aisle.dir());
        if length < TOL {
            return None;
        }
        let u = Point2::new((b.x - a.x) / length, (b.y - a.y) / length);
        let n = Point2::new(-u.y, u.x);
        let k = if n.x * look.x + n.y * look.y < 0.0 {
            -1.0
        } else {
            1.0
        };
        let v = Point2::new(n.x * k, n.y * k);
        Some(Line { o: a, u, v, length })
    }

    fn to(&self, q: Point2) -> (Mm, Mm) {
        let d = Point2::new(q.x - self.o.x, q.y - self.o.y);
        (
            d.x * self.u.x + d.y * self.u.y,
            d.x * self.v.x + d.y * self.v.y,
        )
    }

    fn at(&self, u: Mm, v: Mm) -> Point2 {
        Point2::new(
            self.o.x + self.u.x * u + self.v.x * v,
            self.o.y + self.u.y * u + self.v.y * v,
        )
    }
}

/// Corners as (along, across) of the line.
type Ring = Vec<(Mm, Mm)>;

fn ring(l: &Line, p: &Profile) -> Ring {
    match p {
        Profile::Polygon { outer, .. } => outer.iter().map(|q| l.to(*q)).collect(),
        Profile::Circle { center, radius } => (0..24)
            .map(|k| {
                let t = f64::from(k) * std::f64::consts::TAU / 24.0;
                l.to(Point2::new(
                    center.x + radius * t.cosine(),
                    center.y + radius * t.sine(),
                ))
            })
            .collect(),
    }
}

/// The part of `r` where `side` is positive (Sutherland and Hodgman).
fn half(r: &Ring, side: impl Fn((Mm, Mm)) -> Mm) -> Ring {
    let mut out = Vec::new();
    for i in 0..r.len() {
        let (a, b) = (r[i], r[(i + 1) % r.len()]);
        let (da, db) = (side(a), side(b));
        if da > 0.0 {
            out.push(a);
        }
        if (da > 0.0) != (db > 0.0) {
            let t = da / (da - db);
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    out
}

fn strip(r: &Ring, v0: Mm, v1: Mm) -> Ring {
    half(&half(r, |q| q.1 - v0 - TOL), |q| v1 - TOL - q.1)
}

fn range(it: impl Iterator<Item = Mm>) -> Option<(Mm, Mm)> {
    let (a, b) = it.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)));
    (a <= b).then_some((a, b))
}

/// What stands on the floor at `z` of the level of item `me`, before item `end`.
fn standing(items: &[Item], me: usize, end: usize, z: Mm, l: &Line) -> Vec<(usize, Ring)> {
    let level = items[me].id.level();
    let mut out = Vec::new();
    for (j, it) in items.iter().enumerate() {
        let known = match it.kind {
            Kind::Wall | Kind::Column | Kind::Stair | Kind::Ramp | Kind::Opening => true,
            Kind::Parking => j < end,
            _ => false,
        };
        if !known || j == me || it.id.level() != level {
            continue;
        }
        let hole = it.kind == Kind::Opening;
        let here = |s: &&Prism| match hole {
            true => s.z0 < z && s.z1 > z - TOL,
            false => s.z0 < z + TALL && s.z1 > z + 10.0,
        };
        let solids = it.solids.iter().filter(here);
        out.extend(solids.map(|s| (j, ring(l, &s.profile))));
    }
    out
}

/// A line along a wall means its face: how far that is from the line.
fn face(items: &[Item], near: &[(usize, Ring)], l: &Line) -> Mm {
    let mut back = 0.0;
    for (j, r) in near {
        if items[*j].kind == Kind::Wall
            && let Some((u, v)) = range(r.iter().map(|q| q.0)).zip(range(r.iter().map(|q| q.1)))
            && u.1 - u.0 > v.1 - v.0
            && v.1 - v.0 < 1000.0
            && u.1 > TOL
            && u.0 < l.length - TOL
            && v.0 <= TOL
            && v.1 > back
        {
            back = v.1;
        }
    }
    back
}

/// A row that could be longer: how many bays its line has room for, how many stand, and the
/// items that take the rest, those that take most first.
#[derive(Debug, Clone, PartialEq)]
pub struct Short {
    pub row: usize,
    pub room: usize,
    pub bays: usize,
    pub taken_by: Vec<usize>,
    /// Longest stretch of the line with nothing on it.
    pub gap: Mm,
    /// Width of one bay.
    pub width: Mm,
}

/// Every row with fewer bays than its line has room for, in model order.
pub fn short(p: &Project, g: &Geometry) -> Vec<Short> {
    let mut out = Vec::new();
    for (row, e) in p.elements.iter().enumerate() {
        let ElementData::Parking(x) = &e.data else {
            continue;
        };
        let (Some(l), Some(z)) = (Line::of(p, x), p.level(&e.level).map(|v| v.elevation)) else {
            continue;
        };
        let near = standing(&g.items, row, row, z, &l);
        let back = face(&g.items, &near, &l);
        let mut wide: Vec<(Mm, usize)> = Vec::new();
        let mut taken = vec![(l.length, l.length)];
        for (j, r) in &near {
            let r = strip(r, back, back + x.bay.1);
            let r = half(&half(&r, |q| q.0 - TOL), |q| l.length - TOL - q.0);
            if let Some((a, b)) = range(r.iter().map(|q| q.0)) {
                taken.push((a, b));
                match wide.iter_mut().find(|w| w.1 == *j) {
                    Some(w) => w.0 += b - a,
                    None => wide.push((b - a, *j)),
                }
            }
        }
        wide.sort_by(|a, b| b.0.total_cmp(&a.0));
        taken.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut gap, mut free) = (0.0, 0.0);
        for (a, b) in taken {
            gap = f64::max(gap, a - free);
            free = f64::max(free, b);
        }
        let s = Short {
            row,
            room: ((l.length + TOL) / x.bay.0).floor().max(0.0) as usize,
            bays: g.items[row].solids.len(),
            taken_by: wide.into_iter().map(|w| w.1).collect(),
            gap,
            width: x.bay.0,
        };
        if s.bays < s.room {
            out.push(s);
        }
    }
    out
}

/// Whether a bay may lie on the open ground: on the plot, in no pool, on no tree, with the storey at `z` near it.
struct Yard {
    plot: Option<(Point2, Point2)>,
    pools: Vec<(Point2, Point2)>,
    trees: Vec<Point2>,
}

impl Yard {
    fn of(p: &Project, level: &str) -> Yard {
        // of the storeys near the ground only the lowest
        let near = |z: Mm| z > p.earth_ends().0 - 300.0 && z < p.earth_ends().1 + OVER;
        let first = p.levels.iter().find(|l| near(l.elevation));
        let pools = p.site.patches.iter().filter(|x| x.rim.is_some());
        Yard {
            plot: p.plot().filter(|_| first.is_some_and(|l| l.name == level)),
            pools: pools.filter_map(|x| p.patch(x)).collect(),
            trees: crate::site::trees(p).iter().map(|t| t.at).collect(),
        }
    }

    fn holds(&self, corners: &[Point2]) -> bool {
        let Some((a, b)) = self.plot else {
            return false;
        };
        let on = |q: &Point2| q.x > a.x && q.x < b.x && q.y > a.y && q.y < b.y;
        let wet = corners.iter().any(|q| {
            let mut all = self.pools.iter();
            all.any(|(a, b)| q.x > a.x && q.x < b.x && q.y > a.y && q.y < b.y)
        });
        corners.iter().all(on) && !wet && !self.trees.iter().any(|t| inside(*t, corners))
    }
}

/// One more row on a level, with the bays that fit beside all there is.
pub fn add(p: &mut Project, g: &mut Geometry, level: &str, name: &str, row: Parking) {
    let id = ElementId::new(level, Kind::Parking, name);
    g.items.push(Item::empty(id, Kind::Parking));
    let z = p.level(level).map_or(0.0, |l| l.elevation);
    let me = g.items.len() - 1;
    g.items[me].solids = bays(p, &g.items, me, &row, z);
    p.elements.push(Element {
        level: level.into(),
        name: name.into(),
        data: ElementData::Parking(row),
        arcs: Vec::new(),
    });
}

/// The bays of row `me`, from the start of its line to the end.
pub(crate) fn bays(p: &Project, items: &[Item], me: usize, x: &Parking, z: Mm) -> Vec<Prism> {
    let Some(l) = Line::of(p, x) else {
        return Vec::new();
    };
    let (width, depth) = x.bay;
    let near = standing(items, me, me, z, &l);
    let back = face(items, &near, &l);
    let mut taken: Vec<(Mm, Mm)> = near
        .iter()
        .filter_map(|(_, r)| range(strip(r, back, back + depth).iter().map(|q| q.0)))
        .collect();
    taken.push((l.length, l.length));
    taken.sort_by(|a, b| a.0.total_cmp(&b.0));
    let floors: Vec<&[Point2]> = items
        .iter()
        .filter(|it| it.kind == Kind::Slab && it.id.level() == items[me].id.level())
        .flat_map(|it| &it.solids)
        .filter_map(|s| match &s.profile {
            Profile::Polygon { outer, .. } => Some(outer.as_slice()),
            Profile::Circle { .. } => None,
        })
        .collect();
    let yard = Yard::of(p, items[me].id.level());
    let mut out = Vec::new();
    let mut free = 0.0;
    for (from, to) in taken {
        let gap = from.min(l.length) - free;
        let n = ((gap + TOL) / width).floor().max(0.0);
        // what is left over goes to both sides, for the doors
        let first = free + (gap - n * width) / 2.0;
        for k in 0..n as usize {
            let u = first + k as Mm * width;
            let corners = [(u, 0.0), (u + width, 0.0), (u + width, depth), (u, depth)];
            let corners = corners.map(|(a, v)| {
                let a = a + if a > u { -10.0 } else { 10.0 };
                l.at(a, back + v + if v > 0.0 { -10.0 } else { 10.0 })
            });
            let on = |q: &&Point2| floors.iter().any(|f| inside(**q, f));
            let under = corners.iter().filter(on).count();
            let yards = under == 0 && !floors.is_empty() && yard.holds(&corners);
            if floors.is_empty() || under == 4 || yards {
                let z = match yards {
                    true => p.earth_at(l.at(u + width / 2.0, back + depth / 2.0)),
                    false => z,
                };
                out.push(Prism {
                    profile: Profile::poly(vec![
                        l.at(u, back),
                        l.at(u + width, back),
                        l.at(u + width, back + depth),
                        l.at(u, back + depth),
                    ]),
                    z0: z,
                    z1: z + TALL,
                });
            }
        }
        free = f64::max(free, to);
    }
    out
}

/// What stands in the aisle of a row.
#[derive(Debug, Clone)]
pub struct Narrow {
    /// From the bays to it; 0 where it stands at the bays.
    pub free: Mm,
    /// So far from the bays it reaches, in the aisle.
    pub to: Mm,
    /// Index of its item.
    pub by: usize,
}

/// The narrowest place of the aisle along the bays of row `me`, if something stands
/// closer than the row asks for, and what it is.
pub fn aisle(p: &Project, g: &Geometry, me: usize, x: &Parking) -> Option<Narrow> {
    let l = Line::of(p, x)?;
    let z = g.items[me].solids.first()?.z0;
    let near = standing(&g.items, me, g.items.len(), z, &l);
    // cars drive along the whole row, not only up to each bay
    let bays: Ring = g.items[me]
        .solids
        .iter()
        .flat_map(|s| ring(&l, &s.profile))
        .collect();
    let u = range(bays.iter().map(|q| q.0))?;
    let v = range(bays.iter().map(|q| q.1))?;
    let mut worst: Option<Narrow> = None;
    for (j, r) in &near {
        let r = strip(r, v.1, v.1 + x.aisle_width);
        let r = half(&half(&r, |q| q.0 - u.0 - TOL), |q| u.1 - TOL - q.0);
        if let Some((free, to)) = range(r.iter().map(|q| q.1 - v.1))
            && free < x.aisle_width - 2.0 * TOL
            && worst.as_ref().is_none_or(|w| free < w.free)
        {
            let free = if free < 2.0 * TOL { 0.0 } else { free };
            worst = Some(Narrow { free, to, by: *j });
        }
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load_sources};

    /// Bays of a row 6 m behind a house on a plot, and where they lie.
    fn behind(site: &str) -> Vec<Prism> {
        let src = format!(
            "grid x A B at 0 10000\ngrid y 1 2 at 0 8000\nlevel L00 at 0\nlevel L01 at 3000\n\
             type slab S20 thickness 200 material concrete\n{site}\noverride L00\n  slab S20 within A/1 .. B/2\n  \
             parking along 2 from A to B aisle north offset 6000 as yard\n"
        );
        let l = MemLoader([("m.bimowl".to_string(), src)].into());
        let m = load_sources("m.bimowl", &l);
        let p = m.project.unwrap_or_else(|| panic!("{:?}", m.diags));
        let g = crate::build(&p);
        let row = p.elements.iter().position(|e| e.kind() == Kind::Parking);
        g.items[row.unwrap()].solids.clone()
    }

    #[test]
    fn cars_stand_on_the_plot_beside_the_house() {
        let all = behind("site ground 15000 at -150");
        assert_eq!(all.len(), 4);
        assert!(all.iter().all(|s| s.z0 == -150.0));
        // the plot ends before them, or trees stand there
        assert!(behind("site ground 9000 at -150").is_empty());
        assert!(behind("").is_empty());
        let some = behind("site ground 15000 at -150\nsite trees north every 9000 gap 5000").len();
        assert_eq!(some, 2);
    }

    #[test]
    fn a_short_row_says_what_takes_its_bays() {
        let src = "building \"P\"\ngrid x A..D every 8000\ngrid y 1..3 every 9000\n\
                   level B1 at -3000\nlevel L00 at 0\n\
                   type slab S20 thickness 200 material concrete\n\
                   type column C60 section 600x600 material concrete\n\
                   override B1\n  slab S20 within A/1 .. D/3\n  column C60 at */1\n  \
                   parking along 1 from A to D aisle north as front\n  \
                   parking along 3 from A to D aisle south as back\n";
        let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
        let m = load_sources("m.bimowl", &l);
        let p = m.project.unwrap_or_else(|| panic!("{:?}", m.diags));
        let g = crate::build(&p);
        let all = short(&p, &g);
        // nothing stands along 3
        assert_eq!(all.len(), 1, "{all:?}");
        let s = &all[0];
        assert_eq!((s.bays, s.room, s.gap, s.width), (6, 9, 7400.0, 2500.0));
        let ids: Vec<String> = s
            .taken_by
            .iter()
            .map(|&j| g.items[j].id.to_string())
            .collect();
        assert_eq!(ids[..2], ["B1/column/B-1", "B1/column/C-1"]);
    }
}
