// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Punching of a floor that lies on a column without a beam: what the floor hands to the column,
//! over the depth along a line around the column at twice the depth (EN 1992-1-1 6.4.2). The line
//! ends at the edge of the floor and at a hole; more for a column at an edge or a corner (6.4.3).
//! Unfactored loads; the load inside the line counts too. A rule of thumb, no design (D-009).

use crate::presize::Checked;
use crate::{Body, Path, TOUCH, TakeDown, body, upon};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::{Geometry, Profile};
use std::collections::BTreeMap;

/// Cover and half of the bars: the depth that counts is this much less than the slab (mm).
const COVER: Mm = 40.0;
/// Points of the line per quarter circle and per side.
const POINTS: usize = 8;

pub(crate) struct Punched {
    /// Of the floors on the column the one that gives it most.
    pub slab: usize,
    pub column: usize,
    /// In kN.
    pub load: f64,
    /// In N/mm².
    pub stress: f64,
}

/// Points of the line around a column with the length each stands for.
fn line(b: &Body, by: Mm) -> Vec<(Point2, Mm)> {
    let ring = match b.plan.as_slice() {
        [Profile::Circle { center, radius }] => {
            let n = 4 * POINTS;
            let each = 2.0 * std::f64::consts::PI * (radius + by) / n as f64;
            let at = |k: usize| {
                let turn = (k as f64 + 0.5) / n as f64 * 2.0 * std::f64::consts::PI;
                let (s, c) = turn.sine_cosine();
                let r = radius + by;
                (Point2::new(center.x + r * c, center.y + r * s), each)
            };
            return (0..n).map(at).collect();
        }
        [Profile::Polygon { outer, .. }] => outer,
        _ => return Vec::new(),
    };
    let mut out = Vec::new();
    let n = ring.len();
    // outward of a side, for an outline counter-clockwise
    let way = |i: usize| {
        let (a, b) = (ring[i % n], ring[(i + 1) % n]);
        let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
        (Point2::new((b.y - a.y) / l, (a.x - b.x) / l), l)
    };
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let (o, l) = way(i);
        for k in 0..POINTS {
            let t = (k as f64 + 0.5) / POINTS as f64;
            let q = Point2::new(
                a.x + (b.x - a.x) * t + o.x * by,
                a.y + (b.y - a.y) * t + o.y * by,
            );
            out.push((q, l / POINTS as f64));
        }
        // round the corner to the next side
        let next = way(i + 1).0;
        let turn = (o.x * next.y - o.y * next.x).arctangent2(o.x * next.x + o.y * next.y);
        if turn <= 0.0 {
            continue;
        }
        for k in 0..POINTS {
            let (s, c) = (turn * (k as f64 + 0.5) / POINTS as f64).sine_cosine();
            let to = Point2::new(o.x * c - o.y * s, o.x * s + o.y * c);
            let q = Point2::new(b.x + to.x * by, b.y + to.y * by);
            out.push((q, turn * by / POINTS as f64));
        }
    }
    out
}

fn stress(load: f64, whole: Mm, share: f64, depth: Mm) -> f64 {
    let more = match share {
        _ if share > 0.9 => 1.15,
        _ if share > 0.5 => 1.4,
        _ => 1.5,
    };
    more * load * 1000.0 / (whole * share * depth).max(1.0)
}

/// Every column that carries a floor straight, by level and column.
pub(crate) fn all(p: &Project, g: &Geometry, path: &Path, down: &TakeDown) -> Vec<Punched> {
    let core = |i: usize| match &p.elements[i].data {
        ElementData::Slab(s) => p.types.slab.get(&s.slab_type).map_or(0.0, |t| t.core()),
        _ => 0.0,
    };
    let mut loads: BTreeMap<(&str, usize), Vec<(usize, f64)>> = BTreeMap::new();
    for x in &down.given {
        let e = &p.elements[x.element];
        let flat = e.kind() == Kind::Slab && g.items[x.element].pitched.is_none();
        let to = x.to.filter(|i| p.elements[*i].kind() == Kind::Column);
        if let (true, Some(to)) = (flat, to) {
            let all = loads.entry((e.level.as_str(), to)).or_default();
            all.push((x.element, x.load.sum()));
        }
    }
    if loads.is_empty() {
        return Vec::new();
    }
    let of = |i: usize| body(i, &g.items[i]);
    let beams: Vec<Body> = path.beams.iter().filter_map(|x| of(x.0)).collect();
    let mut out = Vec::new();
    for ((level, column), on) in loads {
        let Some(&(slab, _)) = on
            .iter()
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        else {
            continue;
        };
        let (Some(post), Some(me)) = (of(column), of(slab)) else {
            continue;
        };
        let depth = core(slab) - COVER;
        // a beam at the head of the column takes the floor
        let beam = |b: &&Body| {
            b.z0 < me.z0 - TOUCH
                && b.z1 >= me.z0 - TOUCH
                && b.z0 < post.z1 + TOUCH
                && b.meets(&post)
        };
        let beside = (post.z1 - me.z0).abs() <= core(slab) + TOUCH;
        if depth < COVER || !beside || beams.iter().any(|b| beam(&b)) {
            continue;
        }
        let floors: Vec<Body> = (p.elements.iter().enumerate())
            .filter(|(_, e)| e.kind() == Kind::Slab && e.level == level)
            .filter_map(|(i, _)| of(i))
            .filter(|b| (b.z1 - me.z1).abs() < COVER)
            .collect();
        let around = line(&post, 2.0 * depth);
        let whole: Mm = around.iter().map(|x| x.1).sum();
        let held = around
            .iter()
            .filter(|x| floors.iter().any(|f| upon(f, x.0, TOUCH)));
        let share = held.map(|x| x.1).sum::<f64>() / whole.max(1.0);
        if share < 0.1 {
            continue;
        }
        let load = on.iter().map(|x| x.1).sum();
        out.push(Punched {
            slab,
            column,
            load,
            stress: stress(load, whole, share, depth),
        });
    }
    out
}

/// The thickness that keeps `limit`: the line grows with the depth.
pub(crate) fn thick(p: &Project, c: &Checked, now: Mm, limit: f64) -> Mm {
    let around = c.by.and_then(|i| match &p.elements[i].data {
        ElementData::Column(x) => p.types.column.get(&x.column_type).map(|t| t.section),
        _ => None,
    });
    let around = match around {
        Some(bimowl_core::model::Section::Rect { width, depth }) => 2.0 * (width + depth),
        Some(bimowl_core::model::Section::Circle { diameter }) => std::f64::consts::PI * diameter,
        None => 0.0,
    };
    let of = |d: Mm| (around + 4.0 * std::f64::consts::PI * d) * d;
    let need = of(now - COVER) * c.value / limit;
    let k = 4.0 * std::f64::consts::PI;
    let d = ((around * around + 4.0 * k * need).sqrt() - around) / (2.0 * k);
    d + COVER
}
