// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The floor of a level as a car sees it: how far each place is from what stands there and from where the
//! floor ends, on a grid along the rows.

use bimowl_core::model::{Mm, Point2};
use bimowl_geom::poly::inside;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Side of a cell, and how far from things distances are told.
const CELL: Mm = 250.0;
const FAR: Mm = 1500.0;

#[derive(Clone)]
pub struct Ground {
    lo: Point2,
    cols: usize,
    rows: usize,
    /// Of the middle of each cell.
    free: Vec<f64>,
    /// The same without cars, and these.
    bare: Vec<f64>,
    cars: Vec<Vec<Point2>>,
}

impl Ground {
    /// Free where a floor is; a little is added all round, where there is none.
    pub fn new(floors: &[Vec<Point2>]) -> Ground {
        let all = || floors.iter().flatten();
        let lo = all().fold(Point2::new(Mm::MAX, Mm::MAX), |a, q| {
            Point2::new(a.x.min(q.x), a.y.min(q.y))
        });
        let hi = all().fold(Point2::new(Mm::MIN, Mm::MIN), |a, q| {
            Point2::new(a.x.max(q.x), a.y.max(q.y))
        });
        let lo = Point2::new(lo.x - 2.0 * CELL, lo.y - 2.0 * CELL);
        let n = |a: Mm, b: Mm| ((b - a) / CELL).ceil().max(0.0) as usize + 2;
        let (cols, rows) = match floors.is_empty() {
            true => (0, 0),
            false => (n(lo.x, hi.x), n(lo.y, hi.y)),
        };
        let mut out = Ground {
            lo,
            cols,
            rows,
            free: vec![FAR; cols * rows],
            bare: Vec::new(),
            cars: Vec::new(),
        };
        let on: Vec<bool> = (0..cols * rows)
            .map(|i| floors.iter().any(|f| inside(out.middle(i), f)))
            .collect();
        let round = (FAR / CELL) as usize;
        for i in (0..on.len()).filter(|i| !on[*i]) {
            let (c, r) = (i % cols, i / cols);
            let beside = [
                (c > 0, 1, false),
                (c + 1 < cols, 1, true),
                (r > 0, cols, false),
                (r + 1 < rows, cols, true),
            ];
            let edge = beside
                .iter()
                .any(|(is, by, up)| *is && on[if *up { i + by } else { i - by }]);
            out.free[i] = 0.0;
            if !edge {
                continue;
            }
            let m = out.middle(i);
            for y in r.saturating_sub(round)..(r + round + 1).min(rows) {
                for x in c.saturating_sub(round)..(c + round + 1).min(cols) {
                    let k = y * cols + x;
                    let d = far(out.middle(k), m) - CELL / 2.0;
                    out.free[k] = out.free[k].min(d.max(0.0));
                }
            }
        }
        out
    }

    fn middle(&self, i: usize) -> Point2 {
        let at = |n: usize| (n as f64 + 0.5) * CELL;
        Point2::new(self.lo.x + at(i % self.cols), self.lo.y + at(i / self.cols))
    }

    /// Something stands there.
    pub fn stand(&mut self, ring: &[Point2]) {
        let (c0, c1, r0, r1) = self.round(ring, FAR);
        for r in r0..r1 {
            for c in c0..c1 {
                let i = r * self.cols + c;
                let d = from(self.middle(i), ring);
                self.free[i] = self.free[i].min(d);
            }
        }
    }

    /// The cells in the box round a ring, so much larger.
    fn round(&self, ring: &[Point2], by: Mm) -> (usize, usize, usize, usize) {
        let of = |f: fn(&Point2) -> Mm, lo: Mm, n: usize| {
            let all = || ring.iter().map(f);
            let cell = |v: Mm| (((v - lo) / CELL).max(0.0) as usize).min(n);
            (
                cell(all().fold(Mm::MAX, Mm::min) - by),
                cell(all().fold(Mm::MIN, Mm::max) + by + CELL),
            )
        };
        let (x, y) = (
            of(|q| q.x, self.lo.x, self.cols),
            of(|q| q.y, self.lo.y, self.rows),
        );
        (x.0, x.1, y.0, y.1)
    }

    /// Whether a circle stands free. The middle of its cell mostly tells: no place of a cell is farther than
    /// 177 mm from it, and the distance changes by no more than that.
    pub fn holds(&self, q: Point2, r: Mm) -> bool {
        let Some(c) = self.cell(q) else { return false };
        let about = self.free[c];
        about >= r + 178.0 || (about >= r - 178.0 && self.free(q) >= r)
    }

    /// How far a place is from what stands there, between the cells round it.
    fn free(&self, q: Point2) -> Mm {
        let (x, y) = (
            (q.x - self.lo.x) / CELL - 0.5,
            (q.y - self.lo.y) / CELL - 0.5,
        );
        if x < 0.0 || y < 0.0 {
            return 0.0;
        }
        let (c, r) = (x as usize, y as usize);
        if c + 1 >= self.cols || r + 1 >= self.rows {
            return 0.0;
        }
        let (fx, fy) = (x - c as f64, y - r as f64);
        let i = r * self.cols + c;
        let low = self.free[i] * (1.0 - fx) + self.free[i + 1] * fx;
        let high = self.free[i + self.cols] * (1.0 - fx) + self.free[i + self.cols + 1] * fx;
        low * (1.0 - fy) + high * fy
    }

    /// The ground without one car that stands there. Only cells its car was nearest to change, and they are
    /// told again from the others.
    pub fn but(&self, car: &[Point2]) -> Ground {
        let mut out = self.clone();
        let (c0, c1, r0, r1) = self.round(car, FAR);
        for r in r0..r1 {
            for c in c0..c1 {
                out.free[r * self.cols + c] = self.bare[r * self.cols + c];
            }
        }
        for x in self.cars.iter().filter(|x| x.as_slice() != car) {
            let (a0, a1, b0, b1) = self.round(x, FAR);
            if a0 < c1 && a1 > c0 && b0 < r1 && b1 > r0 {
                out.stand(x);
            }
        }
        out
    }

    /// From here on only cars are put on the ground.
    pub fn park(&mut self, cars: Vec<Vec<Point2>>) {
        self.bare = self.free.clone();
        for c in &cars {
            self.stand(c);
        }
        self.cars = cars;
    }

    /// The narrowest place of the widest way from some places to one, and where it is; `None`: no way.
    pub fn widest(&self, from: &[Point2], to: Point2) -> Option<(Mm, Point2)> {
        let end = self.cell(to)?;
        let mut best = vec![-1i64; self.cols * self.rows];
        let mut last = vec![usize::MAX; best.len()];
        let mut next = BinaryHeap::new();
        for c in from.iter().filter_map(|q| self.cell(*q)) {
            let w = self.free[c] as i64;
            if w > best[c] {
                best[c] = w;
                next.push((w, Reverse(c)));
            }
        }
        while let Some((w, Reverse(i))) = next.pop() {
            if i == end {
                break;
            }
            if w < best[i] {
                continue;
            }
            let (c, r) = (i % self.cols, i / self.cols);
            let beside = [
                (c > 0, i.wrapping_sub(1)),
                (c + 1 < self.cols, i + 1),
                (r > 0, i.wrapping_sub(self.cols)),
                (r + 1 < self.rows, i + self.cols),
            ];
            for (_, j) in beside.into_iter().filter(|x| x.0) {
                let w = w.min(self.free[j] as i64);
                if w > best[j] && w > 0 {
                    best[j] = w;
                    last[j] = i;
                    next.push((w, Reverse(j)));
                }
            }
        }
        let w = best[end];
        // less is the corner of a cell, no gap
        if w < CELL as i64 {
            return None;
        }
        let mut at = end;
        while self.free[at] as i64 > w && last[at] != usize::MAX {
            at = last[at];
        }
        Some((2.0 * w as f64, self.middle(at)))
    }

    pub fn cells(&self) -> usize {
        self.cols * self.rows
    }

    /// The cell of a place.
    pub fn cell(&self, q: Point2) -> Option<usize> {
        let (x, y) = ((q.x - self.lo.x) / CELL, (q.y - self.lo.y) / CELL);
        let on = x >= 0.0 && y >= 0.0 && (x as usize) < self.cols && (y as usize) < self.rows;
        on.then(|| y as usize * self.cols + x as usize)
    }
}

fn far(a: Point2, b: Point2) -> Mm {
    ((a.x - b.x) * (a.x - b.x) + (a.y - b.y) * (a.y - b.y)).sqrt()
}

/// How far a place is from a ring; 0 in it.
pub fn from(q: Point2, ring: &[Point2]) -> Mm {
    if inside(q, ring) {
        return 0.0;
    }
    let n = ring.len();
    let side = |i: usize| {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let d = Point2::new(b.x - a.x, b.y - a.y);
        let long = d.x * d.x + d.y * d.y;
        let t = match long > 0.0 {
            true => (((q.x - a.x) * d.x + (q.y - a.y) * d.y) / long).clamp(0.0, 1.0),
            false => 0.0,
        };
        far(q, Point2::new(a.x + d.x * t, a.y + d.y * t))
    };
    (0..n).map(side).fold(Mm::MAX, Mm::min)
}
