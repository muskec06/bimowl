// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of sound: walls and doors in the colour of the dB their types keep out, red where a rule asks
//! more, and under the name of each room what it hears of its neighbours and of steps.

use crate::fire::{Mark, marks, place};
use crate::{Drawing, Shape, TEXT, fitters, say, svg};
use bimowl_core::model::{Kind, Point2, Project, Sound};
use bimowl_geom::Geometry;
use std::collections::BTreeMap;

/// Under 40, 50 and 55 dB, and from 55 on; what keeps out too little.
pub(crate) const LAYERS: [&str; 5] = [
    "A-SOUN-0030",
    "A-SOUN-0040",
    "A-SOUN-0050",
    "A-SOUN-0055",
    "A-SOUN-WEAK",
];

fn layer(s: &Sound) -> &'static str {
    LAYERS[match s.rw {
        ..40 => 0,
        40..50 => 1,
        50..55 => 2,
        _ => 3,
    }]
}

pub(crate) struct Sheet {
    weak: Vec<usize>,
    pub tags: BTreeMap<usize, String>,
}

pub(crate) fn sheet(p: &Project, g: &Geometry) -> Sheet {
    let heard = bimowl_sound::by_room(p, g);
    let word = |(air, steps): (Option<f64>, Option<f64>)| {
        let air = air.map(|v| format!("D {v:.0}"));
        let steps = steps.map(|v| format!("L {v:.0}"));
        [air, steps]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ")
    };
    Sheet {
        weak: heard.weak,
        tags: (heard.rooms.into_iter())
            .map(|(r, v)| (r, word(v)))
            .collect(),
    }
}

/// The lines; their words come when the rooms have their names ([`words`]).
pub(crate) fn draw(p: &Project, s: &Sheet, level: &str, d: &mut Drawing) -> Vec<Mark> {
    let said = |kind: Kind, ty: &str| {
        let s = p.types.sound.get(&(kind, ty.to_string()))?;
        Some((layer(s), format!("Rw {}", s.rw)))
    };
    marks(p, level, (&s.weak, LAYERS[4]), said, d)
}

/// The dB of each part beside it, and what the signs mean under the plan.
pub(crate) fn words(p: &Project, marks: Vec<Mark>, n: f64, d: &mut Drawing) {
    place(marks, n, d);
    let (left, y) = crate::foot(d);
    let rows = [
        "Rw: dB of walls and doors as their types say; red: less than asked, or most goes through here",
        "D: how much quieter it is to the loudest neighbour, DnT,w; L: steps from above, L'nT,w, less is better; first estimates",
    ];
    for (k, row) in rows.into_iter().enumerate() {
        let word = say::word(&p.language, row).to_string();
        let wide = fitters::width(&word) * svg::text_size(0.8 * TEXT, n) * n;
        let at = Point2::new(left + wide / 2.0, y - (5.0 + 4.0 * k as f64) * n);
        d.push("A-ANNO", None, Shape::Text(at, 0.8 * TEXT, word));
    }
}
