// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How bright the lamps of a room make it at the height of a table, on the mean ([`bimowl_points::bright`]);
//! how much each surface gives back follows from its colour. No glare, no daylight, no furniture, no single
//! place, and no design (D-009): what a room needs is not said here.

mod list;
pub use list::{Entry, list};

use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::layers::{Slabs, border};
use bimowl_geom::{Geometry, furniture};

pub use bimowl_points::bright::{BACK, KEPT, Shape, TABLE, USUAL, gives_back, straight, used};

/// A room with lamps at its ceiling or walls.
#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    /// Its place in `Project::elements`.
    pub room: usize,
    pub lights: u32,
    /// So many of them name no type of lamp and count [`USUAL`].
    pub plain: u32,
    /// Metres of light in a border.
    pub line: f64,
    /// What comes from the lights, and from the border up to the ceiling; that only where `type lamp cove`
    /// says how much.
    pub lumens: f64,
    pub up: f64,
    /// What all of them take, in W, where every one says so.
    pub watts: Option<f64>,
    pub shape: Shape,
}

impl Room {
    /// Lux on the table, on the mean, after some years.
    pub fn lux(&self) -> f64 {
        self.shape.lux(self.lumens, self.up)
    }

    /// Lumens that its lights lack to make it so bright.
    pub fn lacks(&self, lux: f64) -> f64 {
        self.shape.takes(lux - self.lux()).max(0.0)
    }
}

/// Every room with a light, in the order of the model.
pub fn rooms(p: &Project, g: &Geometry) -> Vec<Room> {
    let slabs = Slabs::new(p, &g.items);
    let all = bimowl_points::points(p, g).points;
    let mut out: Vec<Room> = Vec::new();
    for x in all.iter().filter(|x| x.sort == "light") {
        if let Some(r) = out.last_mut().filter(|r| r.room == x.room) {
            count(p, g, r, x);
            continue;
        }
        let e = &p.elements[x.room];
        if !matches!(e.data, ElementData::Space(_)) {
            continue;
        }
        let ring = furniture::clear(p, &g.items, &g.items[x.room]);
        let drop = p.worn(e).map_or(0.0, |f| f.drop);
        let high = slabs.headroom(&e.level, &g.items[x.room]) - drop;
        let Some(shape) = Shape::of(p, e, &ring, high) else {
            continue;
        };
        let mut r = Room {
            room: x.room,
            lights: 0,
            plain: 0,
            line: 0.0,
            lumens: 0.0,
            up: 0.0,
            watts: Some(0.0),
            shape,
        };
        count(p, g, &mut r, x);
        out.push(r);
    }
    out
}

fn count(p: &Project, g: &Geometry, r: &mut Room, x: &bimowl_points::Point) {
    let lamp = bimowl_points::lamp(p, x).map(|l| l.1);
    let n = match x.id.ends_with(".cove") {
        true => {
            let edge = g.items[x.room].parts.first().and_then(border);
            let trough = edge.as_ref().and_then(|e| Some((e, &e.trough.as_ref()?.0)));
            let far = |a: &Point2, b: &Point2| (b.x - a.x).hypotenuse(b.y - a.y);
            let all = trough.map(|(e, back)| e.pieces(back));
            let all: Mm = all.iter().flatten().map(|(a, b)| far(a, b)).sum();
            r.line += all / 1000.0;
            r.up += lamp.map_or(0.0, |l| l.lumens * all / 1000.0);
            all / 1000.0
        }
        false => {
            r.lights += x.count;
            r.plain += if lamp.is_none() { x.count } else { 0 };
            r.lumens += lamp.map_or(USUAL, |l| l.lumens) * f64::from(x.count);
            f64::from(x.count)
        }
    };
    let watts = r.watts.zip(lamp);
    r.watts = watts.map(|(w, l)| w + l.watts * n);
}

/// W0604: `rule room light min` is not met by the lights of a room; once for each use, the darkest.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let of = |r: &&bimowl_core::model::Rule| r.kind == Kind::Space && r.measure == "light";
    if p.rules.iter().find(of).is_none() {
        return Vec::new();
    }
    let lit = rooms(p, g);
    let mut worst: Vec<(&str, usize, f64, f64, f64, usize)> = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let Some(least) = p.least("light", &s.usage).filter(|_| !s.massing) else {
            continue;
        };
        let room = lit.iter().find(|r| r.room == i);
        // half a lux is no less
        let has = room.map_or(0.0, Room::lux);
        if has > least - 0.5 {
            continue;
        }
        let lacks = room.map_or(0.0, |r| r.lacks(least));
        match worst.iter_mut().find(|w| w.0 == s.usage) {
            Some(w) => {
                w.5 += 1;
                if has < w.2 {
                    (w.1, w.2, w.4) = (i, has, lacks);
                }
            }
            None => worst.push((&s.usage, i, has, least, lacks, 1)),
        }
    }
    let one = |(of, i, has, least, lacks, n): (&str, usize, f64, f64, f64, usize)| {
        let (file, line, col) = origins.get(i)?;
        let more = match n {
            1 => String::new(),
            n => format!(" (and {} more of {of})", n - 1),
        };
        let by = p.by("room light", of);
        let id = p.elements[i].id();
        let msg = format!("lamps make {id} {has:.0} lx bright (min {least}{by}){more}");
        let hint = match lacks > 0.0 {
            true => format!(
                "{lacks:.0} lm more: `points {of}: light for {least} lux` hangs rows, a brighter lamp is `type lamp SPOT lumens 800 watts 9`; `bimowl light` tells of all rooms"
            ),
            false => format!("it has no light: `points {of}: light centre`"),
        };
        Some(Diagnostic::warning(file, *line, *col, "W0604", msg).with_hint(&hint))
    };
    worst.into_iter().filter_map(one).collect()
}

#[cfg(test)]
mod tests;
