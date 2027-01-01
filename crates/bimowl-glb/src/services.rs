// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where the pipes are: the building faint, and in it the pipes that nobody wrote (heating, water,
//! waste) as round bodies in the colours of the plan, with the radiators they go to.

use super::{Laid, Shape, Solid, solid};
use crate::glb::{Leaf, pack};
use bimowl_core::math::Exact;
use bimowl_core::model::{Finish, Kind, Mm, Point2, Project};
use bimowl_geom::{Geometry, Prism, Profile};
use bimowl_pipes::{Line, Medium, Part, parts};
use std::collections::HashSet;

/// The node of the GLB they are all in.
pub const PIPES: &str = "pipes";
/// How much of what is not a pipe is left.
pub(crate) const FAINT: f64 = 0.14;
/// Sides of a pipe.
const SIDES: usize = 10;

/// Look and colour of each, as on the plans.
pub const LOOKS: [(&str, [u8; 3]); 8] = [
    ("pipe supply", [0xc0, 0x39, 0x2b]),
    ("pipe return", [0x1c, 0x5f, 0xae]),
    ("pipe cold", [0x1a, 0x7f, 0x45]),
    ("pipe hot", [0xd3, 0x7a, 0x00]),
    ("pipe waste", [0x7a, 0x47, 0x0f]),
    ("radiator", [0xe0, 0x8a, 0x80]),
    ("duct extract", [0x4a, 0x9a, 0xa8]),
    ("duct supply", [0x6a, 0x84, 0xd0]),
];

fn look(x: &Part) -> usize {
    match x.medium {
        Medium::Heating => usize::from(x.back),
        Medium::Cold => 2,
        Medium::Hot => 3,
        Medium::Waste | Medium::Stack => 4,
    }
}

/// The colour of a pipe in pictures.
pub fn colour(x: &Part) -> [u8; 3] {
    LOOKS[look(x)].1
}

/// Heights in `lines` are over the level.
pub(crate) fn floor(p: &Project, x: &Part) -> Mm {
    p.level(&x.level).map_or(0.0, |l| l.elevation)
}

/// A round body along a line, as much longer as it is thick, so that corners are closed.
pub(crate) fn body([(a, za), (b, zb)]: &Line, floor: Mm, radius: Mm) -> Solid {
    let long = (b.x - a.x).hypotenuse(b.y - a.y);
    let ring = |c: Point2| -> Vec<Point2> {
        let at = |i: usize| {
            let t = std::f64::consts::TAU * i as f64 / SIDES as f64;
            Point2::new(c.x + radius * t.cosine(), c.y + radius * t.sine())
        };
        (0..SIDES).map(at).collect()
    };
    let prism = |c, z0, z1| {
        let (outer, holes) = (ring(c), Vec::new());
        let profile = Profile::Polygon { outer, holes };
        solid(&Prism { profile, z0, z1 })
    };
    if long < 1.0 {
        return prism(*a, floor + za.min(*zb), floor + za.max(*zb));
    }
    let way = Point2::new((b.x - a.x) / long, (b.y - a.y) / long);
    Solid {
        // up is y where it lies
        shift: Point2::new(0.0, zb - za),
        laid: Some(Laid {
            at: Point2::new(a.x - way.x * radius, a.y - way.y * radius),
            z: floor + za,
            way,
        }),
        ..prism(Point2::default(), 0.0, long + 2.0 * radius)
    }
}

fn shape(p: &Project, x: &Part, least: Mm) -> Shape {
    let floor = floor(p, x);
    let radius = least.max(x.diameter / 2.0);
    let lines = x.lines.iter().map(|l| body(l, floor, radius));
    Shape {
        id: x.id.clone(),
        kind: Kind::Pipe,
        parts: vec![(LOOKS[look(x)].0.to_string(), lines.collect())],
    }
}

/// A duct of extract or supply, in the look of its own.
fn duct(p: &Project, x: &bimowl_air::Part) -> Shape {
    let floor = p.level(&x.level).map_or(0.0, |l| l.elevation);
    let lines = x.lines.iter().map(|l| body(l, floor, x.diameter / 2.0));
    Shape {
        id: x.id.clone(),
        kind: Kind::Duct,
        parts: vec![(
            LOOKS[6 + usize::from(x.supply)].0.to_string(),
            lines.collect(),
        )],
    }
}

/// Gives radiators the look they have among pipes.
pub(crate) fn radiators(p: &Project) -> impl Fn(&mut Vec<Shape>) {
    let of = p.elements.iter().filter(|e| {
        let of = e.type_name().and_then(|t| p.types.piece(t));
        e.kind() == Kind::Piece && of.is_some_and(|t| t.shape == "radiator")
    });
    let of: HashSet<String> = of.map(|e| e.id().as_str().to_string()).collect();
    move |shapes| {
        let its = shapes.iter_mut().filter(|s| of.contains(s.id.as_str()));
        its.for_each(|s| s.parts.iter_mut().for_each(|x| x.0 = LOOKS[5].0.into()));
    }
}

/// The colour of a look in a drawing where all but pipes and radiators is faint.
pub(crate) fn faint(p: &Project, look: &str) -> [u8; 3] {
    match LOOKS.iter().find(|l| l.0 == look) {
        Some(l) => l.1,
        None => p.types.finish(look).colour.map(|v| 255 - (255 - v) / 6),
    }
}

/// GLB bytes of the building without its site and coats, seen through, and the pipes in a node of
/// their own.
pub fn write(p: &Project, g: &Geometry) -> Vec<u8> {
    write_thick(p, g, 0.0)
}

/// The same with no pipe thinner than `least` from its middle: in a picture of a whole building a real
/// one would be a hair.
pub fn write_thick(p: &Project, g: &Geometry, least: Mm) -> Vec<u8> {
    let mut shapes = super::shapes(g, None, true);
    shapes.retain(|s| s.kind != Kind::Space);
    radiators(p)(&mut shapes);
    let mut leaves: Vec<Leaf> = shapes.into_iter().map(Leaf::from).collect();
    leaves.extend(parts(p, g).iter().map(|x| Leaf {
        level: PIPES.into(),
        ..Leaf::from(shape(p, x, least))
    }));
    leaves.extend(bimowl_air::parts(p, g).iter().map(|x| Leaf {
        level: PIPES.into(),
        ..Leaf::from(duct(p, x))
    }));
    let heights: Vec<_> = (p.levels.iter())
        .map(|l| (l.name.clone(), l.elevation))
        .collect();
    let finish = |name: &str| match LOOKS.iter().find(|l| l.0 == name) {
        Some((_, colour)) => Finish {
            colour: *colour,
            opacity: 1.0,
            metal: 0.0,
            rough: 0.6,
            ..p.types.finish("concrete")
        },
        None => {
            let f = p.types.finish(name);
            Finish {
                opacity: f.opacity * FAINT,
                ..f
            }
        }
    };
    pack(p, &leaves, &heights, &finish)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pipe_that_falls_goes_from_one_end_to_the_other() {
        let line = [
            (Point2::new(1000.0, 2000.0), -200.0),
            (Point2::new(1000.0, 5000.0), -140.0),
        ];
        let b = body(&line, 3000.0, 55.0);
        let middle = |up: bool| {
            let all = b
                .outer
                .iter()
                .map(|q| if up { b.high(*q) } else { b.low(*q) });
            let n = b.outer.len() as f64;
            all.fold([0.0; 3], |m, (q, z)| {
                [m[0] + q.x / n, m[1] + q.y / n, m[2] + z / n]
            })
        };
        let near = |a: [f64; 3], b: [f64; 3]| a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-6);
        assert!(
            near(middle(false), [1000.0, 1945.0, 2800.0]),
            "{:?}",
            middle(false)
        );
        assert!(
            near(middle(true), [1000.0, 5055.0, 2860.0]),
            "{:?}",
            middle(true)
        );
    }
}
