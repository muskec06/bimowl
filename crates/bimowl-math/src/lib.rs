// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Sine, arctangent and their like with the same result on every machine. The standard library
//! asks the system for them, and systems differ in the last digit: enough for another IFC file.
//! Here is only what IEEE 754 defines to the bit (+ - * / and the square root). clippy.toml
//! forbids the others. Polynomials and constants are those of FDLIBM (see NOTICE.md).

use std::f64::consts::{FRAC_PI_2, LN_2, LN_10, PI, SQRT_2, TAU};

/// The functions as methods, named in full to tell them from those of the standard library.
pub trait Exact: Sized {
    fn sine(self) -> f64;
    fn cosine(self) -> f64;
    fn sine_cosine(self) -> (f64, f64);
    fn tangent(self) -> f64;
    fn arcsine(self) -> f64;
    fn arccosine(self) -> f64;
    fn arctangent(self) -> f64;
    /// Angle of the point (`x`, self), from -π to π.
    fn arctangent2(self, x: f64) -> f64;
    /// Length of (self, `other`).
    fn hypotenuse(self, other: f64) -> f64;
    /// The natural logarithm of a positive number.
    fn logarithm(self) -> f64;
    /// e to this power; right for what is neither huge nor nearly nothing (-700 to 700).
    fn exponential(self) -> f64;
    /// The logarithm to the base of ten.
    fn decades(self) -> f64;
}

/// `x` less the nearest multiple of π/2, in two parts, and which quarter that is.
fn quarter(x: f64) -> (f64, f64, i64) {
    // π/2 in pieces of 33 bits, each with what is left after it
    const PARTS: [(f64, f64); 3] = [
        (1.570_796_326_734_125_6, 6.077_100_506_506_192e-11),
        (6.077_100_506_303_966e-11, 2.022_266_248_795_950_6e-21),
        (2.022_266_248_711_166_5e-21, 8.478_427_660_368_9e-32),
    ];
    if x.abs() <= std::f64::consts::FRAC_PI_4 {
        return (x, 0.0, 0);
    }
    // nobody turns a million times; if so, this is still the same everywhere
    let x = if x.abs() > 1e6 { x % TAU } else { x };
    let n = (x * std::f64::consts::FRAC_2_PI).round_ties_even();
    let mut r = x - n * PARTS[0].0;
    let mut w = n * PARTS[0].1;
    for (part, rest) in &PARTS[1..] {
        // far from a multiple the first piece is enough
        if (r - w).abs() > x.abs() * 1e-5 {
            break;
        }
        let t = r;
        w = n * part;
        r = t - w;
        w = n * rest - ((t - r) - w);
    }
    let y = r - w;
    (y, (r - y) - w, n as i64)
}

/// Sine and cosine of `x + y` for |x| up to π/4, `y` its tail.
fn kernel(x: f64, y: f64) -> (f64, f64) {
    const S: [f64; 6] = [
        -1.666_666_666_666_663_2e-1,
        8.333_333_333_322_49e-3,
        -1.984_126_982_985_795e-4,
        2.755_731_370_707_006_8e-6,
        -2.505_076_025_340_686_3e-8,
        1.589_690_995_211_55e-10,
    ];
    const C: [f64; 6] = [
        4.166_666_666_666_66e-2,
        -1.388_888_888_887_411e-3,
        2.480_158_728_947_673e-5,
        -2.755_731_435_139_066_3e-7,
        2.087_572_321_298_175e-9,
        -1.135_964_755_778_819_5e-11,
    ];
    let z = x * x;
    let v = z * x;
    let r = S[1] + z * (S[2] + z * (S[3] + z * (S[4] + z * S[5])));
    let sin = x - ((z * (0.5 * y - v * r) - y) - v * S[0]);
    let r = z * (C[0] + z * (C[1] + z * (C[2] + z * (C[3] + z * (C[4] + z * C[5])))));
    let half = 0.5 * z;
    let w = 1.0 - half;
    let cos = w + (((1.0 - w) - half) + (z * r - x * y));
    (sin, cos)
}

impl Exact for f64 {
    fn sine(self) -> f64 {
        self.sine_cosine().0
    }

    fn cosine(self) -> f64 {
        self.sine_cosine().1
    }

    fn sine_cosine(self) -> (f64, f64) {
        if !self.is_finite() {
            return (f64::NAN, f64::NAN);
        }
        let (x, y, n) = quarter(self);
        let (s, c) = kernel(x, y);
        match n.rem_euclid(4) {
            0 => (s, c),
            1 => (c, -s),
            2 => (-s, -c),
            _ => (-c, s),
        }
    }

    fn tangent(self) -> f64 {
        let (s, c) = self.sine_cosine();
        s / c
    }

    fn arcsine(self) -> f64 {
        self.arctangent2(((1.0 - self) * (1.0 + self)).sqrt())
    }

    fn arccosine(self) -> f64 {
        ((1.0 - self) * (1.0 + self)).sqrt().arctangent2(self)
    }

    fn arctangent(self) -> f64 {
        // arctangent of 1/2, 1, 3/2 and infinity, each with its tail
        const AT: [(f64, f64); 4] = [
            (4.636_476_090_008_061e-1, 2.269_877_745_296_168_7e-17),
            (std::f64::consts::FRAC_PI_4, 3.061_616_997_868_383e-17),
            (9.827_937_232_473_29e-1, 1.390_331_103_123_099_8e-17),
            (FRAC_PI_2, 6.123_233_995_736_766e-17),
        ];
        const A: [f64; 11] = [
            3.333_333_333_333_293e-1,
            -1.999_999_999_987_648_3e-1,
            1.428_571_427_250_346_6e-1,
            -1.111_111_040_546_235_6e-1,
            9.090_887_133_436_507e-2,
            -7.691_876_205_044_83e-2,
            6.661_073_137_387_531e-2,
            -5.833_570_133_790_573_5e-2,
            4.976_877_994_615_932_4e-2,
            -3.653_157_274_421_691_6e-2,
            1.628_582_011_536_578_2e-2,
        ];
        let a = self.abs();
        let (from, x) = match a {
            _ if a < 0.4375 => (None, a),
            _ if a < 0.6875 => (Some(0), (2.0 * a - 1.0) / (2.0 + a)),
            _ if a < 1.1875 => (Some(1), (a - 1.0) / (a + 1.0)),
            _ if a < 2.4375 => (Some(2), (a - 1.5) / (1.0 + 1.5 * a)),
            _ => (Some(3), -1.0 / a),
        };
        let z = x * x;
        let w = z * z;
        let s1 = z * (A[0] + w * (A[2] + w * (A[4] + w * (A[6] + w * (A[8] + w * A[10])))));
        let s2 = w * (A[1] + w * (A[3] + w * (A[5] + w * (A[7] + w * A[9]))));
        let out = match from {
            None => x - x * (s1 + s2),
            Some(i) => AT[i].0 - ((x * (s1 + s2) - AT[i].1) - x),
        };
        out.copysign(self)
    }

    fn arctangent2(self, x: f64) -> f64 {
        const TAIL: f64 = 1.224_646_799_147_353_2e-16;
        let y = self;
        if x.is_nan() || y.is_nan() {
            return f64::NAN;
        }
        let back = x.is_sign_negative();
        let z = if y == 0.0 {
            return if back { PI.copysign(y) } else { y };
        } else if x.is_infinite() && y.is_infinite() {
            std::f64::consts::FRAC_PI_4
        } else if x == 0.0 || y.is_infinite() {
            return FRAC_PI_2.copysign(y);
        } else {
            (y / x).abs().arctangent()
        };
        let z = if back { PI - (z - TAIL) } else { z };
        z.copysign(y)
    }

    fn hypotenuse(self, other: f64) -> f64 {
        (self * self + other * other).sqrt()
    }

    /// `m * 2^k` with m about 1, then the series of the inverse hyperbolic tangent.
    fn logarithm(self) -> f64 {
        if self.is_nan() || self <= 0.0 || self.is_infinite() || !self.is_normal() {
            return match self {
                0.0 => f64::NEG_INFINITY,
                f64::INFINITY => self,
                x if x > 0.0 => (x * TWO_54).logarithm() - 54.0 * LN_2,
                _ => f64::NAN,
            };
        }
        let bits = self.to_bits();
        let mut k = ((bits >> 52) & 0x7ff) as i64 - 1023;
        let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | (1023 << 52));
        if m > SQRT_2 {
            m /= 2.0;
            k += 1;
        }
        let s = (m - 1.0) / (m + 1.0);
        let q = s * s;
        let sum = (0..14)
            .rev()
            .fold(0.0, |a, n| a * q + 1.0 / f64::from(2 * n + 1));
        k as f64 * LN_2 + 2.0 * s * sum
    }

    /// 2 to a whole power times the series of what is left.
    fn exponential(self) -> f64 {
        if self.is_nan() {
            return self;
        }
        if self.abs() > 700.0 {
            return if self > 0.0 { f64::INFINITY } else { 0.0 };
        }
        let k = (self / LN_2).round();
        let r = self - k * LN_2;
        let sum = (1..=18).rev().fold(1.0, |a, n| 1.0 + a * r / f64::from(n));
        sum * f64::from_bits(((k as i64 + 1023) as u64) << 52)
    }

    fn decades(self) -> f64 {
        self.logarithm() / LN_10
    }
}

const TWO_54: f64 = 18_014_398_509_481_984.0;

#[cfg(test)]
#[allow(clippy::disallowed_methods)]
mod tests {
    use super::*;

    /// How many numbers lie between two.
    fn steps(a: f64, b: f64) -> u64 {
        let key = |v: f64| {
            let k = v.to_bits() as i64;
            if k < 0 { i64::MIN - k } else { k }
        };
        key(a).abs_diff(key(b))
    }

    #[test]
    fn as_good_as_the_library() {
        let mut worst = [0; 7];
        for i in -200_000..=200_000_i32 {
            let x = f64::from(i) * 0.000_731;
            let u = f64::from(i) / 200_000.0;
            let y = f64::from(i % 997) * 3.7 + 0.1;
            let all = [
                (x.sine(), x.sin()),
                (x.cosine(), x.cos()),
                (x.tangent(), x.tan()),
                (u.arcsine(), u.asin()),
                (u.arccosine(), u.acos()),
                (y.arctangent2(x), y.atan2(x)),
                (x.hypotenuse(y), x.hypot(y)),
            ];
            for (w, (a, b)) in worst.iter_mut().zip(all) {
                *w = steps(a, b).max(*w);
            }
        }
        let limits = [1, 1, 3, 3, 3, 2, 1];
        assert!(worst.iter().zip(limits).all(|(w, l)| *w <= l), "{worst:?}");
    }

    #[test]
    fn corners_and_signs() {
        assert_eq!((0.0_f64.sine(), 0.0_f64.cosine()), (0.0, 1.0));
        for k in -8..=8 {
            let x = f64::from(k) * FRAC_PI_2;
            assert_eq!(x.sine_cosine(), x.sin_cos(), "{k} quarters");
        }
        for y in [-2.0, -0.0, 0.0, 2.0, f64::INFINITY] {
            for x in [-2.0, -0.0, 0.0, 2.0, f64::NEG_INFINITY] {
                let (a, b) = (y.arctangent2(x), f64::atan2(y, x));
                assert!(
                    a == b && a.is_sign_negative() == b.is_sign_negative(),
                    "{y} {x}"
                );
            }
        }
        assert_eq!((1.0_f64.arcsine(), (-1.0_f64).arccosine()), (FRAC_PI_2, PI));
        // along an axis a length is what it is
        for v in [0.1, 1234.567, 8100.0, 1e-9] {
            assert_eq!((v.hypotenuse(0.0), 0.0_f64.hypotenuse(-v)), (v, v));
        }
        assert!(2.0_f64.arcsine().is_nan() && f64::NAN.sine().is_nan());
    }

    #[test]
    fn logarithms_and_powers() {
        for i in 1..=100_000 {
            let x = f64::from(i) * 0.013;
            let y = f64::from(i - 50_000) * 0.0009;
            assert!(
                (x.logarithm() - x.ln()).abs() < 4e-15 * x.ln().abs().max(1.0),
                "{x}"
            );
            assert!((y.exponential() / y.exp() - 1.0).abs() < 2e-14, "{y}");
        }
        assert_eq!((1.0_f64.logarithm(), 0.0_f64.exponential()), (0.0, 1.0));
        assert!((1e-7_f64.decades() + 7.0).abs() < 1e-14);
        assert!((5e-324_f64.logarithm() - 5e-324_f64.ln()).abs() < 1e-10);
        assert!((-1.0_f64).logarithm().is_nan() && 0.0_f64.logarithm() == f64::NEG_INFINITY);
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        for i in 1..5000 {
            let x = f64::from(i) * 0.0137;
            for v in [x.logarithm(), (x - 30.0).exponential(), x.decades()] {
                h = (h ^ v.to_bits()).wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        assert_eq!(h, 38_867_307_174_865_619);
    }

    /// The bits themselves: this test runs on every kind of machine we build for.
    #[test]
    fn the_same_bits_everywhere() {
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        for i in 0..5000 {
            let x = f64::from(i) * 0.0137 - 30.0;
            let (s, c) = x.sine_cosine();
            for v in [
                s,
                c,
                x.tangent(),
                s.arcsine(),
                s.arctangent2(c),
                x.hypotenuse(s),
            ] {
                h = (h ^ v.to_bits()).wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        assert_eq!(h, 4_073_675_333_467_541_962);
    }
}
