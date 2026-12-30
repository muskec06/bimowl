// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How much lamps dazzle, as one number: the unified glare rating of the CIE (publication 117), 8 times the
//! logarithm of what each lamp does before the brightness of the room. To compare lamps, not to pass a limit.

use crate::back::{Closed, Lamp, Spot};
use bimowl_core::math::Exact;
use bimowl_core::model::{Mm, Point2};
use std::f64::consts::PI;

/// The eye of one who sits, over the table.
const EYE: Mm = 1200.0 - bimowl_light::TABLE;
/// From the wall behind.
const BACK: Mm = 300.0;

/// How far off the way one looks a lamp hangs (Guth): 1 straight ahead, more to the side.
/// `side`: its turn from upright, `off`: the angle from the way one looks, both in degrees.
pub(crate) fn guth(side: f64, off: f64) -> f64 {
    let fade = exp(-2.0 * side / 9.0);
    let a = (35.2 - 0.31889 * side - 1.22 * fade) * 1e-3 * off;
    let b = (21.0 + 0.26667 * side - 0.002963 * side * side) * 1e-5 * off * off;
    exp(a + b)
}

/// The same bits on every machine: halved until it is small, then its series.
fn exp(x: f64) -> f64 {
    let mut n = 0;
    let mut y = x;
    while y.abs() > 0.5 {
        (y, n) = (y / 2.0, n + 1);
    }
    let (mut sum, mut one) = (1.0, 1.0);
    for k in 1..20 {
        one *= y / f64::from(k);
        sum += one;
    }
    (0..n).fold(sum, |v, _| v * v)
}

/// By halves: the whole power of two, and the series of what is left.
fn log10(x: f64) -> f64 {
    let (mut v, mut n) = (x, 0.0);
    while v >= 1.5 {
        (v, n) = (v / 2.0, n + 1.0);
    }
    while v < 0.75 {
        (v, n) = (v * 2.0, n - 1.0);
    }
    let t = (v - 1.0) / (v + 1.0);
    let series: f64 = (0..30)
        .map(|k| t.powi(2 * k + 1) / f64::from(2 * k + 1))
        .sum();
    (2.0 * series + n * std::f64::consts::LN_2) / std::f64::consts::LN_10
}

/// What shines of a lamp, m², as large as it looks to the eye.
fn looks(l: &Lamp, d: [f64; 3], far: f64) -> f64 {
    let down = (d[2] / far).abs();
    l.opens[0] * down + l.opens[1] * (1.0 - down * down).max(0.0).sqrt()
}

/// The rating of one who sits at `at` and looks level along `way`, clean and new lamps; `None` if no lamp is
/// in sight.
pub(crate) fn seen(room: &Closed, lamps: &[Lamp], at: Point2, way: Point2) -> Option<f64> {
    let eye = [at.x, at.y, EYE];
    let ahead = [way.x, way.y, 0.0];
    let behind = room.thrown(&Spot {
        at: eye,
        looks: ahead,
    }) / PI;
    let mut sum = 0.0;
    for l in lamps {
        let d = [l.at[0] - eye[0], l.at[1] - eye[1], l.at[2] - eye[2]];
        let far = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let ahead = d[0] * way.x + d[1] * way.y;
        if ahead <= 1.0 || d[2] <= 0.0 || !room.sees(l.at, eye) {
            continue;
        }
        let area = looks(l, d, far);
        if area <= 0.0 {
            continue;
        }
        let to = [-d[0], -d[1], -d[2]];
        let candela = l.candela(to, far);
        let off = (ahead / far).clamp(-1.0, 1.0).arccosine().to_degrees();
        let left = d[1] * way.x - d[0] * way.y;
        let side = left.abs().arctangent2(d[2]).to_degrees();
        let p = guth(side, off);
        sum += candela * candela / (area * far * far / 1e6) / (p * p);
    }
    (sum > 0.0 && behind > 0.0).then(|| 8.0 * log10(0.25 / behind * sum))
}

/// The worst of the seats before the middle of the walls round the room, each with its back to the wall.
pub(crate) fn worst(room: &Closed, lamps: &[Lamp], ring: &[Point2]) -> Option<f64> {
    let n = ring.len();
    let sides = (0..n).map(|i| (ring[i], ring[(i + 1) % n]));
    let seats = sides.filter_map(|(a, b)| {
        let long = (b.x - a.x).hypotenuse(b.y - a.y);
        // counter-clockwise: the room is on the left
        let way = Point2::new((a.y - b.y) / long.max(1.0), (b.x - a.x) / long.max(1.0));
        let at = Point2::new(
            (a.x + b.x) / 2.0 + way.x * BACK,
            (a.y + b.y) / 2.0 + way.y * BACK,
        );
        (long > 1000.0).then(|| seen(room, lamps, at, way))?
    });
    seats.reduce(f64::max)
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)]
mod tests {
    use super::*;
    use crate::back::Shine;

    #[test]
    fn the_functions_are_those_of_the_library() {
        for x in [-6.0f64, -0.3, 0.0, 0.2, 1.0, 3.7] {
            assert!((exp(x) / x.exp() - 1.0).abs() < 1e-13, "{x}");
        }
        for x in [1e-4f64, 0.3, 1.0, 2.0, 77.0, 1e6] {
            assert!((log10(x) - x.log10()).abs() < 1e-13, "{x}");
        }
        // straight ahead 1, farther off more
        assert!((guth(0.0, 0.0) - 1.0).abs() < 1e-12);
        assert!(guth(0.0, 40.0) > guth(0.0, 20.0));
    }

    /// One lamp before the eye by hand.
    #[test]
    fn one_lamp_by_the_formula() {
        let q = Point2::new;
        let ring = vec![
            q(0.0, 0.0),
            q(6000.0, 0.0),
            q(6000.0, 4000.0),
            q(0.0, 4000.0),
        ];
        let mut room = Closed::new(&ring, 2050.0, [0.7, 0.5, 0.2], &[]);
        let l = [Lamp {
            at: [3000.0, 2000.0, 2050.0],
            way: q(1.0, 0.0),
            lumens: 3600.0,
            opens: [0.36, 0.0],
            shine: Shine::Even,
        }];
        room.light(&l, 0.0);
        let (at, way) = (q(300.0, 2000.0), q(1.0, 0.0));
        let got = seen(&room, &l, at, way).unwrap();
        // so far ahead and up, m
        let high = (2050.0 - EYE) / 1000.0;
        let far = (2.7f64 * 2.7 + high * high).sqrt();
        let down = high / far;
        // the brightness of a lamp by the cosine is the same from all sides
        let bright = 3600.0 / PI / 0.36;
        let solid = 0.36 * down / (far * far);
        let p = guth(0.0, (2.7 / far).arccosine().to_degrees());
        let eye = Spot {
            at: [300.0, 2000.0, EYE],
            looks: [1.0, 0.0, 0.0],
        };
        let behind = room.thrown(&eye) / PI;
        let want = 8.0 * log10(0.25 / behind * bright * bright * solid / (p * p));
        assert!((got - want).abs() < 1e-9, "{got} {want}");
        assert!(got > 10.0 && got < 30.0, "{got}");
        // the back turned to it
        assert_eq!(seen(&room, &l, q(5900.0, 2000.0), q(1.0, 0.0)), None);
    }
}
