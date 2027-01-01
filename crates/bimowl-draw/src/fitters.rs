// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Signs of the points for water, waste, power and light on the sheets of rooms, as large on paper at any
//! scale. In a plan they stand before their wall, on a wall where they are, with the height over the floor.

use crate::labels::{Rect, text_box};
use crate::{Shape, TEXT, say};
use bimowl_core::model::{Mm, Point2};

/// Drawn last; only sheets with points have these layers.
pub const LAYERS: [&str; 25] = [
    "P-DOMW",
    "P-SANR",
    "E-POWR",
    "E-LITE",
    "E-DATA",
    crate::power::SWITCHED,
    crate::lux::CURVES,
    crate::lux::DAYS,
    crate::fire::LAYERS[0],
    crate::fire::LAYERS[1],
    crate::fire::LAYERS[2],
    crate::fire::LAYERS[3],
    crate::fire::LAYERS[4],
    crate::sound::LAYERS[0],
    crate::sound::LAYERS[1],
    crate::sound::LAYERS[2],
    crate::sound::LAYERS[3],
    crate::sound::LAYERS[4],
    crate::flow::LAYERS[0],
    crate::flow::LAYERS[1],
    crate::cars::LAYERS[0],
    crate::cars::LAYERS[1],
    crate::access::LAYERS[0],
    crate::access::LAYERS[1],
    crate::access::LAYERS[2],
];

/// Half of a sign, on paper.
pub const SIGN: Mm = 1.1;
/// From one sign to the next.
pub const STEP: Mm = 2.6;
/// Height of the words beside signs, in mm at 1:100 as [`TEXT`].
const SMALL: Mm = 0.72 * TEXT;

pub fn layer(sort: &str) -> &'static str {
    match sort {
        "water" | "hot" => LAYERS[0],
        "waste" => LAYERS[1],
        "power" | "socket" => LAYERS[2],
        "switch" | "light" => LAYERS[3],
        _ => LAYERS[4],
    }
}

/// What the legend calls it.
pub(crate) fn word(sort: &str) -> &'static str {
    match sort {
        "water" => "cold water",
        "hot" => "hot water",
        "waste" => "drain",
        "power" => "fixed connection",
        "socket" => "socket",
        "switch" => "switch",
        "light" => "light",
        _ => "data",
    }
}

/// The sign of a sort at `at`; `r` is half as large as it is.
pub fn sign(sort: &str, at: Point2, r: Mm) -> Vec<Shape> {
    let on = |x: Mm, y: Mm| Point2::new(at.x + x * r, at.y + y * r);
    let line = |a: (Mm, Mm), b: (Mm, Mm)| Shape::Line(on(a.0, a.1), on(b.0, b.1));
    let d = std::f64::consts::FRAC_1_SQRT_2;
    match sort {
        "water" => vec![Shape::Circle(at, r), line((0.0, -1.0), (0.0, 1.0))],
        "hot" => vec![
            Shape::Circle(at, r),
            line((0.0, -1.0), (0.0, 1.0)),
            line((-1.0, 0.0), (1.0, 0.0)),
        ],
        "waste" => vec![Shape::Circle(at, r), Shape::Circle(at, 0.5 * r)],
        "power" => vec![
            Shape::Polygon(vec![
                on(-0.9, -0.9),
                on(0.9, -0.9),
                on(0.9, 0.9),
                on(-0.9, 0.9),
            ]),
            line((-0.9, -0.9), (0.9, 0.9)),
        ],
        "socket" => vec![
            Shape::Arc(on(0.0, -0.5), r, 0.0, 180.0),
            line((-1.0, -0.5), (1.0, -0.5)),
            line((0.0, 0.5), (0.0, 1.0)),
        ],
        "switch" => vec![
            Shape::Circle(on(-0.4, -0.4), 0.5 * r),
            line((-0.05, -0.05), (1.0, 1.0)),
            line((1.0, 1.0), (0.6, 1.0)),
        ],
        "light" => vec![
            Shape::Circle(at, r),
            line((-d, -d), (d, d)),
            line((-d, d), (d, -d)),
        ],
        _ => vec![Shape::Polygon(vec![
            on(-1.0, -0.8),
            on(1.0, -0.8),
            on(0.0, 0.9),
        ])],
    }
}

/// Signs side by side round `at`, one for each of `count`.
pub fn signs(sort: &str, count: u32, at: Point2, u: Point2, n: f64) -> Vec<(Point2, Vec<Shape>)> {
    let each = (0..count).map(|k| {
        let x = (f64::from(k) - f64::from(count - 1) / 2.0) * 2.2 * SIGN * n;
        let at = Point2::new(at.x + u.x * x, at.y + u.y * x);
        (at, sign(sort, at, SIGN * n))
    });
    each.collect()
}

/// The height of the point at `at` beside its sign, or over or under it, where nothing else is. `taken`
/// holds the signs and the words already placed; `lines` are better not crossed either.
pub(crate) fn height(
    at: Point2,
    z: Mm,
    taken: &mut Vec<Rect>,
    lines: &[(Point2, Point2)],
    n: f64,
) -> Shape {
    let high = SMALL / 100.0 * n;
    beside(at, &format!("{z:.0}"), Some(high), taken, lines, n)
}

/// A word beside the sign at `at` in the same way, higher than `floor`.
pub(crate) fn beside(
    at: Point2,
    text: &str,
    floor: Option<Mm>,
    taken: &mut Vec<Rect>,
    lines: &[(Point2, Point2)],
    n: f64,
) -> Shape {
    let high = SMALL / 100.0 * n;
    let half = 0.3 * high * text.chars().count() as f64 + 0.2 * n;
    let (x, y) = (half + (SIGN + 0.3) * n, high / 2.0 + (SIGN + 0.4) * n);
    let mut spots = Vec::new();
    for k in 0..6 {
        let far = f64::from(k) * STEP / 2.0 * n;
        for (x, y) in [
            (x + far, 0.0),
            (-x - far, 0.0),
            (0.0, y + far),
            (0.0, -y - far),
            (x, y + far),
            (-x, y + far),
            (x, -y - far),
            (-x, -y - far),
        ] {
            spots.push(Point2::new(at.x + x, at.y + y));
        }
    }
    let own = |q: &Point2| text_box(*q, SMALL, text, n);
    let free =
        |q: &&Point2| floor.is_none_or(|f| q.y > f) && !taken.iter().any(|t| own(q).meets(t));
    let clear = |q: &&Point2| free(q) && !lines.iter().any(|l| own(q).crossed(l.0, l.1));
    let crossed = |q: &&Point2| lines.iter().filter(|l| own(q).crossed(l.0, l.1)).count();
    let q = spots.iter().find(clear).or_else(|| match floor {
        Some(_) => spots.iter().find(free),
        None => spots.iter().filter(free).min_by_key(crossed),
    });
    let q = q.copied().unwrap_or(spots[0]);
    let own = own(&q);
    taken.push(own);
    Shape::Text(q, SMALL, text.to_string())
}

/// About how long a text is, for one of height 1.
pub(crate) fn width(t: &str) -> f64 {
    let each = t.chars().map(|c| match c {
        'i' | 'l' | 'j' | 't' | 'f' | 'r' | 'ı' | ',' | ' ' => 0.29,
        'm' | 'w' | 'M' | 'W' => 0.86,
        c if c.is_uppercase() => 0.7,
        _ => 0.56,
    });
    each.sum()
}

/// Rows of the legend from (0, 0) down: layer and shape. Its width and height come last.
pub fn legend(
    language: &str,
    sorts: &[&'static str],
    n: f64,
) -> (Vec<(&'static str, Shape)>, Mm, Mm) {
    let mut out = Vec::new();
    let (mut wide, mut y): (Mm, Mm) = (0.0, 0.0);
    // words start at one line, but texts are placed by their middle
    let mut text = |out: &mut Vec<_>, x: Mm, y: Mm, t: String| {
        let w = width(&t) * SMALL / 100.0 * n;
        out.push(("A-ANNO", Shape::Text(Point2::new(x + w / 2.0, y), SMALL, t)));
        wide = wide.max(x + w);
    };
    for sort in sorts {
        y -= 4.0 * n;
        let at = Point2::new(SIGN * n, y);
        out.extend(
            sign(sort, at, SIGN * n)
                .into_iter()
                .map(|s| (layer(sort), s)),
        );
        text(
            &mut out,
            4.5 * n,
            y,
            say::word(language, word(sort)).to_string(),
        );
    }
    y -= 4.0 * n;
    text(
        &mut out,
        0.0,
        y,
        say::say(language, "heights over the floor, mm", &[]),
    );
    (out, wide, -y + 2.0 * n)
}
