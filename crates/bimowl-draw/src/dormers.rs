// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Dormers in elevations: they stand in the slope of a roof, so the box of that says nothing of
//! what is before what.

use bimowl_core::model::{Element, ElementData, Look, Mm, Point2, Project};
use bimowl_geom::roof::Pitched;
use bimowl_geom::{Geometry, Item};
use std::collections::HashMap;

/// What an element that belongs to a dormer has to do with its roof.
pub struct Out<'a> {
    /// The roof it comes out of.
    pub host: &'a Item,
    side: Look,
    /// A wall that runs up the slope.
    pub cheek: bool,
}

impl Out<'_> {
    /// Whether one who looks that way sees its front.
    pub fn faces(&self, look: Point2) -> bool {
        let d = self.side.dir();
        d.x * look.x + d.y * look.y < -0.9
    }

    /// Its depth just before the roof, in the order of its parts.
    pub fn before(&self, roof: Mm, own: Mm) -> Mm {
        roof - 2.0 + (own - roof) * 1e-5
    }
}

pub struct Outs<'a>(HashMap<String, Out<'a>>);

impl<'a> Outs<'a> {
    pub fn of(p: &'a Project, g: &'a Geometry) -> Outs<'a> {
        let mut all = HashMap::new();
        for e in &p.elements {
            let ElementData::Slab(s) = &e.data else {
                continue;
            };
            let Some(d) = &s.dormer else { continue };
            let on = || p.elements_on(&e.level);
            let Some(host) = on()
                .find(|x| x.name == d.roof && matches!(x.data, ElementData::Slab(_)))
                .and_then(|x| g.get(&x.id()))
            else {
                continue;
            };
            let mine = |w: &str| {
                let mut walls = on().filter_map(|x| match &x.data {
                    ElementData::Wall(o) if x.name == w => Some(o.dormer.as_ref() == Some(&e.name)),
                    _ => None,
                });
                walls.next().unwrap_or(false)
            };
            for x in on() {
                let cheek = match &x.data {
                    ElementData::Slab(_) if x.name == e.name => false,
                    ElementData::Wall(w) if w.dormer.as_ref() == Some(&e.name) => {
                        let ends = p.wall_endpoints(&w.path);
                        let way = d.side.dir();
                        ends.is_some_and(|(a, b)| {
                            let on = (b.x - a.x) * way.x + (b.y - a.y) * way.y;
                            on.abs() > 1.0
                        })
                    }
                    ElementData::Window(w) if mine(&w.wall) => false,
                    _ => continue,
                };
                let side = d.side;
                all.insert(x.id().to_string(), Out { host, side, cheek });
            }
        }
        Outs(all)
    }

    pub fn get(&self, e: &Element) -> Option<&Out<'a>> {
        match self.0.is_empty() {
            true => None,
            false => self.0.get(&e.id().to_string()),
        }
    }

    /// The roof a wall of a dormer stands in.
    pub fn under(&self, it: &Item) -> Option<&'a Pitched> {
        let out = match self.0.is_empty() {
            true => None,
            false => self.0.get(&it.id.to_string()),
        };
        out.and_then(|o| o.host.pitched.as_ref())
    }
}
