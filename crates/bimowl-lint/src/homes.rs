// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Homes that carry one type and are not the same (W0555), and rooms to live in that belong to
//! no home (W0556). Only in a model that names its homes with `home` lines.

use bimowl_core::model::Project;
use bimowl_geom::Geometry;
use bimowl_homes::{homes, measure, same, strays};

type Warn<'a> = dyn FnMut(usize, &'static str, String, &str) + 'a;

pub(crate) fn homes_of_a_type(p: &Project, g: &Geometry, warn: &mut Warn) {
    if p.homes.is_empty() {
        return;
    }
    let all = homes(p, g);
    let sizes = measure(p, g, &all);
    let of: Vec<_> = all
        .iter()
        .zip(&sizes)
        .filter(|x| x.0.mix.is_some())
        .collect();
    for (n, x) in of.iter().enumerate() {
        let Some(kind) = &x.0.kind else { continue };
        let first = of[..n].iter().find(|y| y.0.kind.as_ref() == Some(kind));
        let Some(first) = first else { continue };
        if let (Err(why), Some(&i)) = (same(p, g, *x, *first), x.0.rooms.first()) {
            let msg = format!(
                "{} and {} are both type {kind}: {why}",
                x.0.name,
                first.0.id()
            );
            warn(
                i,
                "W0555",
                msg,
                "make them the same, or give one a type of its own",
            );
        }
    }
    for i in strays(p, &all) {
        let msg = format!("{} belongs to no home", p.elements[i].name);
        let hint = "name it with its home, as flat-1.bedroom";
        warn(i, "W0556", msg, hint);
    }
}
