// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Bodies of the site: ground with a hole for the building, streets and neighbours.

use crate::{Geometry, Prism, Profile};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Look, Mm, Patch, Point2, Project};

/// Thickness of ground and streets.
const THICK: Mm = 300.0;
/// How far a street lies below the ground beside it.
const KERB: Mm = 100.0;
/// Paving stands this much out of the grass.
const PROUD: Mm = 20.0;
/// From the ground down to the water of a pool.
const FREE: Mm = 80.0;
/// A hole in the ground floor is a court from this area on, in mm2.
const COURT: Mm = 12e6;
/// How far a street runs on past the plot.
const RUN: Mm = 20_000.0;

/// How far the land around the plot reaches: from eye height its edge looks like the horizon.
const LAND: Mm = 500_000.0;
/// Name of that land; a picture of the whole site leaves it out.
pub const AROUND: &str = "around";

/// One body of the site and its look.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    /// `ground`, `court.1`, `around`, `street.south`, `neighbour.1`
    pub name: String,
    pub look: String,
    pub solid: Prism,
}

fn rect(a: Point2, b: Point2) -> Vec<Point2> {
    vec![a, Point2::new(b.x, a.y), b, Point2::new(a.x, b.y)]
}

/// What a pool with its rim, or paving, takes of the ground.
fn outer(p: &Project, x: &Patch) -> Option<Vec<Point2>> {
    let (a, b) = p.patch(x)?;
    let r = x.rim.unwrap_or(0.0);
    let (a, b) = (Point2::new(a.x - r, a.y - r), Point2::new(b.x + r, b.y + r));
    Some(rect(a, b))
}

/// Where floors, pools and paving pass through the ground: their outlines, together; none if they would reach the
/// plot's edge.
fn holes(p: &Project, g: &Geometry, plot: (Point2, Point2), top: Mm) -> Vec<Vec<Point2>> {
    let mut through: Vec<&[Point2]> = Vec::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        if !matches!(&e.data, ElementData::Slab(s) if !s.balcony) {
            continue;
        }
        through.extend(it.solids.iter().filter_map(|s| match &s.profile {
            Profile::Polygon { outer, .. } if s.z0 < top && s.z1 > top - THICK => {
                Some(outer.as_slice())
            }
            _ => None,
        }));
    }
    let laid: Vec<Vec<Point2>> = p.site.patches.iter().filter_map(|x| outer(p, x)).collect();
    through.extend(laid.iter().map(Vec::as_slice));
    let outlines = match through.as_slice() {
        [] => return Vec::new(),
        [one] => vec![one.to_vec()],
        many => crate::poly::union(many).unwrap_or_else(|| {
            let q = || many.iter().flat_map(|o| o.iter());
            let lo = |f: fn(&Point2) -> f64| q().map(f).fold(f64::MAX, f64::min);
            let hi = |f: fn(&Point2) -> f64| q().map(f).fold(f64::MIN, f64::max);
            vec![rect(
                Point2::new(lo(|q| q.x), lo(|q| q.y)),
                Point2::new(hi(|q| q.x), hi(|q| q.y)),
            )]
        }),
    };
    let (a, b) = plot;
    let within = |q: &Point2| q.x > a.x && q.x < b.x && q.y > a.y && q.y < b.y;
    match outlines.iter().flatten().all(within) {
        true => outlines,
        false => Vec::new(),
    }
}

/// Holes of the floors that pass through the ground, with no floor below: courts, where the ground
/// goes on. Shafts and stairs have something below or are too small to be one.
fn courts(p: &Project, g: &Geometry, top: Mm) -> Vec<Vec<Point2>> {
    let slabs = || {
        let all = p.elements.iter().zip(&g.items);
        let all = all.filter(|(e, _)| matches!(&e.data, ElementData::Slab(s) if !s.balcony));
        all.flat_map(|(_, it)| &it.solids).filter(|s| s.z0 < top)
    };
    let mut out: Vec<Vec<Point2>> = Vec::new();
    for s in slabs().filter(|s| s.z1 > top - THICK) {
        let Profile::Polygon { holes, .. } = &s.profile else {
            continue;
        };
        for hole in holes {
            let below = slabs().any(|o| match &o.profile {
                Profile::Polygon { outer, holes } => {
                    crate::poly::shared(outer, hole) > 1.0
                        && !holes.iter().any(|h| crate::poly::covers(h, hole))
                }
                Profile::Circle { .. } => true,
            });
            let large = Profile::poly(hole.clone()).area() >= COURT;
            if large && !below && !out.contains(hole) {
                out.push(hole.clone());
            }
        }
    }
    out
}

/// A tree of a row.
#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    /// `tree.1`, counted over all rows.
    pub name: String,
    pub at: Point2,
    /// Ground it stands on.
    pub z: Mm,
    pub height: Mm,
    pub side: Look,
}

impl Tree {
    /// Radius of the crown.
    pub fn crown(&self) -> Mm {
        0.3 * self.height
    }

    /// Where the crown starts.
    pub fn stem(&self) -> Mm {
        self.z + 0.35 * self.height
    }

    /// A plain stand-in: a stem and a crown of three slices.
    fn bodies(&self) -> impl Iterator<Item = Body> + '_ {
        let ring = move |r: Mm| {
            let corner = move |i: u32| {
                let a = f64::from(2 * i + 1) * std::f64::consts::FRAC_PI_8;
                Point2::new(self.at.x + r * a.cosine(), self.at.y + r * a.sine())
            };
            Profile::poly((0..8).map(corner).collect())
        };
        let (h, r) = (self.height, self.crown());
        let parts = [
            ("stem", "wood", 0.015 * h, 0.0, 0.35),
            ("low", "leaves", 0.75 * r, 0.35, 0.5),
            ("middle", "leaves", r, 0.5, 0.8),
            ("top", "leaves", 0.65 * r, 0.8, 1.0),
        ];
        parts.into_iter().map(move |(part, look, r, z0, z1)| Body {
            name: format!("{}.{part}", self.name),
            look: look.into(),
            solid: Prism {
                profile: ring(r),
                z0: self.z + z0 * h,
                z1: self.z + z1 * h,
            },
        })
    }
}

/// The trees of `p`: as many per side as fit, the row in its middle.
pub fn trees(p: &Project) -> Vec<Tree> {
    let (Some(ground), Some((a, b))) = (&p.site.ground, p.plot()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for t in &p.site.trees {
        let (lo, hi) = match t.side {
            Look::South | Look::North => (a.x, b.x),
            Look::West | Look::East => (a.y, b.y),
        };
        let n = ((hi - lo) / t.every).floor().max(1.0);
        let first = (lo + hi - (n - 1.0) * t.every) / 2.0;
        for i in 0..n as usize {
            let along = first + i as f64 * t.every;
            let at = match t.side {
                Look::South => Point2::new(along, a.y + t.gap),
                Look::North => Point2::new(along, b.y - t.gap),
                Look::West => Point2::new(a.x + t.gap, along),
                Look::East => Point2::new(b.x - t.gap, along),
            };
            out.push(Tree {
                name: format!("tree.{}", out.len() + 1),
                at,
                z: ground.elevation,
                height: t.height,
                side: t.side,
            });
        }
    }
    out
}

/// Ground, streets, neighbours and trees of `p`, whose geometry is `g`; empty without ground.
pub fn site(p: &Project, g: &Geometry) -> Vec<Body> {
    let (Some(ground), Some((a, b))) = (&p.site.ground, p.plot()) else {
        return Vec::new();
    };
    let top = ground.elevation;
    let street = |side: Look| {
        let on = p.site.streets.iter().find(|s| s.side == side);
        on.map_or(0.0, |s| s.width)
    };
    let body = |name: String, look: &str, q: Vec<Point2>, z0: Mm, z1: Mm| Body {
        name,
        look: look.to_string(),
        solid: Prism {
            profile: Profile::poly(q),
            z0,
            z1,
        },
    };
    let mut plot = body("ground".into(), &ground.look, rect(a, b), top - THICK, top);
    if let Profile::Polygon { holes: cut, .. } = &mut plot.solid.profile {
        *cut = holes(p, g, (a, b), top);
    }
    // just under the streets, with a hole for the plot
    let (far, z) = (Point2::new(LAND, LAND), top - KERB - 10.0);
    let edge = rect(
        Point2::new(a.x - far.x, a.y - far.y),
        Point2::new(b.x + far.x, b.y + far.y),
    );
    let mut land = body(AROUND.into(), "earth", edge, z - THICK, z);
    if let Profile::Polygon { holes, .. } = &mut land.solid.profile {
        holes.push(rect(a, b));
    }
    let mut out = vec![plot, land];
    if !matches!(&out[0].solid.profile, Profile::Polygon { holes, .. } if holes.is_empty()) {
        for (i, q) in courts(p, g, top).into_iter().enumerate() {
            let name = format!("court.{}", i + 1);
            out.push(body(name, &ground.look, q, top - THICK, top));
        }
    }
    for s in &p.site.streets {
        // streets along x run through the crossings, those along y stop at them
        let past = |side: Look| match street(side) {
            w if w > 0.0 => 0.0,
            _ => RUN,
        };
        let (x0, x1) = (
            a.x - street(Look::West) - RUN,
            b.x + street(Look::East) + RUN,
        );
        let (y0, y1) = (a.y - past(Look::South), b.y + past(Look::North));
        let (from, to) = match s.side {
            Look::South => (Point2::new(x0, a.y - s.width), Point2::new(x1, a.y)),
            Look::North => (Point2::new(x0, b.y), Point2::new(x1, b.y + s.width)),
            Look::West => (Point2::new(a.x - s.width, y0), Point2::new(a.x, y1)),
            Look::East => (Point2::new(b.x, y0), Point2::new(b.x + s.width, y1)),
        };
        let name = format!("street.{}", s.side.name());
        let z = top - KERB;
        out.push(body(name, &s.look, rect(from, to), z - THICK, z));
    }
    for (i, n) in p.site.neighbours.iter().enumerate() {
        let (along, deep) = n.size;
        let start = |lo: Mm, hi: Mm| match n.at {
            Some(at) => lo + at,
            None => (lo + hi - along) / 2.0,
        };
        let off = street(n.side) + n.gap;
        let (x, y) = (start(a.x, b.x), start(a.y, b.y));
        let (from, size) = match n.side {
            Look::South => (Point2::new(x, a.y - off - deep), (along, deep)),
            Look::North => (Point2::new(x, b.y + off), (along, deep)),
            Look::West => (Point2::new(a.x - off - deep, y), (deep, along)),
            Look::East => (Point2::new(b.x + off, y), (deep, along)),
        };
        let to = Point2::new(from.x + size.0, from.y + size.1);
        let name = format!("neighbour.{}", i + 1);
        let (z0, z1) = (top - THICK, top + n.height);
        out.push(body(name, &n.look, rect(from, to), z0, z1));
    }
    let (mut pools, mut places) = (0, 0);
    for x in &p.site.patches {
        let (Some((c, d)), Some(edge)) = (p.patch(x), outer(p, x)) else {
            continue;
        };
        if x.rim.is_some() {
            pools += 1;
            let mut rim = body(
                format!("pool.{pools}.rim"),
                "paving",
                edge,
                top - THICK,
                top + PROUD,
            );
            if let Profile::Polygon { holes, .. } = &mut rim.solid.profile {
                holes.push(rect(c, d));
            }
            let water = body(
                format!("pool.{pools}"),
                &x.look,
                rect(c, d),
                top - THICK,
                top - FREE,
            );
            out.extend([water, rim]);
            continue;
        }
        places += 1;
        let name = format!("paving.{places}");
        let mut plate = body(name, &x.look, edge, top - THICK, top + PROUD);
        if let Profile::Polygon { outer: o, holes } = &mut plate.solid.profile {
            let all = p.site.patches.iter().filter(|q| q.rim.is_some());
            let all = all.filter_map(|q| outer(p, q));
            holes.extend(all.filter(|q| crate::poly::covers(o, q)));
        }
        out.push(plate);
    }
    for t in trees(p) {
        out.extend(t.bodies());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    fn bodies(lines: &str) -> Vec<Body> {
        let src = format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n{lines}\
             type slab S thickness 200 material concrete\ntemplate t\n  slab S within A/1 .. B/2\n"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        site(&p, &crate::build(&p))
    }

    #[test]
    fn pools_and_paving_lie_in_the_ground() {
        let all = bodies(
            "site ground 9000 at -200\nsite paving south size 6000x5000\n\
             site pool south gap 1000 size 3000x2000 at 500 rim 400\nsite pool east gap 2000 size 4000x2000\n",
        );
        let of = |n: &str| all.iter().find(|b| b.name == n).unwrap();
        let holes = |n: &str| match &of(n).solid.profile {
            Profile::Polygon { holes, .. } => holes.len(),
            Profile::Circle { .. } => 0,
        };
        // the water is lower than the ground, along the side by away from it
        assert_eq!(
            bounds(of("pool.1")),
            [500.0, -3000.0, 3500.0, -1000.0, -500.0, -280.0]
        );
        assert_eq!(bounds(of("pool.2"))[..4], [8000.0, 500.0, 10000.0, 4500.0]);
        assert_eq!(
            bounds(of("pool.1.rim"))[..4],
            [100.0, -3400.0, 3900.0, -600.0]
        );
        // the first pool stands in the paving, the second in the grass: that and the terrace are out of it
        assert_eq!((holes("paving.1"), holes("pool.1.rim")), (1, 1));
        assert_eq!(holes("ground"), 2);
    }

    /// West, south, east, north, bottom, top.
    fn bounds(b: &Body) -> [f64; 6] {
        let Profile::Polygon { outer, .. } = &b.solid.profile else {
            panic!("{b:?}")
        };
        let x = |f: fn(f64, f64) -> f64| outer.iter().map(|q| q.x).reduce(f).unwrap();
        let y = |f: fn(f64, f64) -> f64| outer.iter().map(|q| q.y).reduce(f).unwrap();
        let (z0, z1) = (b.solid.z0, b.solid.z1);
        [x(f64::min), y(f64::min), x(f64::max), y(f64::max), z0, z1]
    }

    #[test]
    fn trees_stand_in_a_row_inside_the_plot() {
        // the plot goes from -1000 to 7000 and from -4000 to 6000
        let b = bodies(
            "site ground 1000 south 4000 at -100\nsite trees south every 3000 height 5000 gap 1500\n\
             site trees east every 20000\n",
        );
        let stems: Vec<[f64; 6]> = (b.iter())
            .filter(|b| b.name.ends_with(".stem"))
            .map(bounds)
            .collect();
        let middle = |q: &[f64; 6]| ((q[0] + q[2]) / 2.0, (q[1] + q[3]) / 2.0);
        let got: Vec<(f64, f64)> = stems.iter().map(middle).collect();
        assert_eq!(
            got,
            [(1500.0, -2500.0), (4500.0, -2500.0), (5000.0, 1000.0)]
        );
        assert_eq!((stems[0][4], stems[0][5]), (-100.0, 1650.0));
        assert_eq!(b.last().unwrap().name, "tree.3.top");
        assert_eq!(bounds(b.last().unwrap())[5], 6900.0);
    }

    #[test]
    fn the_plot_has_streets_and_neighbours_around_it() {
        let b = bodies(
            "site ground 1000 south 4000 at -100\nsite street south width 5000\n\
             site street west width 3000\n\
             site neighbour west gap 500 size 2000x4000 height 9000 at 0\n\
             site neighbour north size 2000x4000 height 6000\n",
        );
        let names: Vec<&str> = b.iter().map(|x| x.name.as_str()).collect();
        let want = [
            "ground",
            "around",
            "street.south",
            "street.west",
            "neighbour.1",
            "neighbour.2",
        ];
        assert_eq!(names, want);
        let got = b.iter().filter(|b| b.name != AROUND).map(bounds);
        let got: Vec<[f64; 6]> = got.collect();
        assert_eq!(got[0], [-1000.0, -4000.0, 7000.0, 6000.0, -400.0, -100.0]);
        assert_eq!(
            got[1],
            [-24000.0, -9000.0, 27000.0, -4000.0, -500.0, -200.0]
        );
        // the street in the west stops at the one in the south
        assert_eq!(got[2], [-4000.0, -4000.0, -1000.0, 26000.0, -500.0, -200.0]);
        // beyond that street, 2 m wide along it and 4 m deep, from the south end of the plot
        assert_eq!(got[3], [-8500.0, -4000.0, -4500.0, -2000.0, -400.0, 8900.0]);
        assert_eq!(got[4], [2000.0, 6000.0, 4000.0, 10000.0, -400.0, 5900.0]);
    }

    #[test]
    fn the_ground_follows_two_floors_side_by_side() {
        let got = bodies("site ground 9000\n");
        let l = bodies(
            "site ground 9000\ntemplate more\n  slab S within B/1 .. B/2+(3000,-2000)\n\
             level M at -100 use more\n",
        );
        let hole = |b: &[Body]| match &b[0].solid.profile {
            Profile::Polygon { holes, .. } => holes.iter().map(Vec::len).collect::<Vec<_>>(),
            Profile::Circle { .. } => Vec::new(),
        };
        assert_eq!((hole(&got), hole(&l)), (vec![4], vec![6]));
    }

    #[test]
    fn the_ground_goes_on_in_a_court() {
        let courts = |lines: &str| {
            let b = bodies(&format!("site ground 9000\ntemplate more\n{lines}"));
            b.iter().filter(|b| b.name.starts_with("court.")).count()
        };
        let court = "  void within A/1+(1000,1000) .. B/2+(-1000,-1000) in A-1.B-2 as c\n";
        let small = "  void within A/1+(1000,1000) .. A/1+(3000,4000) in A-1.B-2 as c\n";
        let on = |v: &str| format!("override L\n{v}");
        assert_eq!(courts(&on(court)), 1);
        assert_eq!(courts(&on(small)), 0, "a stair or a shaft");
        let below = "level M at -3000 use low\ntemplate low\n  slab S within A/1 .. B/2\n";
        assert_eq!(
            courts(&format!("{}{below}", on(court))),
            0,
            "a hole over a cellar"
        );
    }

    #[test]
    fn the_ground_leaves_room_for_the_floor() {
        let holes = |b: &[Body]| match &b[0].solid.profile {
            Profile::Polygon { holes, .. } => holes.len(),
            Profile::Circle { .. } => 0,
        };
        assert_eq!(
            holes(&bodies("site ground 1000\n")),
            1,
            "flush with the floor"
        );
        assert_eq!(
            holes(&bodies("site ground 1000 at -200\n")),
            0,
            "floor lies on it"
        );
        assert_eq!(holes(&bodies("site ground 1000 at -100\n")), 1);
        assert_eq!(
            holes(&bodies("site ground 0 at -100\n")),
            0,
            "no ground beside it"
        );
        assert!(bodies("").is_empty());
    }
}
