// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where a car gets to on a floor. It moves half a metre straight on or an arc of 15 degrees with the wheel
//! hard over, and its body, eight circles, has to stay clear of what stands there.

use crate::ground::Ground;
use bimowl_core::math::Exact;
use bimowl_core::model::{Mm, Point2};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// Ways a car can look: so many to a full turn.
pub const LOOKS: usize = 24;
const STEP: Mm = 500.0;
/// Length and width of a car, and from its rear axle to its nose: bimowl's own, a usual car in Europe.
pub const LONG: Mm = 4800.0;
pub const WIDE: Mm = 1800.0;
const NOSE: Mm = 3700.0;
/// So often a car may change between forwards and backwards on its way into a bay.
pub const SHUNTS: u8 = 2;

/// The circles of the body: where along it and beside its middle, and how large.
const BODY: [(Mm, Mm, Mm); 8] = [
    (3520.0, -720.0, 180.0),
    (3520.0, 720.0, 180.0),
    (-920.0, -720.0, 180.0),
    (-920.0, 720.0, 180.0),
    (2718.0, 0.0, 1060.0),
    (-118.0, 0.0, 1060.0),
    (827.0, 0.0, 1060.0),
    (1773.0, 0.0, 1060.0),
];

/// The middle of the rear axle, and which way the car looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub at: Point2,
    pub look: usize,
}

impl Pose {
    fn ahead(self, by: Mm, c: &Car) -> Pose {
        let d = c.looks[self.look];
        Pose {
            at: Point2::new(self.at.x + d.x * by, self.at.y + d.y * by),
            ..self
        }
    }
}

pub struct Car {
    looks: [Point2; LOOKS],
    /// Radius of the way of the rear axle with the wheel hard over.
    radius: Mm,
    /// So much is taken off all round: to ask how much a car lacks.
    slim: Mm,
}

impl Car {
    /// The car whose outer front corner needs this radius, its looks told from this one.
    pub fn new(turn: Mm, first: Point2) -> Car {
        let inner = (turn * turn - NOSE * NOSE).max(0.0).sqrt() - WIDE / 2.0;
        Car {
            looks: std::array::from_fn(|k| {
                let (s, c) = (k as f64 * std::f64::consts::TAU / LOOKS as f64).sine_cosine();
                Point2::new(first.x * c - first.y * s, first.x * s + first.y * c)
            }),
            radius: inner.max(1000.0),
            slim: 0.0,
        }
    }

    /// The same car, so much smaller on every side.
    pub fn less(&self, slim: Mm) -> Car {
        Car { slim, ..*self }
    }

    /// The least radius of the middle of a lane it can follow.
    pub fn bend(&self) -> Mm {
        self.radius
    }

    /// The look nearest to a direction.
    pub fn look(&self, d: Point2) -> usize {
        let along = |k: &usize| self.looks[*k].x * d.x + self.looks[*k].y * d.y;
        (0..LOOKS).fold(0, |a, b| if along(&b) > along(&a) + 1e-9 { b } else { a })
    }

    /// Which way a car looks.
    pub fn way_of(&self, p: Pose) -> Point2 {
        self.looks[p.look]
    }

    pub fn fits(&self, g: &Ground, p: Pose) -> bool {
        self.stands(g, p.at, self.looks[p.look])
    }

    fn stands(&self, g: &Ground, at: Point2, d: Point2) -> bool {
        BODY.iter().all(|(u, v, r)| {
            let q = Point2::new(at.x + d.x * u - d.y * v, at.y + d.y * u + d.x * v);
            g.holds(q, *r - self.slim)
        })
    }

    /// Straight on (0), to the left (1) or the right (-1), forwards (1) or backwards (-1).
    fn step(&self, p: Pose, turn: i8, way: f64) -> Pose {
        if turn == 0 {
            return p.ahead(STEP * way, self);
        }
        let side = f64::from(turn);
        let d = self.looks[p.look];
        // round a point beside the rear axle
        let o = Point2::new(
            p.at.x - d.y * side * self.radius,
            p.at.y + d.x * side * self.radius,
        );
        let on = if (turn > 0) == (way > 0.0) {
            1
        } else {
            LOOKS - 1
        };
        let look = (p.look + on) % LOOKS;
        let d = self.looks[look];
        Pose {
            at: Point2::new(
                o.x + d.y * side * self.radius,
                o.y - d.x * side * self.radius,
            ),
            look,
        }
    }

    /// Whether the car fits at the next place, and on an arc also halfway: going straight on its long body
    /// has been over it.
    fn passes(&self, g: &Ground, p: Pose, to: Pose) -> bool {
        if !self.fits(g, to) {
            return false;
        }
        if p.look == to.look {
            return true;
        }
        // halfway on the arc it looks halfway, and is a little outside the chord
        let (a, b) = (self.looks[p.look], self.looks[to.look]);
        let n = (a.x + b.x).hypotenuse(a.y + b.y);
        let d = Point2::new((a.x + b.x) / n, (a.y + b.y) / n);
        let (o, way) = (to.at, (a.x * b.y - a.y * b.x).signum());
        let on = ((o.x - p.at.x) * d.x + (o.y - p.at.y) * d.y).signum();
        let bow = self.radius * (1.0 - n / 2.0) * way * on;
        let at = Point2::new(
            f64::midpoint(p.at.x, o.x) + d.y * bow,
            f64::midpoint(p.at.y, o.y) - d.x * bow,
        );
        self.stands(g, at, d)
    }

    /// Every place and look one gets to from some, going backwards on the way only if `back`.
    pub fn flood(&self, g: &Ground, from: &[Pose], back: bool) -> Reached {
        let ways: &[f64] = if back { &[1.0, -1.0] } else { &[1.0] };
        let mut out = Reached(vec![false; g.cells() * LOOKS]);
        let mut next: VecDeque<Pose> = VecDeque::new();
        for p in from.iter().filter(|p| self.fits(g, **p)) {
            if out.take(g, *p) {
                next.push_back(*p);
            }
        }
        while let Some(p) = next.pop_front() {
            for (way, turn) in ways.iter().flat_map(|w| [0, 1, -1].map(|t| (*w, t))) {
                let to = self.step(p, turn, way);
                // most are known already: that is asked first
                if !out.has(g, to) && self.passes(g, p, to) && out.take(g, to) {
                    next.push_back(to);
                }
            }
        }
        out
    }

    /// How often a car changes its way to come to rest at a place, from where others drive by; `None`: it
    /// does not. Looked for from the place outwards, as all moves can be made backwards.
    pub fn enters(&self, g: &Ground, by: &Reached, rest: &[Pose], round: Mm) -> Option<u8> {
        let mut seen = Reached(vec![false; 2 * g.cells() * LOOKS]);
        // by the number of changes: first all with none
        let mut rings: Vec<VecDeque<(Pose, bool)>> = vec![VecDeque::new(); usize::from(SHUNTS) + 2];
        for p in rest.iter().filter(|p| self.fits(g, **p)) {
            rings[0].push_back((*p, true));
            rings[0].push_back((*p, false));
        }
        for n in 0..rings.len() {
            while let Some((p, back)) = rings[n].pop_front() {
                let Some(cell) = g.cell(p.at) else { continue };
                let k = 2 * (cell * LOOKS + p.look) + usize::from(back);
                if std::mem::replace(&mut seen.0[k], true) {
                    continue;
                }
                if by.has(g, p) && !rest.contains(&p) {
                    // others come by forwards: who went out forwards has to back in
                    match back {
                        true => return Some(n as u8).filter(|n| *n <= SHUNTS),
                        false if n < usize::from(SHUNTS) => rings[n + 1].push_back((p, true)),
                        false => {}
                    }
                }
                let far = rest
                    .iter()
                    .map(|r| (r.at.x - p.at.x).abs().max((r.at.y - p.at.y).abs()));
                if far.fold(Mm::MAX, Mm::min) > round {
                    continue;
                }
                let way = if back { -1.0 } else { 1.0 };
                for turn in [0, 1, -1] {
                    let to = self.step(p, turn, way);
                    let Some(cell) = g.cell(to.at) else { continue };
                    let k = 2 * (cell * LOOKS + to.look) + usize::from(back);
                    if !seen.0[k] && self.passes(g, p, to) {
                        rings[n].push_back((to, back));
                    }
                }
                if n < usize::from(SHUNTS) {
                    rings[n + 1].push_back((p, !back));
                }
            }
        }
        None
    }

    /// The smoothest way from some places to rest at one of two: shorter is better, turning the wheel and
    /// changing between forwards and backwards cost. Backing up only within `round` of it, or anywhere
    /// if `hard`.
    pub fn way(
        &self,
        g: &Ground,
        from: &[Pose],
        rest: &[Pose],
        round: Option<Mm>,
    ) -> Option<Vec<Pose>> {
        struct Node {
            pose: Pose,
            turn: i8,
            last: usize,
        }
        let mut nodes: Vec<Node> = Vec::new();
        let mut seen = vec![false; 2 * g.cells() * LOOKS];
        let mut next = BinaryHeap::new();
        for p in from.iter().filter(|p| self.fits(g, **p)) {
            next.push((Reverse(0u64), Reverse(nodes.len()), false));
            nodes.push(Node {
                pose: *p,
                turn: 0,
                last: usize::MAX,
            });
        }
        let close = |p: Pose, by: Mm| {
            let near = |r: &&Pose| (r.at.x - p.at.x).abs().max((r.at.y - p.at.y).abs()) <= by;
            rest.iter().find(near)
        };
        let end = loop {
            let (Reverse(cost), Reverse(i), back) = next.pop()?;
            let (p, turn) = (nodes[i].pose, nodes[i].turn);
            let Some(cell) = g.cell(p.at) else { continue };
            let k = 2 * (cell * LOOKS + p.look) + usize::from(back);
            if std::mem::replace(&mut seen[k], true) {
                continue;
            }
            if rest
                .iter()
                .any(|r| r.look == p.look && close(p, 300.0) == Some(r))
            {
                break i;
            }
            let may = round.is_none_or(|by| close(p, by).is_some());
            for gear in [back, !back] {
                if gear != back && !may {
                    continue;
                }
                for t in [0i8, 1, -1] {
                    let to = self.step(p, t, if gear { -1.0 } else { 1.0 });
                    let Some(c) = g.cell(to.at) else { continue };
                    if seen[2 * (c * LOOKS + to.look) + usize::from(gear)] || !self.passes(g, p, to)
                    {
                        continue;
                    }
                    let long = if t == 0 { STEP } else { 0.3 * self.radius };
                    let wheel = if t == turn { 0.0 } else { 400.0 };
                    let gears = if gear == back { 0.0 } else { 5000.0 };
                    let more = (long + wheel + gears) as u64;
                    next.push((Reverse(cost + more), Reverse(nodes.len()), gear));
                    nodes.push(Node {
                        pose: to,
                        turn: t,
                        last: i,
                    });
                }
            }
        };
        let mut out = vec![nodes[end].pose];
        let mut at = nodes[end].last;
        while at != usize::MAX {
            out.push(nodes[at].pose);
            at = nodes[at].last;
        }
        out.reverse();
        Some(out)
    }

    /// The corners of its body at each place of a way, and twice between on an arc: rear right, front
    /// right, front left, rear left.
    pub fn swept(&self, way: &[Pose]) -> Vec<[Point2; 4]> {
        let mut out = Vec::new();
        for (i, p) in way.iter().enumerate() {
            let d = self.looks[p.look];
            out.push(corners(p.at, d));
            let Some(to) = way.get(i + 1).filter(|q| q.look != p.look) else {
                continue;
            };
            let e = self.looks[to.look];
            let left = (d.x * e.y - d.y * e.x).signum();
            let on = (to.at.x - p.at.x) * d.x + (to.at.y - p.at.y) * d.y;
            let side = left * on.signum() * self.radius;
            let o = Point2::new(p.at.x - d.y * side, p.at.y + d.x * side);
            for part in [1.0, 2.0] {
                let turn = left * part / 3.0 * std::f64::consts::TAU / LOOKS as f64;
                let (sin, cos) = turn.sine_cosine();
                let round = |x: f64, y: f64| Point2::new(x * cos - y * sin, x * sin + y * cos);
                let q = round(p.at.x - o.x, p.at.y - o.y);
                let at = Point2::new(o.x + q.x, o.y + q.y);
                out.push(corners(at, round(d.x, d.y)));
            }
        }
        out
    }

    /// A place before the end of a ramp, looking away from it or, to enter it, at it.
    pub fn gate(&self, at: Point2, out: Point2, enter: bool) -> Pose {
        let (look, by) = match enter {
            true => (self.look(Point2::new(-out.x, -out.y)), -NOSE - 200.0),
            false => (self.look(out), LONG - NOSE + 200.0),
        };
        Pose { at, look }.ahead(by, self)
    }

    /// A car at rest in a bay whose back line has this middle, looking out of it or into it.
    pub fn rests(&self, back: Point2, out: Point2) -> [Pose; 2] {
        let tail = LONG - NOSE;
        let looks_out = Pose {
            at: back,
            look: self.look(out),
        }
        .ahead(tail + 100.0, self);
        let looks_in = Pose {
            at: back,
            look: self.look(Point2::new(-out.x, -out.y)),
        };
        [looks_in.ahead(-NOSE - 100.0, self), looks_out]
    }
}

fn corners(at: Point2, d: Point2) -> [Point2; 4] {
    let (a, b, w) = (NOSE - LONG, NOSE, WIDE / 2.0);
    [(a, -w), (b, -w), (b, w), (a, w)]
        .map(|(u, v)| Point2::new(at.x + d.x * u - d.y * v, at.y + d.y * u + d.x * v))
}

/// Places and looks a car gets to.
pub struct Reached(Vec<bool>);

impl Reached {
    fn take(&mut self, g: &Ground, p: Pose) -> bool {
        let Some(c) = g.cell(p.at) else { return false };
        let new = !self.0[c * LOOKS + p.look];
        self.0[c * LOOKS + p.look] = true;
        new
    }

    fn has(&self, g: &Ground, p: Pose) -> bool {
        g.cell(p.at).is_some_and(|c| self.0[c * LOOKS + p.look])
    }

    /// Whether any car comes over a cell.
    pub fn comes(&self, cell: usize) -> bool {
        (0..LOOKS).any(|k| self.0[cell * LOOKS + k])
    }

    /// The same for a place near it, and a look beside it.
    pub fn near(&self, g: &Ground, p: Pose) -> bool {
        let by = [-250.0, 0.0, 250.0];
        by.iter().any(|x| {
            by.iter().any(|y| {
                let at = Point2::new(p.at.x + x, p.at.y + y);
                [0, 1, LOOKS - 1].iter().any(|k| {
                    let look = (p.look + k) % LOOKS;
                    self.has(g, Pose { at, look })
                })
            })
        })
    }
}
