// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Beside the handle of a door: one in a chair pulls the leaf open from there.

use crate::turn::{Body, bodies};
use crate::{HEAD, LONG};
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project, Rule};
use bimowl_geom::Geometry;
use bimowl_geom::doors::{Leaf, leaves};
use bimowl_geom::poly::both;

/// The measure of `rule door beside min 500`.
const BESIDE: &str = "beside";
/// Bodies may reach so far over the line of the wall: a skirting, the frame.
const SKIN: Mm = 60.0;
const AREA: f64 = 1.0;

/// A door whose handle is too near to something, on the side its leaf opens to.
#[derive(Debug, Clone, PartialEq)]
pub struct Cramped {
    pub door: usize,
    pub asked: Mm,
    pub free: Mm,
    /// What stands there; none for a shaft.
    pub by: Option<usize>,
    /// The side where its hinges would leave room, `west`.
    pub hinge: Option<&'static str>,
}

/// The place beside a handle, `w` wide and as deep as a chair is long.
fn strip(l: &Leaf, w: Mm) -> Vec<Point2> {
    let at = |u: Mm, v: Mm| {
        Point2::new(
            l.hinge.x + l.shut.x * u + l.open.x * v,
            l.hinge.y + l.shut.y * u + l.open.y * v,
        )
    };
    let (a, b) = (l.width, l.width + w);
    vec![at(a, SKIN), at(b, SKIN), at(b, LONG), at(a, LONG)]
}

/// How far beside the handle it is free, up to `asked`, and what ends it.
fn free(l: &Leaf, asked: Mm, all: &[Body]) -> (Mm, Option<Option<usize>>) {
    let mut out = (asked, None);
    let place = strip(l, asked);
    for b in all {
        let met = both(&place, &b.ring);
        if met.len() < 3 || bimowl_geom::poly::signed(&met).abs() < AREA {
            continue;
        }
        let along =
            |q: &Point2| (q.x - l.hinge.x) * l.shut.x + (q.y - l.hinge.y) * l.shut.y - l.width;
        let near = met.iter().map(along).fold(Mm::MAX, Mm::min).max(0.0);
        if near < out.0 - 0.5 {
            out = (near, Some(b.of));
        }
    }
    out
}

/// The same leaf hung on its other side.
fn mirrored(l: &Leaf) -> Leaf {
    Leaf {
        hinge: Point2::new(
            l.hinge.x + l.shut.x * l.width,
            l.hinge.y + l.shut.y * l.width,
        ),
        shut: Point2::new(-l.shut.x, -l.shut.y),
        ..*l
    }
}

fn side(d: Point2) -> &'static str {
    match (d.x.abs() > d.y.abs(), d.x > 0.0, d.y > 0.0) {
        (true, true, _) => "east",
        (true, false, _) => "west",
        (_, _, true) => "north",
        _ => "south",
    }
}

/// Doors with less room beside the handle than a rule asks; of two leaves and of a sliding one
/// nothing is asked.
pub fn cramped(p: &Project, g: &Geometry) -> Vec<Cramped> {
    let rules: Vec<(&Rule, Mm)> = (p.rules.iter())
        .filter(|r| r.kind == Kind::Door && r.measure == BESIDE)
        .filter_map(|r| Some((r, r.min?)))
        .collect();
    let mut out = Vec::new();
    if rules.is_empty() {
        return out;
    }
    for (l, level) in p.levels.iter().enumerate() {
        let all = bodies(p, g, l);
        for (i, e) in p.numbered_on(&level.name) {
            let ElementData::Door(d) = &e.data else {
                continue;
            };
            let named = rules.iter().find(|r| r.0.types.contains(&d.door_type));
            let Some((_, asked)) = named.or_else(|| rules.iter().find(|r| r.0.types.is_empty()))
            else {
                continue;
            };
            // a hatch is not walked through
            if p.types
                .door
                .get(&d.door_type)
                .is_some_and(|t| t.height < HEAD)
            {
                continue;
            }
            let hung = leaves(&p.types, d, &g.items[i]);
            let [leaf] = hung.as_slice() else {
                continue;
            };
            if let (left, Some(by)) = free(leaf, *asked, &all) {
                out.push(Cramped {
                    door: i,
                    asked: *asked,
                    free: left,
                    by,
                    hinge: (self::free(&mirrored(leaf), *asked, &all).1.is_none())
                        .then(|| side(leaf.shut)),
                });
            }
        }
    }
    out
}
