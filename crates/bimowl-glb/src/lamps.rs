// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Lamps with a type as one sees them: a body and a face that shines, drawn by ourselves.

use super::{Shape, Solid, solid};
use bimowl_core::math::Exact;
use bimowl_core::model::{COVE, ElementData, ElementId, Kind, Lamp, Mm, Point2, Project};
use bimowl_geom::{Geometry, Prism, Profile, furniture};
use bimowl_points::Point;

/// Corners of a round lamp.
const ROUND: usize = 32;
const BODY: &str = "white";
const FACE: &str = "light";
/// How far a pendant hangs down, and what stays free under it.
const HANGS: Mm = 700.0;
const FREE: Mm = 2000.0;

/// A lamp with the floor it hangs over.
struct Hung<'a> {
    x: &'a Point,
    lamp: Lamp,
    floor: Mm,
    /// Which way a long one lies.
    way: Point2,
}

/// Whether the light is the piece itself, which is drawn as one: a pendant or a floor lamp.
pub fn is_piece(p: &Project, x: &Point) -> bool {
    let of = x.of.map(|k| &p.elements[k].data);
    let Some(ElementData::Piece(piece)) = of else {
        return false;
    };
    let shape = p.types.piece(&piece.piece_type).map(|t| t.shape);
    shape.is_some_and(|s| ["pendant", "floor-lamp"].contains(&s))
}

/// Every lamp with a type that no piece of furniture is, one shape for each point.
pub fn lamps(p: &Project, g: &Geometry, level: Option<&str>) -> Vec<Shape> {
    if p.types.lamps.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for x in &bimowl_points::points(p, g).points {
        let room = &p.elements[x.room];
        let Some((name, lamp)) = bimowl_points::lamp(p, x) else {
            continue;
        };
        if name == COVE || level.is_some_and(|l| l != room.level) || is_piece(p, x) {
            continue;
        }
        let Some(floor) = g.items[x.room].solids.first().map(|s| s.z0) else {
            continue;
        };
        let way = match lamp.shape {
            "line" => bimowl_points::way(&furniture::clear(p, &g.items, &g.items[x.room])),
            _ => Point2::new(1.0, 0.0),
        };
        let hung = Hung {
            x,
            lamp,
            floor,
            way,
        };
        let id = x.id.rsplit('/').next().unwrap_or_default();
        out.push(Shape {
            id: ElementId::new(&room.level, Kind::Lamp, id),
            kind: Kind::Lamp,
            parts: hung.parts(),
        });
    }
    out
}

impl Hung<'_> {
    fn parts(&self) -> Vec<(String, Vec<Solid>)> {
        let (body, face) = match self.x.out {
            Some(n) => self.at_wall(n),
            None => self.under_ceiling(),
        };
        let mut out = vec![(FACE.to_string(), face)];
        for (word, all) in body {
            out.insert(out.len() - 1, (word.to_string(), all));
        }
        out
    }

    fn ring(&self, r: Mm) -> Vec<Point2> {
        let at = |k: usize| {
            let a = std::f64::consts::TAU * k as f64 / ROUND as f64;
            let (c, s) = (a.cosine(), a.sine());
            Point2::new(self.x.at.x + r * c, self.x.at.y + r * s)
        };
        (0..ROUND).map(at).collect()
    }

    /// Round, with a hole where `inner` is more than nothing.
    fn round(&self, r: Mm, inner: Mm, z0: Mm, z1: Mm) -> Solid {
        let mut hole = self.ring(inner);
        hole.reverse();
        let holes = if inner > 0.0 { vec![hole] } else { Vec::new() };
        block(self.ring(r), holes, z0, z1)
    }

    /// `long` by `deep` with its middle at `at`, `u` along.
    fn slab(at: Point2, u: Point2, (long, deep): (Mm, Mm), z0: Mm, z1: Mm) -> Solid {
        let on = |a: Mm, b: Mm| Point2::new(at.x + u.x * a - u.y * b, at.y + u.y * a + u.x * b);
        let (a, b) = (long / 2.0, deep / 2.0);
        block(
            vec![on(-a, -b), on(a, -b), on(a, b), on(-a, b)],
            Vec::new(),
            z0,
            z1,
        )
    }

    fn under_ceiling(&self) -> (Vec<(&'static str, Vec<Solid>)>, Vec<Solid>) {
        let (size, r) = (self.lamp.size, self.lamp.size / 2.0);
        let top = self.floor + self.x.z;
        match self.lamp.shape {
            "ring" => (
                vec![(BODY, vec![self.round(r, 0.72 * r, top - 45.0, top)])],
                vec![self.round(0.96 * r, 0.76 * r, top - 48.0, top - 45.0)],
            ),
            "panel" => {
                let square = |s: Mm, a: Mm, b: Mm| Self::slab(self.x.at, self.way, (s, s), a, b);
                (
                    vec![(BODY, vec![square(size, top - 12.0, top)])],
                    vec![square(size - 30.0, top - 14.0, top - 12.0)],
                )
            }
            "line" => {
                let bar = |w: Mm, a: Mm, b: Mm| Self::slab(self.x.at, self.way, (size, w), a, b);
                (
                    vec![(BODY, vec![bar(60.0, top - 60.0, top)])],
                    vec![bar(44.0, top - 63.0, top - 60.0)],
                )
            }
            "pendant" => {
                let high = 0.55 * size;
                let low = (top - HANGS - high)
                    .max(self.floor + FREE)
                    .min(top - high - 50.0);
                (
                    vec![
                        ("steel", vec![self.round(4.0, 0.0, low + high, top)]),
                        ("shade", vec![self.round(r, 0.9 * r, low, low + high)]),
                    ],
                    vec![self.round(0.88 * r, 0.0, low + 0.3 * high, low + 0.3 * high + 5.0)],
                )
            }
            _ => (
                vec![(BODY, vec![self.round(r, 0.76 * r, top - 6.0, top)])],
                vec![self.round(0.76 * r, 0.0, top - 6.0, top)],
            ),
        }
    }

    /// A small box on the wall with a face in front; a long one where the type is a line.
    fn at_wall(&self, n: Point2) -> (Vec<(&'static str, Vec<Solid>)>, Vec<Solid>) {
        let (wide, high) = match self.lamp.shape {
            "line" => (self.lamp.size, 50.0),
            _ => (self.lamp.size.min(160.0), 110.0),
        };
        let u = Point2::new(n.y, -n.x);
        let z = self.floor + self.x.z;
        let each = |far: Mm, deep: Mm, less: Mm| -> Vec<Solid> {
            let one = |k: u32| {
                let s = (f64::from(k) - f64::from(self.x.count - 1) / 2.0) * (wide + 60.0);
                let d = far + deep / 2.0;
                let at = Point2::new(
                    self.x.at.x + u.x * s + n.x * d,
                    self.x.at.y + u.y * s + n.y * d,
                );
                let (a, b) = (z - high / 2.0 + less, z + high / 2.0 - less);
                Self::slab(at, u, (wide - 2.0 * less, deep), a, b)
            };
            (0..self.x.count).map(one).collect()
        };
        (vec![(BODY, each(0.0, 50.0, 0.0))], each(50.0, 3.0, 6.0))
    }
}

fn block(outer: Vec<Point2>, holes: Vec<Vec<Point2>>, z0: Mm, z1: Mm) -> Solid {
    let profile = Profile::Polygon { outer, holes };
    solid(&Prism { profile, z0, z1 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    #[test]
    fn a_lamp_of_each_shape() {
        let src = "building \"R\"\ngrid x A B at 0 8200\ngrid y 1 2 at 0 5200\n\
            level L00 at 0\nlevel RF at 3000\n\
            type wall W20 thickness 200 material masonry\ntype slab S20 thickness 200 material concrete\n\
            type lamp SPOT lumens 600 watts 7\ntype lamp HALO lumens 2000 watts 18 shape ring\n\
            type lamp BAR lumens 2500 watts 20 shape line size 1500\n\
            type lamp TILE lumens 3600 watts 28 shape panel\ntype lamp ORB lumens 800 watts 8 shape pendant\n\
            override L00\n  slab S20 within A/1 .. B/2\n  wall W20 along 1, 2\n  wall W20 along A, B\n  \
            space hall within A/1 .. B/2 as hall\n  furnish hall: table on south, pendant over table\n\
            points hall: SPOT x6, HALO centre, BAR x2 on north height 1900, TILE x4, ORB over table, BAR of pendant\n\
            override RF\n  slab S20 within A/1 .. B/2\n";
        let l = MemLoader([("t.bimowl".to_string(), src.to_string())].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let all = lamps(&p, &g, None);
        // 6 + 1 + a pair + 4 + 1; the lamp of the pendant is the pendant
        assert_eq!(all.len(), 13);
        assert!(lamps(&p, &g, Some("RF")).is_empty());
        let mut faces = 0;
        for x in &all {
            let (word, face) = x.parts.last().expect("a face");
            assert_eq!(word, "light");
            faces += face.len();
            for s in x.parts.iter().flat_map(|part| &part.1) {
                assert!(s.z0 > 1700.0 && s.z1 < 2800.5 && s.z1 > s.z0, "{s:?}");
                let within =
                    |q: &Point2| (99.0..8101.0).contains(&q.x) && (99.0..5101.0).contains(&q.y);
                assert!(s.outer.iter().all(within), "{} {s:?}", x.id);
            }
        }
        assert_eq!(faces, 14);
    }
}
