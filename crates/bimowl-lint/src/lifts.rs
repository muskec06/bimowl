// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! W0549: a lift that cannot work: too large for its shaft, or without a door on a level with rooms.

use crate::limits::{Found, Warn};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Lift, Mm, Point2, Project};

/// What a car needs of the shaft beside and before it, together with what is behind it: rails,
/// counterweight, doors. bimowl's own value; the sheet of the maker rules.
const BESIDE: Mm = 400.0;
const DEEPER: Mm = 350.0;

pub(crate) fn lifts(p: &Project, warn: &mut Warn) {
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Lift(x) = &e.data else {
            continue;
        };
        let (Some(shaft), Some(t)) = (p.shaft(x), p.types.lift.get(&x.lift_type)) else {
            continue;
        };
        let car: Vec<Point2> = (x.car.iter()).filter_map(|a| p.grid.resolve(a)).collect();
        let ring = shaft.outline(p);
        if let ([a, b, ..], true) = (&car[..], ring.len() == 4) {
            let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
            let u = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
            let long = |d: Point2| {
                let each = ring.iter().map(|q| q.x * d.x + q.y * d.y);
                let ends = each.fold((Mm::MAX, Mm::MIN), |(a, b), v| (a.min(v), b.max(v)));
                ends.1 - ends.0
            };
            let same = |o: &&bimowl_core::model::Element| matches!(&o.data, ElementData::Lift(y) if y.shaft == x.shaft);
            let n = p.elements.iter().filter(same).count().max(1) as f64;
            let has = (long(u) / n, long(Point2::new(-u.y, u.x)));
            let needs = (t.width + BESIDE, t.depth + DEEPER);
            if has.0 < needs.0 - 1.0 || has.1 < needs.1 - 1.0 {
                let msg = format!(
                    "{} needs about {:.0}x{:.0} in the shaft, it has {:.0}x{:.0}",
                    e.id(),
                    needs.0,
                    needs.1,
                    has.0,
                    has.1
                );
                let hint =
                    "a larger shaft, fewer cars or a smaller type; width first, along the doors";
                warn(i, "W0549", msg, hint);
            }
        }
        let stops = p.stops(&e.name, x);
        let rooms = |l: &str| p.elements_on(l).any(|e| e.kind() == Kind::Space);
        let mut none = shaft.levels.iter().filter(|l| !stops.contains(&l.as_str()));
        if let Some(l) = none.find(|l| rooms(l)) {
            let msg = format!("{} has no door on {l}: no wall stands before it", e.id());
            let hint = "a wall along the side of the shaft that `doors` names, or other levels";
            warn(i, "W0549", msg, hint);
        }
    }
}

/// Cars against `rule lift`: `for half` asks it of half of the lifts only, of one at least.
pub(crate) fn cars(p: &Project, found: &mut Found) {
    let mut all: Vec<(usize, &Lift)> = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        if let ElementData::Lift(x) = &e.data {
            all.push((i, x));
        }
    }
    for (measure, what) in [
        ("width", "narrow side of the car"),
        ("area", "area of the car"),
        ("door", "door"),
    ] {
        let of = |x: &Lift| {
            let t = p.types.lift.get(&x.lift_type)?;
            Some(match measure {
                "width" => t.width.min(t.depth),
                "area" => t.width * t.depth / 1e6,
                _ => {
                    let d = p.types.door.get(&t.door)?;
                    d.width - 2.0 * d.frame.width
                }
            })
        };
        let mut seen: Vec<(f64, usize, &str)> = (all.iter())
            .filter_map(|(i, x)| Some((of(x)?, *i, x.lift_type.as_str())))
            .collect();
        // the largest first
        seen.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let half = (seen.len() / 2).max(1);
        for (k, (v, i, ty)) in seen.into_iter().enumerate() {
            let one = p.rules.iter().any(|r| {
                r.kind == Kind::Lift && r.measure == measure && r.one && r.types.is_empty()
            });
            if one && k >= half {
                continue;
            }
            let of = (Kind::Lift, measure, ty);
            found.look(p, i, of, (what, v), &p.elements[i].id().to_string());
        }
    }
}
