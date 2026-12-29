// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What rooms wear, from the coverings of a file. Here a finish is of a use of rooms: what most rooms
//! of a use have becomes that of the use, and what differs is told.

use crate::import::{Notes, Rels, material_name, whole};
use crate::solid::Solids;
use crate::step::StepFile;
use bimowl_core::model::{ElementData, Mm, Project, RoomFinish};
use bimowl_geom::Geometry;
use bimowl_geom::layers::Slabs;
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
    let mut uses: BTreeMap<String, Vec<(RoomFinish, Vec<u64>)>> = BTreeMap::new();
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
                    let low = body.iter().map(|s| s.z0).reduce(Mm::min);
                    let high = body.iter().map(|s| s.z1).reduce(Mm::max);
                    if let (Some(room), Some(low), Some(high)) = (it.solids.first(), low, high) {
                        let top = room.z0 + slabs.headroom(&e.level, it);
                        // stuck to the slab it hangs by nothing
                        if high < top - 0.5 {
                            has.drop = ((top - low) * 100.0).round() / 100.0;
                        }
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
            Some(x) => x.1.push(*id),
            None => all.push((has, vec![*id])),
        }
    }
    for (usage, all) in uses {
        // the first of those that most have
        let most = all.iter().map(|x| x.1.len()).max().unwrap_or(0);
        let Some(of) = all.iter().position(|x| x.1.len() == most) else {
            continue;
        };
        for (_, rooms) in all
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != of)
            .map(|x| x.1)
        {
            for e in rooms.iter().filter_map(|id| f.get(*id)) {
                let why = format!("its finish is left out: most rooms for {usage} have another");
                notes.add("W0602", &e.name, why, e);
            }
        }
        if all[of].0 != RoomFinish::default() {
            p.types.finishes.insert(usage, all[of].0.clone());
        }
    }
    bimowl_geom::layers::hang(p, g);
}
