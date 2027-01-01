// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pipes of the radiators on the sheet of services: flow in one line, return dashed beside it. Cold and
//! hot water in a line each, waste under the slab in a thicker one.

use crate::{Drawing, Field, Shape, TEXT, labels, say, svg};
use bimowl_air::Sort;
use bimowl_core::math::Exact;
use bimowl_core::model::{Mm, Point2, Project};
use bimowl_geom::Geometry;
use bimowl_pipes::{HALF, Leg, Medium, Net, OnLevel};

pub(crate) const FLOW: &str = "M-HOTW-SUPP";
pub(crate) const RETURN: &str = "M-HOTW-RETN";
pub(crate) const COLD: &str = "P-DOMW-COLD";
pub(crate) const HOT: &str = "P-DOMW-HOTW";
pub(crate) const WASTE: &str = "P-SANR-PIPE";
pub(crate) const EXTRACT: &str = "M-HVAC-EXHS";
pub(crate) const SUPPLY: &str = "M-HVAC-SPLY";
pub(crate) const BACK: &str = "M-HVAC-RETN";

/// The layer of a duct.
pub(crate) fn air(sort: Sort) -> &'static str {
    match sort {
        Sort::Extract => EXTRACT,
        Sort::Supply => SUPPLY,
        Sort::Back => BACK,
    }
}

fn all(p: &Project, g: &Geometry, level: &str) -> Vec<Net> {
    let mut all = bimowl_pipes::nets(p, g);
    all.extend(bimowl_pipes::water_on(p, g, Some(level)));
    all
}

pub(crate) fn layer(m: Medium) -> &'static str {
    match m {
        Medium::Heating => FLOW,
        Medium::Cold => COLD,
        Medium::Hot => HOT,
        Medium::Waste | Medium::Stack => WASTE,
    }
}

fn way(l: &Leg) -> Point2 {
    let long = l.length().max(1.0);
    Point2::new((l.b.x - l.a.x) / long, (l.b.y - l.a.y) / long)
}

fn on<'a>(all: &'a [Net], level: &str) -> Vec<(&'a Net, &'a OnLevel)> {
    let of = |n: &'a Net| n.levels.iter().map(move |l| (n, l));
    all.iter()
        .flat_map(of)
        .filter(|(_, l)| l.level == level)
        .collect()
}

pub(crate) fn has(p: &Project, g: &Geometry, level: &str) -> bool {
    !on(&all(p, g, level), level).is_empty()
        || bimowl_air::parts(p, g).iter().any(|x| x.level == level)
}

/// The middle of a line, its way, how long it is, what is said of it, and on which layer.
pub(crate) type Told = (Point2, Point2, Mm, String, &'static str);

/// Ducts with both their sides, a square where they take air from a room or bring it there, and what goes up
/// in the shaft.
fn extract(p: &Project, g: &Geometry, level: &str, d: &mut Drawing, texts: &mut Vec<Told>) {
    let w = bimowl_air::ways(p, g);
    let parts = bimowl_air::parts_of(p, g, &w);
    for x in parts.iter().filter(|x| x.level == level) {
        let (r, id) = (x.diameter / 2.0, x.id.as_str());
        let size = format!("D{:.0}", x.diameter);
        let on = air(x.sort);
        if x.up {
            let at = x.lines[0][0].0;
            d.push(on, Some(id), Shape::Circle(at, r));
            let text = format!("{size} {:.0} m3/h", x.flow);
            texts.push((at, Point2::new(1.0, 0.0), 0.0, text, on));
            continue;
        }
        let mut longest: Option<(Point2, Point2, Mm)> = None;
        for [(a, _), (b, _)] in &x.lines {
            let long = (a.x - b.x).abs() + (a.y - b.y).abs();
            if long < 1.0 {
                continue;
            }
            let way = Point2::new((b.x - a.x) / long, (b.y - a.y) / long);
            for s in [r, -r] {
                let at = |q: &Point2| Point2::new(q.x - way.y * s, q.y + way.x * s);
                d.push(on, Some(id), Shape::Line(at(a), at(b)));
            }
            if longest.is_none_or(|l| l.2 < long) {
                let mid = Point2::new(f64::midpoint(a.x, b.x), f64::midpoint(a.y, b.y));
                longest = Some((mid, way, long));
            }
        }
        if let Some((mid, way, long)) = longest.filter(|l| l.2 > 600.0) {
            texts.push((mid, way, long, size, on));
        }
    }
    // the grille each begins at
    for f in w.floors.iter().filter(|f| f.level == level) {
        let on = air(f.sort);
        for end in f.ends() {
            let c = |x: Mm, y: Mm| Point2::new(end.x + x * GRILLE, end.y + y * GRILLE);
            let ring = [c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)];
            for i in 0..4 {
                d.push(on, None, Shape::Line(ring[i], ring[(i + 1) % 4]));
            }
            d.push(on, None, Shape::Line(ring[0], ring[2]));
            if f.sort == Sort::Supply {
                d.push(on, None, Shape::Line(ring[1], ring[3]));
            }
        }
    }
}

/// Half the side of a grille.
const GRILLE: Mm = 100.0;

/// Lines and risers; their sizes where they change, and what risers carry, are for [`tell`] once the rooms
/// have their names.
pub(crate) fn draw(p: &Project, g: &Geometry, level: &str, d: &mut Drawing) -> Vec<Told> {
    let all = all(p, g, level);
    let mut texts: Vec<Told> = Vec::new();
    for (net, on) in on(&all, level) {
        let id = net.source.piece().map(|i| p.elements[i].id().to_string());
        let id = id.as_deref();
        for b in &on.branches {
            if net.medium == Medium::Heating {
                for (layer, back) in [(FLOW, false), (RETURN, true)] {
                    for w in b.line(back).windows(2) {
                        d.push(layer, id, Shape::Line(w[0], w[1]));
                    }
                }
            } else {
                let line = b.middle();
                for w in line.windows(2) {
                    d.push(layer(net.medium), id, Shape::Line(w[0], w[1]));
                }
                // where it goes up to a tap
                if let Some(end) = line.last().filter(|_| b.up > 0.0) {
                    d.push(layer(net.medium), id, Shape::Circle(*end, HALF * 0.6));
                }
            }
            // the longest piece of each size of a branch tells it
            let mut told: Vec<(String, Leg)> = Vec::new();
            for l in &b.legs {
                let s = net.medium.name(l.size(net.medium));
                match told.iter_mut().find(|t| t.0 == s) {
                    Some(t) if t.1.length() < l.length() => t.1 = *l,
                    Some(_) => {}
                    None => told.push((s, *l)),
                }
            }
            for (s, l) in told.into_iter().filter(|t| t.1.length() > 600.0) {
                let mid = Point2::new((l.a.x + l.b.x) / 2.0, (l.a.y + l.b.y) / 2.0);
                texts.push((mid, way(&l), l.length(), s, layer(net.medium)));
            }
        }
    }
    // loops of warm floors, and the ways to them from their manifold
    let floors = bimowl_pipes::floors::floors(p, g);
    for (m, on) in floors.ways.iter().filter(|w| w.1.level == level) {
        let id = p.elements[*m].id().to_string();
        for b in &on.branches {
            for (layer, back) in [(FLOW, false), (RETURN, true)] {
                for w in b.line(back).windows(2) {
                    d.push(layer, Some(&id), Shape::Line(w[0], w[1]));
                }
            }
        }
    }
    for l in &floors.loops {
        let e = &p.elements[l.room];
        if e.level != level {
            continue;
        }
        let id = e.id().to_string();
        // the water cools on its way: the second half of a loop goes back
        let half = l.line.len() / 2;
        for (k, w) in l.line.windows(2).enumerate() {
            let layer = if k < half { FLOW } else { RETURN };
            d.push(layer, Some(&id), Shape::Line(w[0], w[1]));
        }
        let n = l.line.len() as f64;
        let mid = |f: fn(&Point2) -> Mm| l.line.iter().map(f).sum::<Mm>() / n;
        let mid = Point2::new(mid(|q| q.x), mid(|q| q.y));
        let text = format!("{:.0} m / {:.0}", l.metres(), l.every);
        texts.push((mid, Point2::new(1.0, 0.0), 0.0, text, FLOW));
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
        let both: &[(&str, Mm)] = match net.medium {
            Medium::Heating => &[(FLOW, -HALF), (RETURN, HALF)],
            Medium::Cold => &[(COLD, -3.0 * HALF)],
            Medium::Hot => &[(HOT, 3.0 * HALF)],
            Medium::Waste | Medium::Stack => &[(WASTE, 0.0)],
        };
        for (layer, x) in both {
            let c = Point2::new(r.at.x + x, r.at.y);
            // a stack is as wide as it is
            let wide = match net.medium {
                Medium::Stack => {
                    let all = net.medium.sizes();
                    all[r.size(net.medium).min(all.len() - 1)].0 / 2.0
                }
                _ => HALF * 0.8,
            };
            d.push(layer, None, Shape::Circle(c, wide));
        }
        let kw = say::decimal(&p.language, format!("{:.1}", r.watts / 1000.0));
        let size = net.medium.name(r.size(net.medium));
        let text = match net.medium {
            Medium::Heating => format!("{size} {kw} kW"),
            _ => size,
        };
        let (at, on) = (r.at, layer(net.medium));
        // the pipe that comes to it says the same already
        let near = |t: &Told| (t.0.x - at.x).hypotenuse(t.0.y - at.y) < 1500.0;
        if !texts.iter().any(|t| t.4 == on && t.3 == text && near(t)) {
            texts.push((at, Point2::new(1.0, 0.0), 0.0, text, on));
        }
    }
    extract(p, g, level, d, &mut texts);
    texts
}

/// A text by the middle of a line, its way and how long it is, on a layer: to one side of the line where
/// there is room.
pub(crate) fn tell(texts: Vec<Told>, n: f64, d: &mut Drawing) {
    let h = TEXT * 0.7;
    let s = svg::text_size(h, n) * n;
    let mut field = Field::of(d);
    field.told(d, n);
    field.rows(d);
    for (mid, way, long, text, on) in texts {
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
                (1.0, 3.6),
                (-1.0, 3.7),
                (1.0, 4.8),
                (-1.0, 4.9),
                (1.0, 6.0),
                (-1.0, 6.1),
            ] {
                // so far away only what says its own colour and load
                if long > 0.0 && more > 4.0 {
                    continue;
                }
                let off = side * (beside + f64::floor(more) * 1.4 * s);
                // one beside a riser may stand further to the side
                let u = share * if long > 0.0 { long } else { 5.0 * w };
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
        d.push(on, None, Shape::Text(c, h, text));
    }
}
