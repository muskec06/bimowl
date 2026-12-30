// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What rooms wear, from the coverings of a file. What most rooms of a use have becomes the
//! finish of the use; a room that differs has one of its own.

use crate::import::{Notes, Rels, material_name, whole};
use crate::solid::Solids;
use crate::step::StepFile;
use bimowl_core::model::{Border, ElementData, Mm, Point2, Project, RoomFinish};
use bimowl_geom::layers::Slabs;
use bimowl_geom::{Geometry, Prism, Profile, poly};
use std::collections::BTreeMap;

/// The coverings of each room, by the entity of its space: those that say so, and those that lie in it.
fn coverings(f: &StepFile) -> BTreeMap<u64, Vec<u64>> {
    let mut out: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for e in &f.entities {
        let (space, all) = match e.name.as_str() {
            "IFCRELCOVERSSPACES" => (e.arg(4), e.arg(5)),
            "IFCRELCONTAINEDINSPATIALSTRUCTURE" => (e.arg(5), e.arg(4)),
            _ => continue,
        };
        let Some(space) = f.follow(space).filter(|s| s.name == "IFCSPACE") else {
            continue;
        };
        let of = out.entry(space.id).or_default();
        for x in all.as_list().unwrap_or_default() {
            let x = f.follow(x).filter(|x| x.name == "IFCCOVERING");
            if let Some(x) = x.filter(|x| !of.contains(&x.id)) {
                of.push(x.id);
            }
        }
    }
    out
}

/// Finishes by use, and the ceilings they hang into the rooms.
pub(crate) fn rooms(
    f: &StepFile,
    geo: &mut Solids,
    rels: &Rels,
    (p, g): (&mut Project, &mut Geometry),
    source: &[u64],
    notes: &mut Notes,
) {
    let coverings = coverings(f);
    if coverings.values().all(Vec::is_empty) {
        return;
    }
    let slabs = Slabs::new(p, &g.items);
    // of each use: what a room has, and which rooms have it
    let mut uses: BTreeMap<String, Vec<(RoomFinish, Vec<String>)>> = BTreeMap::new();
    for ((e, it), id) in p.elements.iter().zip(&g.items).zip(source) {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let mut has = RoomFinish::default();
        for c in coverings.get(id).into_iter().flatten() {
            let Some(c) = f.get(*c) else { continue };
            let ty = rels.types.get(&c.id);
            let of = [Some(&c.id), ty].into_iter().flatten();
            let of = of.filter_map(|x| rels.material.get(x)).next();
            let Some(material) = of.and_then(|m| material_name(f, *m)) else {
                notes.add("W0602", &c.name, "ignored: it has no material", c);
                continue;
            };
            let sort = c.arg(8).as_enum();
            let sort = sort.or_else(|| f.get(*ty?)?.arg(9).as_enum());
            match sort.unwrap_or_default() {
                "FLOORING" => has.floor = Some(material),
                "CLADDING" => has.walls = Some(material),
                "SKIRTINGBOARD" => has.skirting = Some(material),
                "CEILING" => {
                    has.ceiling = Some(material);
                    let body = whole(f, geo, rels, c).map(|b| b.solids).unwrap_or_default();
                    // a field with a border round it hangs where the field does
                    let field = body.iter().max_by(|a, b| a.z0.total_cmp(&b.z0));
                    let low = field.map(|s| s.z0);
                    let high = body.iter().map(|s| s.z1).reduce(Mm::max);
                    if let (Some(room), Some(low), Some(high)) = (it.solids.first(), low, high) {
                        let top = room.z0 + slabs.headroom(&e.level, it);
                        // stuck to the slab it hangs by nothing
                        if high < top - 0.5 {
                            has.drop = ((top - low) * 100.0).round() / 100.0;
                        }
                        let clear = bimowl_geom::furniture::clear(p, &g.items, it);
                        has.border = border(&body, &clear, top);
                    }
                }
                _ => notes.add(
                    "W0602",
                    &c.name,
                    "ignored: neither floor, wall, ceiling nor skirting",
                    c,
                ),
            }
        }
        let all = uses.entry(s.usage.clone()).or_default();
        match all.iter_mut().find(|x| x.0 == has) {
            Some(x) => x.1.push(e.id().to_string()),
            None => all.push((has, vec![e.id().to_string()])),
        }
    }
    for (usage, all) in uses {
        // the first of those that most have
        let most = all.iter().map(|x| x.1.len()).max().unwrap_or(0);
        let Some(of) = all.iter().position(|x| x.1.len() == most) else {
            continue;
        };
        for (i, (has, rooms)) in all.iter().enumerate() {
            for id in rooms.iter().filter(|_| i != of) {
                p.types.rooms.insert(id.clone(), has.clone());
            }
        }
        if all[of].0 != RoomFinish::default() {
            p.types.finishes.insert(usage, all[of].0.clone());
        }
    }
    bimowl_geom::layers::hang(p, g);
}

/// The border round the field of a ceiling, if a border as `finish` writes them is what it is.
fn border(body: &[Prism], outer: &[Point2], top: Mm) -> Option<Border> {
    let field = body.iter().max_by(|a, b| a.z0.total_cmp(&b.z0))?;
    let band = body.iter().min_by(|a, b| a.z0.total_cmp(&b.z0))?;
    let of = |s: &Prism| match &s.profile {
        Profile::Polygon { outer, holes } => Some((outer.clone(), holes.clone())),
        Profile::Circle { .. } => None,
    };
    let (cove, inner) = match body.len() {
        2 => (false, of(field)?.0),
        // the lip begins where the field ends
        3 => {
            let end = low(&of(field)?.0);
            let lip = body.iter().filter_map(of).find(|(o, h)| {
                let at = low(o);
                h.len() == 1 && (at.0 - end.0).abs() < 1.0 && (at.1 - end.1).abs() < 1.0
            })?;
            (true, lip.1[0].clone())
        }
        _ => return None,
    };
    let round = |v: Mm| (v * 100.0).round() / 100.0;
    let width = round(low(&inner).0 - low(outer).0);
    let same = |a: &Point2, b: &Point2| (a.x - b.x).abs() < 1.0 && (a.y - b.y).abs() < 1.0;
    let made = poly::inset(outer, width).filter(|_| width >= 100.0)?;
    let fits = made.iter().all(|a| inner.iter().any(|b| same(a, b)));
    let drop = round(top - band.z0);
    let edge = drop - round(top - field.z0);
    let deep = if cove {
        edge >= 120.0 && width >= 200.0
    } else {
        edge >= 50.0
    };
    (fits && deep).then_some(Border { width, drop, cove })
}

/// The least x and y of a ring.
fn low(ring: &[Point2]) -> (Mm, Mm) {
    let least = |f: fn(&Point2) -> Mm| ring.iter().map(f).fold(Mm::MAX, Mm::min);
    (least(|q| q.x), least(|q| q.y))
}
