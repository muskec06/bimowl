// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan for cars: the way into the worst bay with the strip its body sweeps, a cross on each bay no
//! car gets into, and how many are reached.

use crate::{Drawing, Shape, TEXT, fitters, say, svg};
use bimowl_cars::{Cars, LONG, WIDE, Way, Worst};
use bimowl_core::model::{Point2, Project};
use bimowl_geom::{Geometry, Profile};

/// The way, and bays without one.
pub(crate) const LAYERS: [&str; 2] = ["A-PRKG-WAYS", "A-PRKG-NONE"];

pub(crate) fn draw(p: &Project, g: &Geometry, (level, n): (&str, f64), d: &mut Drawing) {
    let (c, worst) = bimowl_cars::worst(p, g, level);
    let here = || c.rows.iter().filter(|r| p.elements[r.row].level == level);
    for r in here() {
        let id = p.elements[r.row].id().to_string();
        let lost = r.bays.iter().zip(&g.items[r.row].solids);
        for (_, s) in lost.filter(|(w, _)| w.lost()) {
            if let Profile::Polygon { outer, .. } = &s.profile
                && let [a, b, c, e] = outer[..]
            {
                d.push(LAYERS[1], Some(&id), Shape::Line(a, c));
                d.push(LAYERS[1], Some(&id), Shape::Line(b, e));
            }
        }
    }
    if let Some(w) = &worst {
        let id = p.elements[w.row].id().to_string();
        for k in 0..4 {
            for x in w.cars.windows(2) {
                d.push(LAYERS[0], Some(&id), Shape::Line(x[0][k], x[1][k]));
            }
        }
        for x in stops(&w.cars) {
            d.push(LAYERS[0], Some(&id), Shape::Polygon(x.to_vec()));
            // its front
            let m = |a: Point2, b: Point2, t: f64| {
                Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
            };
            let (a, b) = (m(x[1], x[0], 0.25), m(x[2], x[3], 0.25));
            d.push(LAYERS[0], Some(&id), Shape::Line(a, b));
        }
    }
    let (left, y) = crate::foot(d);
    for (k, word) in told(p, &c, &worst, level).into_iter().enumerate() {
        let wide = fitters::width(&word) * svg::text_size(0.8 * TEXT, n) * n;
        let at = Point2::new(left + wide / 2.0, y - (5.0 + 4.0 * k as f64) * n);
        d.push("A-ANNO", None, Shape::Text(at, 0.8 * TEXT, word));
    }
}

/// The car where it begins, where it changes its way and where it stands.
fn stops(all: &[[Point2; 4]]) -> Vec<[Point2; 4]> {
    let mut out: Vec<[Point2; 4]> = all.first().copied().into_iter().collect();
    for x in all.windows(3) {
        let go = |a: &[Point2; 4], b: &[Point2; 4]| {
            // along its left side
            let u = (a[2].x - a[3].x, a[2].y - a[3].y);
            let middle = |c: &[Point2; 4]| {
                let s = c.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
                (s.0 / 4.0, s.1 / 4.0)
            };
            let (m, n) = (middle(a), middle(b));
            (n.0 - m.0) * u.0 + (n.1 - m.1) * u.1 > 0.0
        };
        if go(&x[0], &x[1]) != go(&x[1], &x[2]) {
            out.push(x[1]);
        }
    }
    out.extend(all.last().copied());
    out
}

fn told(p: &Project, c: &Cars, worst: &Option<Worst>, level: &str) -> Vec<String> {
    let here = c.rows.iter().filter(|r| p.elements[r.row].level == level);
    let ways: Vec<&Way> = here.flat_map(|r| &r.bays).collect();
    let got = ways.iter().filter(|w| !w.lost()).count();
    let num = |v: f64| format!("{v:.0}");
    let first = say::say(
        &p.language,
        "a car of {0} x {1} mm that turns within {2} mm gets into {3} of {4} bays, with cars in all others",
        &[
            &num(LONG),
            &num(WIDE),
            &num(c.turn),
            &got.to_string(),
            &ways.len().to_string(),
        ],
    );
    let mut out = vec![first];
    if let Some(w) = worst {
        let id = p.elements[w.row].id().to_string();
        out.push(say::say(
            &p.language,
            "drawn: the strip it sweeps into bay {0} of {1}, the hardest to reach",
            &[&(w.bay + 1).to_string(), &id],
        ));
    }
    out
}
