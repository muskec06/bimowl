// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pipes of the radiators on the sheet of services: flow in one line, return dashed beside it.

use crate::{Drawing, Field, Shape, TEXT, labels, say, svg};
use bimowl_core::model::{Mm, Point2, Project};
use bimowl_geom::Geometry;
use bimowl_pipes::{Branch, Leg, Net, OnLevel, name, size};

/// Half the distance between flow and return.
const HALF: Mm = 35.0;
pub(crate) const FLOW: &str = "M-HOTW-SUPP";
pub(crate) const RETURN: &str = "M-HOTW-RETN";

fn way(l: &Leg) -> Point2 {
    let long = l.length().max(1.0);
    Point2::new((l.b.x - l.a.x) / long, (l.b.y - l.a.y) / long)
}

/// One of the two lines of a branch, `by` to the left of its middle.
fn line(b: &Branch, by: Mm) -> Vec<Point2> {
    let ways: Vec<Point2> = b.legs.iter().map(way).collect();
    let left = |d: Point2| Point2::new(-d.y * by, d.x * by);
    let mut out = Vec::new();
    for (i, l) in b.legs.iter().enumerate() {
        let n = left(ways[i]);
        // where it leaves another one it begins on the line of its kind there
        let before = match i {
            0 => b.off.map_or(Point2::default(), left),
            _ => left(ways[i - 1]),
        };
        let turns = |a: Point2| (a.x * n.x + a.y * n.y).abs() < 1e-6;
        let m = if turns(before) {
            before
        } else {
            Point2::default()
        };
        out.push(Point2::new(l.a.x + n.x + m.x, l.a.y + n.y + m.y));
    }
    if let (Some(l), Some(d)) = (b.legs.last(), ways.last()) {
        let n = left(*d);
        out.push(Point2::new(l.b.x + n.x, l.b.y + n.y));
    }
    out
}

fn on<'a>(all: &'a [Net], level: &str) -> Vec<(&'a Net, &'a OnLevel)> {
    let of = |n: &'a Net| n.levels.iter().map(move |l| (n, l));
    all.iter()
        .flat_map(of)
        .filter(|(_, l)| l.level == level)
        .collect()
}

pub(crate) fn has(p: &Project, g: &Geometry, level: &str) -> bool {
    !on(&bimowl_pipes::nets(p, g), level).is_empty()
}

/// Lines, sizes where they change, and the risers with what they carry.
pub(crate) fn draw(p: &Project, g: &Geometry, level: &str, n: f64, d: &mut Drawing) {
    let all = bimowl_pipes::nets(p, g);
    let mut texts: Vec<(Point2, Point2, Mm, String)> = Vec::new();
    for (net, on) in on(&all, level) {
        let id = p.elements[net.boiler].id().to_string();
        for b in &on.branches {
            for (layer, by) in [(FLOW, HALF), (RETURN, -HALF)] {
                for w in line(b, by).windows(2) {
                    d.push(layer, Some(&id), Shape::Line(w[0], w[1]));
                }
            }
            // the longest piece of each size of a branch tells it
            let mut told: Vec<(String, Leg)> = Vec::new();
            for l in &b.legs {
                let s = name(size(l.watts));
                match told.iter_mut().find(|t| t.0 == s) {
                    Some(t) if t.1.length() < l.length() => t.1 = *l,
                    Some(_) => {}
                    None => told.push((s, *l)),
                }
            }
            for (s, l) in told.into_iter().filter(|t| t.1.length() > 600.0) {
                let mid = Point2::new((l.a.x + l.b.x) / 2.0, (l.a.y + l.b.y) / 2.0);
                texts.push((mid, way(&l), l.length(), s));
            }
        }
    }
    for net in &all {
        let here = net
            .risers
            .iter()
            .filter(|r| r.from == level || r.to == level);
        let here: Vec<_> = here.collect();
        let Some(r) = here.iter().max_by(|a, b| a.watts.total_cmp(&b.watts)) else {
            continue;
        };
        for (layer, x) in [(FLOW, -HALF), (RETURN, HALF)] {
            let c = Point2::new(r.at.x + x, r.at.y);
            d.push(layer, None, Shape::Circle(c, HALF * 0.8));
        }
        let kw = say::decimal(&p.language, format!("{:.1}", r.watts / 1000.0));
        let text = format!("{} {kw} kW", name(size(r.watts)));
        texts.push((r.at, Point2::new(1.0, 0.0), 0.0, text));
    }
    let h = TEXT * 0.7;
    let s = svg::text_size(h, n) * n;
    let mut field = Field::of(d);
    for (mid, way, long, text) in texts {
        let b = labels::text_box(Point2::default(), h, &text, n);
        let (w, t) = ((b.2 - b.0) / 2.0, (b.3 - b.1) / 2.0);
        let beside = HALF + w * way.y.abs() + t * way.x.abs() + 0.4 * s;
        let mut at = Vec::new();
        for share in [0.0, 0.2, -0.2, 0.4, -0.4] {
            for (side, more) in [
                (1.0, 0.0),
                (-1.0, 0.1),
                (1.0, 1.2),
                (-1.0, 1.3),
                (1.0, 2.4),
                (-1.0, 2.5),
            ] {
                let off = side * (beside + f64::floor(more) * 1.4 * s);
                let u = share * long;
                let c = Point2::new(
                    mid.x + way.x * u - way.y * off,
                    mid.y + way.y * u + way.x * off,
                );
                at.push((c, f64::abs(share) + more * 2.0));
            }
        }
        let places: Vec<_> = at
            .iter()
            .map(|(c, own)| (vec![labels::text_box(*c, h, &text, n)], *own))
            .collect();
        let c = at[field.take(&places, 0.0)].0;
        d.push(FLOW, None, Shape::Text(c, h, text));
    }
}
