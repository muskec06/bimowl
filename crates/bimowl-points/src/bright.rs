// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How much of the light of lamps comes to the table of a room: spread evenly under the ceiling it goes to
//! the table and the walls, and from surface to surface until it is used up.

use bimowl_core::math::Exact;
use bimowl_core::model::{Element, Mm, Point2, Project};

/// Where one reads or works: over the floor.
pub const TABLE: Mm = 750.0;
/// What a light counts that nobody described, in lumens: a lamp of about 13 W. Bimowl's own guess.
pub const USUAL: f64 = 1500.0;
/// What is left of the light of new lamps in clean rooms after some years.
pub const KEPT: f64 = 0.8;
/// How much ceiling, walls and floor give back where nothing says what they are, as handbooks take them.
pub const BACK: [f64; 3] = [0.7, 0.5, 0.2];

/// What of a room says how bright its lamps make it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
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

impl Shape {
    /// Of a room with that outline and so high under its ceiling.
    pub fn of(p: &Project, room: &Element, ring: &[Point2], high: Mm) -> Option<Shape> {
        let (area, round) = measures(ring);
        let over = high - TABLE;
        if area < 1.0 || over < 1.0 {
            return None;
        }
        let worn = p.worn(room);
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
        Some(Shape {
            area: area / 1e6,
            over,
            back,
            used,
            used_up,
        })
    }

    /// Lux on the table, on the mean, after some years, by lamps and by light thrown up.
    pub fn lux(&self, lumens: f64, up: f64) -> f64 {
        (lumens * self.used + up * self.used_up) * KEPT / self.area
    }

    /// Lumens of lamps that make so many lux.
    pub fn takes(&self, lux: f64) -> f64 {
        lux * self.area / (self.used * KEPT)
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
pub fn straight(a: f64, b: f64, h: f64) -> f64 {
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

fn measures(ring: &[Point2]) -> (f64, Mm) {
    let next = ring.iter().cycle().skip(1);
    let (mut twice, mut round) = (0.0, 0.0);
    for (a, b) in ring.iter().zip(next) {
        twice += a.x * b.y - b.x * a.y;
        round += (b.x - a.x).hypotenuse(b.y - a.y);
    }
    (twice.abs() / 2.0, round)
}
