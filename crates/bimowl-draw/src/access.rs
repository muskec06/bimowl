// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of access: the way on wheels into each room, circles to turn in, bays for chairs with their way to
//! a lift, and a cross on each room that is not reached.

use crate::{Drawing, Shape, TEXT, fitters, say, svg};
use bimowl_access::{CLEAR, LONG, Sheet, WIDE, slope};
use bimowl_core::model::{Mm, Point2, Project};
use bimowl_geom::{Geometry, Profile};

/// Ways, circles, and what is not reached or has no room.
pub(crate) const LAYERS: [&str; 3] = ["A-ACCS-WAYS", "A-ACCS-TURN", "A-ACCS-NONE"];
/// Half a cross, on paper.
const CROSS: Mm = 3.0;

pub(crate) fn draw(p: &Project, g: &Geometry, (level, n): (&str, f64), d: &mut Drawing) {
    let Some(s) = bimowl_access::sheet(p, g, level) else {
        return;
    };
    let id = |i: usize| p.elements[i].id().to_string();
    let to_lift = s.bays.iter().map(|b| (b.row, &b.path));
    for (i, way) in s.ways.iter().map(|w| (w.0, &w.1)).chain(to_lift) {
        for x in way.windows(2) {
            d.push(LAYERS[0], Some(&id(i)), Shape::Line(x[0], x[1]));
        }
        if let Some(q) = way.last() {
            d.push(LAYERS[0], Some(&id(i)), Shape::Circle(*q, 0.4 * n));
        }
    }
    for t in &s.turns {
        let layer = LAYERS[if t.fits() { 1 } else { 2 }];
        d.push(
            layer,
            Some(&id(t.of)),
            Shape::Circle(t.middle, t.asked / 2.0),
        );
    }
    for i in &s.lost {
        let Some(q) = g.items[*i].solids.first().map(|s| middle(&s.profile)) else {
            continue;
        };
        for k in [1.0, -1.0] {
            let (x, y) = (CROSS * n, CROSS * n * k);
            let line = Shape::Line(Point2::new(q.x - x, q.y - y), Point2::new(q.x + x, q.y + y));
            d.push(LAYERS[2], Some(&id(*i)), line);
        }
    }
    let (left, y) = crate::foot(d);
    for (k, word) in told(p, &s).into_iter().enumerate() {
        let wide = fitters::width(&word) * svg::text_size(0.8 * TEXT, n) * n;
        let at = Point2::new(left + wide / 2.0, y - (5.0 + 4.0 * k as f64) * n);
        d.push("A-ANNO", None, Shape::Text(at, 0.8 * TEXT, word));
    }
}

fn middle(f: &Profile) -> Point2 {
    match f {
        Profile::Circle { center, .. } => *center,
        Profile::Polygon { outer, .. } => {
            let n = outer.len().max(1) as f64;
            let s = outer.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
            Point2::new(s.0 / n, s.1 / n)
        }
    }
}

fn told(p: &Project, s: &Sheet) -> Vec<String> {
    let num = |v: f64| format!("{v:.0}");
    let mut out = vec![say::say(
        &p.language,
        "on wheels into {0} of {1} rooms of this floor; a chair of {2} x {3} mm, doors {4} clear, steps to {5}, slopes to {6} %",
        &[
            &s.ways.len().to_string(),
            &(s.ways.len() + s.lost.len()).to_string(),
            &num(WIDE),
            &num(LONG),
            &num(CLEAR),
            &num(s.step),
            &num(slope(p)),
        ],
    )];
    if !s.lost.is_empty() {
        out.push(
            say::word(
                &p.language,
                "crossed: no way without a step, a stair or a place too narrow",
            )
            .into(),
        );
    }
    if !s.turns.is_empty() {
        let fit = s.turns.iter().filter(|t| t.fits()).count();
        out.push(say::say(
            &p.language,
            "circles: room to turn, as asked; {0} of {1} are free",
            &[&fit.to_string(), &s.turns.len().to_string()],
        ));
    }
    if !s.bays.is_empty() {
        let far = s.bays.iter().filter_map(|b| b.lift).map(|l| l.1);
        out.push(say::say(
            &p.language,
            "{0} bays with room for a chair, at most {1} m to a lift",
            &[
                &s.bays.len().to_string(),
                &say::decimal(&p.language, format!("{:.1}", far.fold(0.0, f64::max))),
            ],
        ));
    }
    out
}
