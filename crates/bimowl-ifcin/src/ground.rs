// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Terraces of our own export: products of the plot called `terrace.1.south`, `steps.1.east`, …
//! and the earth in its quantity set. Volumes are measured on the bodies, lengths, areas and
//! risers are those the file says; the shape is that of the bodies, with its slopes. Walls other tools put on the plot are read as walls.
//! Ground, streets, paving and pools come back as bodies too, for pictures and drawings: no line of a model.

use crate::import::Notes;
use crate::solid::Solids;
use crate::step::{Entity, StepFile};
use bimowl_core::model::Point2;
use bimowl_geom::site::{Body, Piece, is_land};
use bimowl_geom::terraces::{Part, Sort};
use bimowl_geom::{Prism, Profile};
use std::collections::{HashMap, HashSet};

/// The quantity set of the plot, as `bimowl_ifc::ground` calls it.
const EARTH: &str = "Bimowl_EarthQuantities";

/// What a product of the plot is, by its class and the name we give it.
fn sort(e: &Entity) -> Option<(Sort, &str)> {
    let name = e.arg(2).as_str()?;
    let mut words = name.split('.');
    let (first, number) = (words.next()?, words.next()?);
    number.parse::<usize>().ok()?;
    let sort = match (e.name.as_str(), first) {
        ("IFCWALL", "terrace") => Sort::Wall,
        ("IFCRAILING", "terrace") => Sort::Guard,
        ("IFCSTAIR", "steps") => Sort::Steps,
        ("IFCRAILING", "fence") => Sort::Fence,
        ("IFCGEOGRAPHICELEMENT", "hedge") => Sort::Hedge,
        ("IFCGEOGRAPHICELEMENT", "bed") => Sort::Bed,
        ("IFCGEOGRAPHICELEMENT", "tree") => Sort::Tree,
        ("IFCLIGHTFIXTURE", "light") => Sort::Light,
        ("IFCRAMP", "drive") => Sort::Drive,
        ("IFCRAMP", "ramp") => Sort::Ramp,
        _ => return None,
    };
    Some((sort, name))
}

/// The box around some pieces in plan.
fn around(all: &[Piece]) -> Vec<Point2> {
    let points = all.iter().flat_map(|b| match &b.solid.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { .. } => Vec::new(),
    });
    let (mut a, mut b) = (
        Point2::new(f64::MAX, f64::MAX),
        Point2::new(f64::MIN, f64::MIN),
    );
    for q in points {
        a = Point2::new(a.x.min(q.x), a.y.min(q.y));
        b = Point2::new(b.x.max(q.x), b.y.max(q.y));
    }
    match a.x < b.x {
        true => vec![a, Point2::new(b.x, a.y), b, Point2::new(a.x, b.y)],
        false => Vec::new(),
    }
}

fn number(name: &str) -> usize {
    let n = name.split('.').nth(1).and_then(|n| n.parse().ok());
    n.unwrap_or(0)
}

/// The parts of terraces in file order, terrace by terrace, and the entities they are.
pub(crate) fn terraces(
    f: &StepFile,
    geo: &mut Solids,
    parent: &HashMap<u64, u64>,
    notes: &mut Notes,
) -> (Vec<Part>, HashSet<u64>) {
    let sites: HashSet<u64> = f.of_type("IFCSITE").map(|e| e.id).collect();
    let own = |e: &&Entity| parent.get(&e.id).is_some_and(|x| sites.contains(x));
    let found = f.entities.iter().filter(own);
    let found: Vec<_> = found.filter_map(|e| Some((e, sort(e)?))).collect();
    let ids: HashSet<u64> = found.iter().map(|x| x.0.id).collect();
    // what the quantity sets of these and of the plot say
    let mut said: HashMap<u64, Vec<(&str, f64)>> = HashMap::new();
    for r in f.of_type("IFCRELDEFINESBYPROPERTIES") {
        let of = r.arg(4).as_list().unwrap_or_default();
        let of = of.iter().filter_map(|x| x.as_id());
        let of: Vec<u64> = of
            .filter(|x| ids.contains(x) || sites.contains(x))
            .collect();
        let set = f.follow(r.arg(5));
        let Some(set) = set.filter(|s| s.name == "IFCELEMENTQUANTITY" && !of.is_empty()) else {
            continue;
        };
        if sites.contains(&of[0]) && set.arg(2).as_str() != Some(EARTH) {
            continue;
        }
        let all = set.arg(5).as_list().unwrap_or_default();
        let all = all.iter().filter_map(|q| {
            let q = f.follow(q)?;
            Some((q.arg(0).as_str()?, q.arg(3).as_f64()?))
        });
        let all: Vec<_> = all.collect();
        of.iter()
            .for_each(|x| said.entry(*x).or_default().extend(&all));
    }
    let part = |name: &str, sort: Sort| Part {
        name: name.to_string(),
        sort,
        look: String::new(),
        strip: Vec::new(),
        pieces: Vec::new(),
        length: 0.0,
        area: 0.0,
        volume: 0.0,
        risers: 0,
        plants: 0,
    };
    let looks = looks(f);
    let mut out = Vec::new();
    for (e, (sort, name)) in found {
        let get = |n: &str| {
            let all = said.get(&e.id).into_iter().flatten();
            all.clone().find(|q| q.0 == n).map_or(0.0, |q| q.1)
        };
        let mut x = part(name, sort);
        x.look = looks.get(&e.id).copied().unwrap_or_default().to_string();
        x.length = get("Length") * geo.scale / 1000.0;
        x.area = get("NetArea");
        x.risers = get("NumberOfRiser").round() as usize;
        x.plants = get("Plants").round() as usize;
        if sort == Sort::Wall {
            match geo.volume(e) {
                Ok(v) => x.volume = v / 1e9,
                Err(why) => notes.add("W0601", &e.name, format!("skipped: {why}"), e),
            }
        }
        x.pieces = geo.pieces(e).unwrap_or_default();
        x.strip = around(&x.pieces);
        out.push(x);
    }
    for s in &sites {
        for (name, v) in said.get(s).into_iter().flatten() {
            let sort = name.rsplit('.').next().and_then(Sort::parse);
            if let Some(sort) = sort {
                let mut x = part(name, sort);
                x.volume = *v;
                out.push(x);
            }
        }
    }
    out.sort_by_key(|x| number(&x.name));
    (out, ids)
}

/// The material word of each product that has one.
fn looks(f: &StepFile) -> HashMap<u64, &str> {
    (f.of_type("IFCRELASSOCIATESMATERIAL"))
        .filter_map(|r| Some((r, f.follow(r.arg(5))?.arg(0).as_str()?)))
        .flat_map(|(r, word)| {
            let of = r.arg(4).as_list().unwrap_or_default();
            of.iter()
                .filter_map(move |x| Some((x.as_id()?, word)))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The ground of our own export: geographic elements of the plot by the names we give them.
pub(crate) fn land(f: &StepFile, geo: &mut Solids, notes: &mut Notes) -> Vec<Body> {
    let looks = looks(f);
    let mut out = Vec::new();
    for e in f.of_type("IFCGEOGRAPHICELEMENT") {
        let Some(name) = e.arg(2).as_str().filter(|n| is_land(n)) else {
            continue;
        };
        let pieces = match geo.pieces(e) {
            Ok(v) if !v.is_empty() => v,
            other => {
                let why = other.err().unwrap_or_else(|| "no body geometry".into());
                notes.add("W0601", &e.name, format!("skipped: {why}"), e);
                continue;
            }
        };
        let tops = pieces.iter().flat_map(|x| match &x.solid.profile {
            Profile::Polygon { outer, .. } => outer.iter().map(|q| x.top(*q)).collect(),
            Profile::Circle { .. } => vec![x.solid.z1],
        });
        let z1 = tops.fold(f64::MIN, f64::max);
        let z0 = pieces.iter().map(|x| x.solid.z0).fold(f64::MAX, f64::min);
        let profile = match pieces.as_slice() {
            [one] => one.solid.profile.clone(),
            all => Profile::poly(around(all)),
        };
        let level = matches!(pieces.as_slice(), [one] if one.lean.is_none());
        out.push(Body {
            name: name.to_string(),
            look: looks.get(&e.id).copied().unwrap_or_default().to_string(),
            solid: Prism { profile, z0, z1 },
            pieces: if level { Vec::new() } else { pieces },
        });
    }
    out
}
