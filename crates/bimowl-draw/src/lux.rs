// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of light: curves where it is equally bright on a table, over the lamps and the plan in grey.

use crate::labels::{self, Rect};
use crate::{Drawing, Shape, TEXT, fitters, len, say, sub, svg};
use bimowl_core::model::{Point2, Project};
use bimowl_geom::Geometry;
use bimowl_lux::{Field, Net};
use std::collections::BTreeMap;

/// The layer of the curves.
pub(crate) const CURVES: &str = "E-LITE-LUXX";
/// A curve shorter than so many mm on paper has no number.
const SHORT: f64 = 12.0;

/// The light of a level: rooms with their curves' net.
pub(crate) fn lit(p: &Project, g: &Geometry, level: &str) -> Vec<(Field, Net)> {
    bimowl_lux::nets(p, g, |i| p.elements[i].level == level)
}

/// What stands under the name of a room: `358 lx (219-609)`, in a narrow one `358 lx`.
pub(crate) fn tags(lit: &[(Field, Net)], n: f64) -> BTreeMap<usize, String> {
    let one = |f: &Field, net: &Net| {
        let mean = format!("{:.0} lx", f.mean());
        let all = format!("{mean} ({:.0}-{:.0})", f.least(), f.most());
        let b = labels::text_box(Point2::default(), 0.8 * TEXT, &all, n);
        let wide = net.step.0 * net.across.saturating_sub(1) as f64;
        if b.2 - b.0 < wide { all } else { mean }
    };
    lit.iter().map(|(f, net)| (f.room, one(f, net))).collect()
}

/// Takes away what of the curves lies under the names of rooms.
pub(crate) fn clear(d: &mut Drawing, n: f64) {
    let texts = d.prims.iter().filter(|x| x.layer != CURVES);
    let names: Vec<Rect> = texts
        .filter_map(|x| match &x.shape {
            Shape::Text(c, h, t) => Some(labels::text_box(*c, *h, t, n).grow(0.2 * n)),
            _ => None,
        })
        .collect();
    d.prims.retain(|x| match x.shape {
        Shape::Line(a, b) if x.layer == CURVES => !names.iter().any(|r| r.crossed(a, b)),
        _ => true,
    });
}

/// The place on a curve half of its length on, and the way it goes there.
fn half(line: &[Point2]) -> (Point2, f64) {
    let all: f64 = line.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
    let mut left = all / 2.0;
    for w in line.windows(2) {
        let d = len(sub(w[1], w[0]));
        if left <= d && d > 0.0 {
            let t = left / d;
            let at = |a: f64, b: f64| a + (b - a) * t;
            return (Point2::new(at(w[0].x, w[1].x), at(w[0].y, w[1].y)), all);
        }
        left -= d;
    }
    (line[0], all)
}

/// Lamps, curves and what they mean, before the names of rooms look for a place.
pub(crate) fn draw(p: &Project, g: &Geometry, lit: &[(Field, Net)], n: f64, d: &mut Drawing) {
    let points = bimowl_points::points(p, g).points;
    let rooms: Vec<usize> = lit.iter().map(|x| x.0.room).collect();
    let here = |x: &&bimowl_points::Point| x.sort == "light" && rooms.contains(&x.room);
    for x in points
        .iter()
        .filter(here)
        .filter(|x| !x.id.ends_with(".cove"))
    {
        let way = x
            .out
            .map_or(Point2::new(1.0, 0.0), |w| Point2::new(w.y, -w.x));
        for (_, shapes) in fitters::signs("light", x.count, x.at, way, 0.6 * n) {
            for s in shapes {
                d.push(fitters::layer("light"), Some(&x.id), s);
            }
        }
    }
    let mut taken: Vec<Rect> = Vec::new();
    for (f, net) in lit {
        let id = p.elements[f.room].id().to_string();
        let levels = net.levels();
        let curves: Vec<(f64, Vec<Point2>)> = levels
            .iter()
            .flat_map(|v| net.curves(*v).into_iter().map(|c| (*v, c)))
            .collect();
        let mut numbers = Vec::new();
        for (v, c) in &curves {
            let (at, long) = half(c);
            let text = format!("{v:.0}");
            let b = labels::text_box(at, 0.7 * TEXT, &text, n).grow(0.3 * n);
            if long < SHORT * n || taken.iter().any(|t| t.meets(&b)) {
                continue;
            }
            taken.push(b);
            numbers.push((*v, b));
            d.push(CURVES, Some(&id), Shape::Text(at, 0.7 * TEXT, text));
        }
        for (v, c) in &curves {
            for w in c.windows(2) {
                let under = |b: &Rect| b.crossed(w[0], w[1]);
                // a curve ends beside its number
                if len(sub(w[1], w[0])) > 1e-6 && !numbers.iter().any(|x| x.0 == *v && under(&x.1))
                {
                    d.push(CURVES, Some(&id), Shape::Line(w[0], w[1]));
                }
            }
        }
    }
    let (left, y) = crate::foot(d);
    let word = say::word(
        &p.language,
        "lux at the height of a table, after some years, by lamps alone: a curve where it is as bright as its number; in a room the mean (least-most)",
    );
    let wide = fitters::width(word) * svg::text_size(0.8 * TEXT, n) * n;
    let at = Point2::new(left + wide / 2.0, y - 5.0 * n);
    d.push("A-ANNO", None, Shape::Text(at, 0.8 * TEXT, word.into()));
}
