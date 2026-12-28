// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Layers and looks for bodies that came from elsewhere: what [`crate::build`] does for its own, by what
//! the types say.

use crate::{Faces, Floors, Item, Prism, Profile, Sides, layers, outside, poly};
use bimowl_core::model::{ElementData, Point2, Project};

/// Gives floors and walls the layers and every element the looks of its type.
pub fn dress(p: &Project, items: &mut [Item]) {
    let floors = Floors::of(p, items);
    for (e, it) in p.elements.iter().zip(items) {
        let ty = e.type_name().unwrap_or_default().to_string();
        if let Some(worn) = p.types.worn.get(&(e.kind(), ty)) {
            it.worn = worn.clone();
        }
        if it.pitched.is_some() || it.rake.is_some() {
            continue;
        }
        let w = match &e.data {
            ElementData::Slab(s) => {
                if let Some(t) = p.types.slab.get(&s.slab_type) {
                    it.layers = layers::strips(&t.layers, 0.0, -1.0);
                }
                continue;
            }
            ElementData::Wall(w) => w,
            _ => continue,
        };
        let (Some(t), Some(line)) = (p.types.wall.get(&w.wall_type), p.wall_track(&w.path)) else {
            continue;
        };
        if t.layers.is_empty() && it.worn.outside.is_none() && it.worn.inside.is_none() {
            continue;
        }
        let out = outside(p, &floors, e, (&line, t.thickness));
        let way = match out {
            Faces::Outside(false) => 1.0,
            _ => -1.0,
        };
        it.layers = layers::strips(&t.layers, -way * t.thickness / 2.0, way);
        it.sides = match out {
            Faces::Inside => None,
            Faces::Outside(left) if line.arc.is_none() => {
                let half = |a, b| cut(&it.solids, a, b);
                let (on_left, on_right) = (half(line.a, line.b), half(line.b, line.a));
                let (outside, inside) = match left {
                    true => (on_left, on_right),
                    false => (on_right, on_left),
                };
                Some(Sides { outside, inside })
            }
            _ => Some(Sides {
                outside: it.solids.clone(),
                inside: Vec::new(),
            }),
        };
    }
}

/// What of the bodies lies on the left of the line from `a` to `b`.
fn cut(solids: &[Prism], a: Point2, b: Point2) -> Vec<Prism> {
    let mut out = Vec::new();
    for s in solids {
        let Profile::Polygon { outer, .. } = &s.profile else {
            continue;
        };
        let half = poly::left_of(outer, a, b);
        if half.len() > 2 && poly::signed(&half).abs() > 1.0 {
            out.push(Prism {
                profile: Profile::poly(half),
                z0: s.z0,
                z1: s.z1,
            });
        }
    }
    out
}
