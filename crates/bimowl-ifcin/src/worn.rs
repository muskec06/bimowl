// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What rooms wear, from the coverings of a file. What most rooms of a use have becomes the
//! finish of the use; a room that differs has one of its own.

use crate::import::{Notes, Rels, material_name, props, whole};
use crate::solid::Solids;
use crate::step::StepFile;
use bimowl_core::model::{Along, Border, ElementData, Mm, Point2, Project, RoomFinish};
use bimowl_geom::layers::{self, Slabs};
use bimowl_geom::{Geometry, Part, Prism, Profile, poly};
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
                "FLOORING" => {
                    has.floor = Some(material);
                    let sets = rels.sets.get(&c.id).into_iter().flatten();
                    let said = props(f, sets.filter_map(|s| f.get(*s)));
                    has.warm = said.get("PipesEvery").and_then(|v| v.as_f64());
                }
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

/// The border of a ceiling, if one as `finish` writes them is what it is.
fn border(body: &[Prism], clear: &[Point2], top: Mm) -> Option<Border> {
    // the field, the band and the lip, which ends under the field
    let mut body = body.to_vec();
    body.sort_by(|a, b| b.z1.total_cmp(&a.z1).then(b.z0.total_cmp(&a.z0)));
    let part = Part {
        pane: true,
        glass: false,
        own: true,
        material: String::new(),
        look: None,
        solids: body.clone(),
        faces: Vec::new(),
        rakes: Vec::new(),
    };
    let e = layers::border(&part)?;
    let round = |v: Mm| (v * 100.0).round() / 100.0;
    let cove = e.trough.is_some();
    let (drop, first) = (round(top - e.low), *e.line.first()?);
    let deep = if cove { 120.0 } else { 50.0 };
    let most = |ring: &[Point2], s: Along| ring.iter().map(|q| s.far(*q)).fold(Mm::MIN, Mm::max);
    let of = |side: Option<Along>| {
        let width = match side {
            Some(s) => most(clear, s) - s.far(first),
            None => most(clear, Along::North) - most(&e.line, Along::North),
        };
        Border {
            side,
            width: round(width),
            drop,
            cove,
        }
    };
    let same = |a: &Point2, b: &Point2| (a.x - b.x).abs() < 1.0 && (a.y - b.y).abs() < 1.0;
    let found = match e.closed {
        true => {
            let b = of(None);
            let made = poly::inset(clear, b.width)?;
            let fits = made.iter().all(|a| e.line.iter().any(|b| same(a, b)));
            fits.then_some(b)
        }
        false => {
            let last = *e.line.last()?;
            // the band lies on that side of the line
            let on = |s: &Along| {
                let band = match &body[1].profile {
                    Profile::Polygon { outer, .. } => {
                        outer.iter().all(|q| s.far(*q) > s.far(first) - 1.0)
                    }
                    Profile::Circle { .. } => false,
                };
                band && (s.far(first) - s.far(last)).abs() < 1.0
            };
            Along::ALL.into_iter().find(on).map(|s| of(Some(s)))
        }
    }?;
    let fits = found.width >= if cove { 200.0 } else { 100.0 } && e.high >= deep - 0.01;
    fits.then_some(found)
}
