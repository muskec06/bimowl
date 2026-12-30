// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How bright the lamps of a room make it at the height of a table, on the mean. The light of lamps spread
//! evenly under the ceiling goes to the table and the walls, and from surface to surface until it is used
//! up; how much each gives back follows from its colour. No glare, no daylight, no furniture, no single
//! place, and no design (D-009): what a room needs is not said here.

use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::layers::{Slabs, border};
use bimowl_geom::{Geometry, furniture};

/// Where one reads or works: over the floor.
pub const TABLE: Mm = 750.0;
/// What a light counts that nobody described, in lumens: a lamp of about 13 W. Bimowl's own guess.
pub const USUAL: f64 = 1500.0;
/// What is left of the light of new lamps in clean rooms after some years.
pub const KEPT: f64 = 0.8;
/// How much ceiling, walls and floor give back where nothing says what they are, as handbooks take them.
pub const BACK: [f64; 3] = [0.7, 0.5, 0.2];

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
    /// Between the walls, in m².
    pub area: f64,
    /// From the table to the ceiling.
    pub over: Mm,
    /// Ceiling, walls, floor.
    pub back: [f64; 3],
    /// The part of the light that comes to the table, new and clean.
    pub used: f64,
    /// The same of light thrown up to the ceiling.
    pub used_up: f64,
}

impl Room {
    /// Lux on the table, on the mean, after some years.
    pub fn lux(&self) -> f64 {
        (self.lumens * self.used + self.up * self.used_up) * KEPT / self.area
    }

    /// Lumens that its lights lack to make it so bright.
    pub fn lacks(&self, lux: f64) -> f64 {
        ((lux - self.lux()) * self.area / (self.used * KEPT)).max(0.0)
    }
}

/// How much of the light that falls on it a colour gives back: its luminance.
pub fn gives_back([r, g, b]: [u8; 3]) -> f64 {
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

/// sRGB to light, with sums and products alone, so that every machine finds the same bits.
fn linear(v: u8) -> f64 {
    let v = f64::from(v) / 255.0;
    if v <= 0.04045 {
        return v / 12.92;
    }
    let x = (v + 0.055) / 1.055;
    // x^2.4 is x² times the fifth root of x²
    let square = x * x;
    let mut root = 1.0;
    for _ in 0..40 {
        root -= (root * root * root * root * root - square) / (5.0 * root * root * root * root);
    }
    square * root
}

/// The part of the light of an evenly matt ceiling that goes straight to an equal floor `h` below it;
/// the room is `a` by `b`.
fn straight(a: f64, b: f64, h: f64) -> f64 {
    const N: usize = 64;
    // steps close together near 0, where most of it is
    let place = |k: usize, long: f64| {
        let s = (k as f64 + 0.5) / N as f64;
        (long * s * s * s, long * 3.0 * s * s / N as f64)
    };
    let mut sum = 0.0;
    for i in 0..N {
        let (x, dx) = place(i, a);
        for j in 0..N {
            let (y, dy) = place(j, b);
            let far = h * h + x * x + y * y;
            // so many pairs of places are that far apart
            sum += (a - x) * (b - y) * h * h / (far * far) * dx * dy;
        }
    }
    (4.0 * sum / (std::f64::consts::PI * a * b)).min(1.0)
}

/// The part of the light that comes to the table, straight and from surface to surface: of lamps under the
/// ceiling, and of light thrown up to it. `area` and `round` (its outline) in mm, `over` from the table to the ceiling.
pub fn used(area: f64, round: Mm, over: Mm, [ceiling, walls, floor]: [f64; 3]) -> [f64; 2] {
    // the rectangle with the same area and outline; a square where there is none
    let half = round / 4.0;
    let d = (half * half - area).max(0.0).sqrt();
    let (a, b) = match d > 0.0 {
        true => (half + d, area / (half + d)),
        false => (area.sqrt(), area.sqrt()),
    };
    let f = straight(a, b, over);
    let sides = 2.0 * (a + b) * over;
    // from the walls to the ceiling or the table, and to one another
    let up = (1.0 - f) * area / sides;
    let own = 1.0 - 2.0 * up;
    [(1.0, 0.0), (0.0, 1.0)].map(|(down, high)| {
        let (mut c, mut w, mut t) = (0.0, 0.0, 0.0);
        for _ in 0..200 {
            // what falls on each, in lumens on its area
            let on_table = f * (down + ceiling * c) + (1.0 - f) * walls * w;
            let on_walls = up * (down + ceiling * c + floor * t) + own * walls * w;
            let on_ceiling = high + f * floor * t + (1.0 - f) * walls * w;
            (t, w, c) = (on_table, on_walls, on_ceiling);
        }
        t
    })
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
        let (area, round) = measures(&ring);
        let worn = p.worn(e);
        let drop = worn.map_or(0.0, |f| f.drop);
        let over = slabs.headroom(&e.level, &g.items[x.room]) - drop - TABLE;
        if area < 1.0 || over < 1.0 {
            continue;
        }
        let of = |word: Option<&String>, usual: f64| {
            let word = word.filter(|w| p.types.shows(w));
            word.map_or(usual, |w| gives_back(p.types.finish(w).colour))
        };
        let back = [
            of(worn.and_then(|f| f.ceiling.as_ref()), BACK[0]),
            of(worn.and_then(|f| f.walls.as_ref()), BACK[1]),
            of(worn.and_then(|f| f.floor.as_ref()), BACK[2]),
        ];
        let [used, used_up] = used(area, round, over, back);
        let mut r = Room {
            room: x.room,
            lights: 0,
            plain: 0,
            line: 0.0,
            lumens: 0.0,
            up: 0.0,
            watts: Some(0.0),
            area: area / 1e6,
            over,
            back,
            used,
            used_up,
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
                "{lacks:.0} lm more: brighter ones (`type lamp SPOT lumens 800 watts 9`, `points {of}: SPOT centre`) or more of them; `bimowl light` tells of all rooms"
            ),
            false => format!("it has no light: `points {of}: light centre`"),
        };
        Some(Diagnostic::warning(file, *line, *col, "W0604", msg).with_hint(&hint))
    };
    worst.into_iter().filter_map(one).collect()
}

fn measures(ring: &[Point2]) -> (f64, Mm) {
    let next = ring.iter().cycle().skip(1);
    let (mut twice, mut round) = (0.0, 0.0);
    for (a, b) in ring.iter().zip(next) {
        twice += a.x * b.y - b.x * a.y;
        round += (b.x - a.x).hypotenuse(b.y - a.y);
    }
    (twice.abs() / 2.0, round)
}

#[cfg(test)]
mod tests;
