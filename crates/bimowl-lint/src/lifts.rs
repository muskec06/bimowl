// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! W0549: a lift that cannot work: too large for its shaft, or without a door on a level with rooms.

use crate::limits::{Found, Warn, ring};
use bimowl_core::math::Exact;
use bimowl_core::model::{Element, ElementData, Kind, Lift, Mm, Point2, Project};
use bimowl_geom::Geometry;

/// What a car needs of the shaft beside and before it, together with what is behind it: rails,
/// counterweight, doors. bimowl's own value; the sheet of the maker rules.
const BESIDE: Mm = 400.0;
const DEEPER: Mm = 350.0;
/// Free space before a door is not looked for beyond this.
const FAR: Mm = 5000.0;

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
            let same = |o: &&Element| matches!(&o.data, ElementData::Lift(y) if y.shaft == x.shaft);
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
        let mut none = shaft
            .levels
            .iter()
            .filter(|l| !stops.contains(&l.as_str()) && !x.passes.contains(l));
        if let Some(l) = none.find(|l| rooms(l)) {
            let msg = format!("{} has no door on {l}: no wall stands before it", e.id());
            let hint = "a wall along the side of the shaft that `doors` names, or other levels";
            warn(i, "W0549", msg, hint);
        }
    }
}

/// Cars against `rule lift`: `for half` asks it of half of the lifts only, of one at least, `for one` of one.
pub(crate) fn cars(p: &Project, g: &Geometry, found: &mut Found) {
    let mut all: Vec<(usize, &Lift)> = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        if let ElementData::Lift(x) = &e.data {
            all.push((i, x));
        }
    }
    let asks = |measure: &str, word: &str| {
        let mut all = p.rules.iter();
        all.any(|r| {
            let named = match word {
                "" => !r.types.iter().any(|t| t == "half" || t == "one"),
                w => r.types.iter().any(|t| t == w),
            };
            r.kind == Kind::Lift && r.measure == measure && named
        })
    };
    if asks("count", "") {
        // told at the stair one has to take instead
        let stair = |e: &Element| e.kind() == Kind::Stair;
        let i = p.elements.iter().position(stair).unwrap_or(0);
        let i = all.first().map_or(i, |x| x.0);
        let who = format!("the building, {} storeys,", p.storeys());
        let of = (Kind::Lift, "count", "");
        found.look(p, i, of, ("lifts", all.len() as f64), &who);
    }
    for (measure, what) in [
        ("width", "narrow side of the car"),
        ("area", "area of the car"),
        ("door", "door"),
        ("landing", "free before the door"),
    ] {
        let words = ["", "half", "one"].map(|w| (w, asks(measure, w)));
        if words.iter().all(|w| !w.1) {
            continue;
        }
        let of = |(i, x): (usize, &Lift)| {
            let t = p.types.lift.get(&x.lift_type)?;
            Some(match measure {
                "width" => t.width.min(t.depth),
                "area" => t.width * t.depth / 1e6,
                "landing" => before(p, g, &p.elements[i].name, x)?,
                _ => {
                    let d = p.types.door.get(&t.door)?;
                    d.width - 2.0 * d.frame.width
                }
            })
        };
        let mut seen: Vec<(f64, usize, &str)> = (all.iter())
            .filter_map(|(i, x)| Some((of((*i, *x))?, *i, x.lift_type.as_str())))
            .collect();
        // the largest first
        seen.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (word, _) in words.into_iter().filter(|w| w.1) {
            let n = match word {
                "" => seen.len(),
                "half" => (seen.len() / 2).max(1),
                _ => 1,
            };
            for (v, i, ty) in seen.iter().take(n) {
                let word = if word.is_empty() { ty } else { word };
                let of = (Kind::Lift, measure, word);
                found.look(p, *i, of, (what, *v), &p.elements[*i].id().to_string());
            }
        }
    }
}

/// How deep the floor is free before the doors of a car, up to the next wall or column, on the level
/// where it is least; no more than [`FAR`].
fn before(p: &Project, g: &Geometry, name: &str, x: &Lift) -> Option<Mm> {
    let car: Vec<Point2> = (x.car.iter()).filter_map(|a| p.grid.resolve(a)).collect();
    let [a, b, c, ..] = car[..] else { return None };
    let deep = (b.x - c.x).hypotenuse(b.y - c.y).max(1e-9);
    let n = Point2::new((b.x - c.x) / deep, (b.y - c.y) / deep);
    let wide = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
    let u = Point2::new((b.x - a.x) / wide, (b.y - a.y) / wide);
    let out = |q: Point2| (q.x - a.x) * n.x + (q.y - a.y) * n.y;
    let mut least = None;
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Door(d) = &e.data else {
            continue;
        };
        if e.name != name || p.shaft(x).is_none_or(|s| !s.levels.contains(&e.level)) {
            continue;
        }
        let (Some(door), Some(l)) = (g.items[i].solids.first(), p.level(&e.level)) else {
            continue;
        };
        let door = ring(door);
        let face = door.iter().map(|q| out(*q)).fold(Mm::MIN, Mm::max);
        let mid = door.iter().map(|q| (q.x - a.x) * u.x + (q.y - a.y) * u.y);
        let mid = mid.sum::<Mm>() / door.len() as Mm;
        let half = p.types.door.get(&d.door_type).map_or(450.0, |t| t.width) / 2.0 - 50.0;
        let mut free = FAR;
        for (o, it) in p.elements.iter().zip(&g.items) {
            if o.level != e.level || !matches!(o.kind(), Kind::Wall | Kind::Column) {
                continue;
            }
            let here = (it.solids.iter()).filter(|s| s.z0 < l.elevation + 2000.0);
            for s in here.filter(|s| s.z1 > l.elevation + 100.0) {
                let r = ring(s);
                for k in -4..=4 {
                    let v = mid + half * f64::from(k) / 4.0;
                    let from = Point2::new(
                        a.x + u.x * v + n.x * (face + 1.0),
                        a.y + u.y * v + n.y * (face + 1.0),
                    );
                    if let Some(t) = hit(from, n, &r) {
                        free = free.min(t + 1.0);
                    }
                }
            }
        }
        least = Some(least.map_or(free, |m: Mm| m.min(free)));
    }
    least
}

/// How far from `q` along `n` the outline is first met.
fn hit(q: Point2, n: Point2, ring: &[Point2]) -> Option<Mm> {
    let mut best: Option<Mm> = None;
    for (i, a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let det = n.y * dx - n.x * dy;
        if det.abs() < 1e-9 {
            continue;
        }
        let (rx, ry) = (a.x - q.x, a.y - q.y);
        let t = (ry * dx - rx * dy) / det;
        let s = (n.x * ry - n.y * rx) / det;
        if t >= 0.0 && (0.0..=1.0).contains(&s) {
            best = Some(best.map_or(t, |m| m.min(t)));
        }
    }
    best
}
