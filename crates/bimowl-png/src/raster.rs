// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Areas as points of a picture, each with how much of it is covered. Only sums, products and
//! roots of numbers, which are the same on every machine.

use crate::flat::P;

/// Lines looked at in each row of points.
const ROWS: i32 = 8;
/// Parts of a point across.
const PARTS: i32 = 256;
const FULL: i32 = ROWS * PARTS;

/// How much of each point is covered (0 to 255), within a box.
#[derive(Debug, Clone, PartialEq)]
pub struct Mask {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub cover: Vec<u8>,
}

impl Mask {
    pub fn at(&self, x: i32, y: i32) -> u8 {
        let (x, y) = (x - self.x, y - self.y);
        match (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            true => self.cover[(y * self.w + x) as usize],
            false => 0,
        }
    }

    /// What is in both.
    pub fn within(mut self, o: &Mask) -> Mask {
        for y in 0..self.h {
            for x in 0..self.w {
                let c = &mut self.cover[(y * self.w + x) as usize];
                let both = u32::from(*c) * u32::from(o.at(x + self.x, y + self.y));
                *c = ((both + 127) / 255) as u8;
            }
        }
        self
    }
}

/// Fills closed outlines, in a picture `size` large.
pub fn fill(rings: &[Vec<P>], even: bool, size: (i32, i32)) -> Option<Mask> {
    let all = || rings.iter().flatten();
    let low = |f: fn(&P) -> f64| all().map(f).fold(f64::MAX, f64::min);
    let high = |f: fn(&P) -> f64| all().map(f).fold(f64::MIN, f64::max);
    let x0 = low(|p| p.0).floor().max(0.0) as i32;
    let y0 = low(|p| p.1).floor().max(0.0) as i32;
    let x1 = high(|p| p.0).ceil().min(f64::from(size.0)) as i32;
    let y1 = high(|p| p.1).ceil().min(f64::from(size.1)) as i32;
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let (w, h) = (x1 - x0, y1 - y0);
    // where each line looked at is crossed: line, place, way
    let mut hits: Vec<(i32, i32, i32)> = Vec::new();
    let rows = f64::from(ROWS);
    for r in rings {
        for (i, a) in r.iter().enumerate() {
            let b = r[(i + 1) % r.len()];
            let (way, a, b) = if a.1 < b.1 { (1, *a, b) } else { (-1, b, *a) };
            let from = ((a.1 - f64::from(y0)) * rows - 0.5).ceil().max(0.0) as i32;
            let to = ((b.1 - f64::from(y0)) * rows - 0.5).ceil();
            let to = to.min(f64::from(h * ROWS)) as i32;
            if from >= to {
                continue;
            }
            let slope = (b.0 - a.0) / (b.1 - a.1);
            for k in from..to {
                let y = (f64::from(k) + 0.5) / rows + f64::from(y0);
                let x = (a.0 + (y - a.1) * slope - f64::from(x0)) * f64::from(PARTS);
                let x = x.round().clamp(0.0, f64::from(w * PARTS)) as i32;
                hits.push((k, x, way));
            }
        }
    }
    hits.sort_unstable();
    let mut cover = vec![0u8; (w * h) as usize];
    let mut row = vec![0i32; w as usize + 2];
    let mut i = 0;
    while i < hits.len() {
        let y = hits[i].0 / ROWS;
        // sums along the row: what a point adds, and what goes on from it
        row.fill(0);
        while i < hits.len() && hits[i].0 / ROWS == y {
            let k = hits[i].0;
            let mut wind = 0;
            while i < hits.len() && hits[i].0 == k {
                let was = wind;
                wind += if even { 1 } else { hits[i].2 };
                let inside = |n: i32| if even { n % 2 != 0 } else { n != 0 };
                let step = i32::from(inside(wind)) - i32::from(inside(was));
                if step != 0 {
                    let (at, part) = (hits[i].1 / PARTS, hits[i].1 % PARTS);
                    row[at as usize] += step * (PARTS - part);
                    row[at as usize + 1] += step * part;
                }
                i += 1;
            }
        }
        let mut sum = 0;
        let line = &mut cover[(y * w) as usize..((y + 1) * w) as usize];
        for (c, d) in line.iter_mut().zip(&row) {
            sum += d;
            *c = ((sum.clamp(0, FULL) * 255 + FULL / 2) / FULL) as u8;
        }
    }
    Some(Mask {
        x: x0,
        y: y0,
        w,
        h,
        cover,
    })
}
