// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of fire: walls and doors in the colour of the minutes they hold, red where that is less than
//! asked, and the compartment of each room under its name.

use crate::labels::{self, Rect};
use crate::{Drawing, Shape, TEXT, fitters, len, say, sub, svg};
use bimowl_core::model::{ElementData, Fire, Kind, Mm, Point2, Project, Track};
use bimowl_fire::Compartment;
use bimowl_geom::Geometry;
use std::collections::BTreeMap;

/// Up to 45, 60, 90 and from 120 minutes on; what holds too little.
pub(crate) const LAYERS: [&str; 5] = [
    "A-FIRE-0030",
    "A-FIRE-0060",
    "A-FIRE-0090",
    "A-FIRE-0120",
    "A-FIRE-WEAK",
];
/// Compartments told under the plan.
const TOLD: usize = 6;

fn layer(f: &Fire) -> &'static str {
    LAYERS[match f.minutes {
        0..60 => 0,
        60..90 => 1,
        90..120 => 2,
        _ => 3,
    }]
}

pub(crate) struct Sheet {
    all: Vec<Compartment>,
    /// Walls, doors and windows that hold less than asked.
    weak: Vec<usize>,
}

/// `None` where no type says a word of fire, or no rule asks for one.
pub(crate) fn sheet(p: &Project, g: &Geometry) -> Option<Sheet> {
    if p.types.fire.is_empty() && p.fires.is_empty() {
        return None;
    }
    let t = bimowl_qto::takeoff(p, g);
    Some(Sheet {
        all: bimowl_fire::compartments(p, g, &t, &bimowl_fire::asked(p)),
        weak: bimowl_fire::weak(p, g, &t),
    })
}

/// What stands under the name of a room: `C2 64.8 m2`, the area of its compartment.
pub(crate) fn tags(p: &Project, s: &Sheet) -> BTreeMap<usize, String> {
    let one = |(k, c): (usize, &Compartment)| {
        let m2 = say::decimal(&p.language, format!("{:.1}", c.area));
        let m2 = say::say(&p.language, "{0} m2", &[&m2]);
        let word = format!("C{} {m2}", k + 1);
        c.rooms
            .iter()
            .map(move |r| (*r, word.clone()))
            .collect::<Vec<_>>()
    };
    s.all.iter().enumerate().flat_map(one).collect()
}

/// Lines of a wall between two places on it.
fn strip(line: &Track, from: Mm, to: Mm) -> Vec<Point2> {
    let n = match line.points().len() {
        0..=2 => 1,
        _ => ((to - from) / 250.0).ceil().max(1.0) as usize,
    };
    let at = |k: usize| line.at(from + (to - from) * k as f64 / n as f64, 0.0).0;
    (0..=n).map(at).collect()
}

pub(crate) fn draw(p: &Project, s: &Sheet, level: &str, n: f64, d: &mut Drawing) {
    let said = |kind: Kind, ty: &str| p.types.fire.get(&(kind, ty.to_string()));
    let edge = |x: &crate::Prim| match &x.shape {
        Shape::Polygon(v) if x.layer == "S-COLS" => v
            .iter()
            .map(|q| Rect(q.x, q.y, q.x, q.y))
            .reduce(|a, b| Rect(a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))),
        _ => None,
    };
    let mut taken: Vec<Rect> = d.prims.iter().filter_map(edge).collect();
    for (i, e) in p.numbered_on(level) {
        let ElementData::Wall(w) = &e.data else {
            continue;
        };
        let Some(line) = p.wall_track(&w.path) else {
            continue;
        };
        // doors and windows of the wall, along it
        let mut own: Vec<(Mm, Mm, usize, Option<&Fire>)> = (p.numbered_on(level))
            .filter_map(|(k, x)| match &x.data {
                ElementData::Door(o) if o.wall == e.name => {
                    let wide = p.types.door.get(&o.door_type)?.width;
                    Some((o.at, o.at + wide, k, said(Kind::Door, &o.door_type)))
                }
                ElementData::Window(o) if o.wall == e.name && o.lies.is_none() => {
                    let wide = p.types.window.get(&o.window_type)?.width;
                    Some((o.at, o.at + wide, k, said(Kind::Window, &o.window_type)))
                }
                _ => None,
            })
            .collect();
        own.sort_by(|a, b| a.0.total_cmp(&b.0));
        let wall = said(Kind::Wall, &w.wall_type);
        let mut parts: Vec<(Mm, Mm, usize, Option<&Fire>)> = Vec::new();
        let mut last = 0.0;
        for x in own {
            parts.push((last, x.0, i, wall));
            last = x.1;
            parts.push(x);
        }
        parts.push((last, line.length(), i, wall));
        for (from, to, of, fire) in parts.into_iter().filter(|x| x.1 - x.0 > 1.0) {
            let on = match fire {
                _ if s.weak.contains(&of) => LAYERS[4],
                Some(f) => layer(f),
                None => continue,
            };
            let id = p.elements[of].id().to_string();
            let way = strip(&line, from, to);
            for x in way.windows(2) {
                d.push(on, Some(&id), Shape::Line(x[0], x[1]));
            }
            // the class beside it, clear of the wall and of columns
            let word = fire.map_or("—".to_string(), Fire::to_string);
            let size = labels::text_box(Point2::default(), 0.7 * TEXT, &word, n);
            let (wide, high) = (size.2 - size.0, size.3 - size.1);
            let door = of != i;
            if !door && len(sub(way[way.len() - 1], way[0])) < wide {
                continue;
            }
            let half = p.types.wall.get(&w.wall_type).map_or(0.0, |t| t.thickness) / 2.0;
            let place = |(part, by): (f64, f64)| {
                let (mid, d) = line.at(from + (to - from) * part, 0.0);
                let off = half + 0.8 * n + (d.y.abs() * wide + d.x.abs() * high) / 2.0;
                let at = Point2::new(mid.x - d.y * off * by, mid.y + d.x * off * by);
                (at, labels::text_box(at, 0.7 * TEXT, &word, n).grow(0.2 * n))
            };
            let parts: &[f64] = if door {
                &[0.5]
            } else {
                &[0.5, 0.35, 0.65, 0.2, 0.8]
            };
            let mut places = parts
                .iter()
                .flat_map(|x| [(*x, 1.0), (*x, -1.0)])
                .map(place);
            if let Some((at, b)) = places.find(|(_, b)| !taken.iter().any(|t| t.meets(b))) {
                taken.push(b);
                d.push(on, Some(&id), Shape::Text(at, 0.7 * TEXT, word));
            }
        }
    }
    let (left, y) = crate::foot(d);
    let mut rows = Vec::new();
    let here = |c: &&(usize, &Compartment)| c.1.levels.iter().any(|l| l == level);
    let all: Vec<(usize, &Compartment)> = s.all.iter().enumerate().collect();
    let some: Vec<String> = (all.iter().filter(here).take(TOLD))
        .map(|(k, c)| {
            let m2 = say::decimal(&p.language, format!("{:.1}", c.area));
            let m2 = say::say(&p.language, "{0} m2", &[&m2]);
            let over = match (c.levels.first(), c.levels.last()) {
                (Some(a), Some(b)) if a != b => format!(" {a}..{b}"),
                _ => String::new(),
            };
            format!("C{} {m2}{over}", k + 1)
        })
        .collect();
    let more = all.iter().filter(here).count() - some.len();
    let more = if more > 0 {
        format!(", … +{more}")
    } else {
        String::new()
    };
    rows.push(some.join(", ") + &more);
    rows.push(
        say::word(
            &p.language,
            "C: rooms that burn together; minutes of walls and doors as their types say, red: less than asked",
        )
        .to_string(),
    );
    for (k, word) in rows.into_iter().enumerate() {
        let wide = fitters::width(&word) * svg::text_size(0.8 * TEXT, n) * n;
        let at = Point2::new(left + wide / 2.0, y - (5.0 + 4.0 * k as f64) * n);
        d.push("A-ANNO", None, Shape::Text(at, 0.8 * TEXT, word));
    }
}
