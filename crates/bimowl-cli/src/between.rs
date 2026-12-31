// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `qto --by between` and the sides `show` tells of an element.

use bimowl_core::model::{Kind, Project};
use bimowl_geom::Geometry;
use bimowl_sides::{Piece, Side, Sum};

/// Walls, slabs, doors and windows by what they lie between, a line for each pair:
/// `home | stairwell: wall W20 63.4 m2 (2), door D90 3.8 m2 (2)`.
pub fn lines(p: &Project, g: &Geometry, t: &bimowl_qto::Takeoff, json: bool) -> Vec<String> {
    let pieces = bimowl_sides::pieces(p, g, t);
    let sums = bimowl_sides::sums(p, g, t, &pieces, &bimowl_homes::homes(p, g));
    if json {
        let one = |s: &Sum| {
            let [a, b] = &s.between;
            format!(
                "{{\"between\":[\"{a}\",\"{b}\"],\"kind\":\"{}\",\"type\":\"{}\",\"elements\":{},\"area\":{:.3}}}",
                s.kind.as_str(),
                s.type_name,
                s.elements,
                s.area
            )
        };
        return sums.iter().map(one).collect();
    }
    // walls of a pair with their doors and windows, floors apart
    let mut all: Vec<(String, Vec<String>)> = Vec::new();
    for s in &sums {
        let [a, b] = &s.between;
        let head = match s.kind {
            Kind::Slab => format!("{b} over {a}"),
            _ => format!("{a} | {b}"),
        };
        let kind = s.kind.as_str();
        let what = format!("{kind} {} {:.1} m2 ({})", s.type_name, s.area, s.elements);
        match all.iter_mut().find(|x| x.0 == head) {
            Some(x) => x.1.push(what),
            None => all.push((head, vec![what])),
        }
    }
    let line = |(head, what): (String, Vec<String>)| format!("{head}: {}", what.join(", "));
    all.into_iter().map(line).collect()
}

/// What is on the sides of one element: `L00/space/hall | outside 12.4 m2; …`.
pub fn of(p: &Project, pieces: &[Piece], i: usize, all: bool) -> Option<String> {
    let say = |s: Side| match s {
        Side::Room(r) => p.elements[r].id().to_string(),
        Side::None => "no room".into(),
        Side::Earth => "earth".into(),
        Side::Out => "outside".into(),
    };
    let own: Vec<&Piece> = pieces.iter().filter(|x| x.element == i).collect();
    let slab = p.elements[i].kind() == Kind::Slab;
    let one = |x: &&Piece| {
        let [a, b] = x.sides.map(say);
        match slab {
            true => format!("{b} over {a} {:.1} m2", x.area),
            false => format!("{a} | {b} {:.1} m2", x.area),
        }
    };
    let mut said: Vec<String> = own
        .iter()
        .take(if all { usize::MAX } else { 8 })
        .map(one)
        .collect();
    if own.len() > said.len() {
        said.push(format!("{} more (--json)", own.len() - said.len()));
    }
    (!own.is_empty()).then(|| said.join("; "))
}
