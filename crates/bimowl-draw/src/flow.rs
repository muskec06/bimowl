// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of ways out: from the farthest place of each room to the nearest exit with its length, and
//! at the exits their width and how many take them.

use crate::labels::{self, Rect};
use crate::{Drawing, Shape, TEXT, fitters, len, say, sub, svg};
use bimowl_core::model::{Point2, Project};
use bimowl_lint::flow::Floor;
use std::collections::BTreeMap;

/// The ways, and the exits.
pub(crate) const LAYERS: [&str; 2] = ["A-EGRS-WAYS", "A-EGRS-EXIT"];

/// What stands under the name of a room: `12 P`.
pub(crate) fn tags(f: &Floor) -> BTreeMap<usize, String> {
    let all = f.paths.iter();
    all.filter_map(|w| Some((w.room, format!("{:.0} P", w.persons?.ceil()))))
        .collect()
}

pub(crate) fn draw(p: &Project, f: &Floor, n: f64, d: &mut Drawing) {
    let mut taken: Vec<Rect> = Vec::new();
    let mut tell = |d: &mut Drawing, layer, id: &str, at: Point2, text: String| {
        for by in [0.0, 1.6, -1.6, 3.2, -3.2, 4.8] {
            let at = Point2::new(at.x, at.y + by * n);
            let b = labels::text_box(at, 0.75 * TEXT, &text, n).grow(0.2 * n);
            if !taken.iter().any(|t| t.meets(&b)) {
                taken.push(b);
                d.push(layer, Some(id), Shape::Text(at, 0.75 * TEXT, text));
                return;
            }
        }
    };
    for (k, o) in f.outs.iter().enumerate() {
        let id = p.elements[o.element].id().to_string();
        d.push(LAYERS[1], Some(&id), Shape::Circle(o.at, 1.6 * n));
        let mut text = format!("{:.0} mm", o.width);
        if f.persons > 0.0 {
            text += &format!(", {:.0} P", o.takes);
        }
        if let Some(c) = o.carries {
            text += &format!(" (max {c:.0})");
        }
        if let Some(c) = f.without.get(k).filter(|_| f.persons > 0.0) {
            text += &format!(" / {c:.0} P");
        }
        let at = Point2::new(o.at.x, o.at.y + 3.4 * n);
        tell(d, LAYERS[1], &id, at, text);
    }
    for w in &f.paths {
        let id = p.elements[w.room].id().to_string();
        for x in w.points.windows(2) {
            d.push(LAYERS[0], Some(&id), Shape::Line(x[0], x[1]));
        }
        // a dot where it begins, an arrow where it ends
        d.push(LAYERS[0], Some(&id), Shape::Circle(w.points[0], 0.5 * n));
        if let [.., a, b] = w.points[..] {
            let l = len(sub(b, a)).max(1e-9);
            let u = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
            for side in [1.0, -1.0] {
                let q = Point2::new(
                    b.x - (u.x * 1.6 - u.y * 0.7 * side) * n,
                    b.y - (u.y * 1.6 + u.x * 0.7 * side) * n,
                );
                d.push(LAYERS[0], Some(&id), Shape::Line(b, q));
            }
        }
        let text = say::decimal(&p.language, format!("{:.1} m", w.far / 1e3));
        let at = Point2::new(w.points[0].x, w.points[0].y - 1.8 * n);
        tell(d, LAYERS[0], &id, at, text);
    }
    let (left, y) = crate::foot(d);
    let mut rows = vec![
        say::word(
            &p.language,
            "from the farthest place of each room to the nearest exit; P: persons, at an exit those who take it / the most another takes when it is lost",
        )
        .to_string(),
    ];
    if let Some((far, _, _)) = f.dead {
        let far = say::decimal(&p.language, format!("{:.1}", far / 1e3));
        rows.push(say::say(
            &p.language,
            "dead end of a corridor: {0} m",
            &[&far],
        ));
    }
    for (k, word) in rows.into_iter().enumerate() {
        let wide = fitters::width(&word) * svg::text_size(0.8 * TEXT, n) * n;
        let at = Point2::new(left + wide / 2.0, y - (5.0 + 4.0 * k as f64) * n);
        d.push("A-ANNO", None, Shape::Text(at, 0.8 * TEXT, word));
    }
}
