// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What material words conduct, in W/mK: usual design values for the weights `density` gives. The
//! sheet of a product knows better: `conducts masonry 0.33` in a model wins.

use bimowl_core::model::kin;
use bimowl_core::model::{Kind, Project};

/// How a layer keeps warmth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stuff {
    /// W/mK.
    Conducts(f64),
    /// m²K/W, however thick it is: still air.
    Resists(f64),
}

/// Of a material of the model, which may know better.
pub fn of(p: &Project, word: &str) -> Option<Stuff> {
    let own = p.types.conducts.get(word).map(|v| Stuff::Conducts(*v));
    own.or_else(|| stuff(word))
}

pub fn stuff(word: &str) -> Option<Stuff> {
    Some(Stuff::Conducts(match kin(word) {
        // reinforced
        "concrete" => 2.3,
        // solid; bricks with holes and light blocks are far better
        "masonry" | "brick" => 0.81,
        "gypsum" => 0.25,
        "plaster" => 0.51,
        "render" => 1.0,
        "screed" => 1.4,
        "timber" => 0.13,
        "board" => 0.18,
        "stone" => 2.8,
        "tile" | "ceramic" => 1.3,
        "clay" => 1.0,
        "glass" => 1.0,
        "steel" => 50.0,
        "aluminium" | "aluminum" => 160.0,
        "wool" | "eps" => 0.040,
        "xps" => 0.035,
        "grass" | "soil" | "gravel" | "sand" => 2.0,
        "membrane" => 0.23,
        "carpet" => 0.06,
        "air" | "stud" => return Some(Stuff::Resists(0.18)),
        _ => return None,
    }))
}

/// What the layers of these lines count, `masonry 0.33 (set in the model)`, in the order of the alphabet.
pub fn counted(p: &Project, e: &crate::Envelope) -> Vec<String> {
    let mut words: Vec<&str> = Vec::new();
    for l in &e.lines {
        if !matches!(l.u, Ok((_, crate::From::Layers))) {
            continue;
        }
        let (material, layers) = match l.part.kind() {
            Kind::Slab => match p.types.slab.get(&l.type_name) {
                Some(t) => (&t.material, &t.layers),
                None => continue,
            },
            _ => match p.types.wall.get(&l.type_name) {
                Some(t) => (&t.material, &t.layers),
                None => continue,
            },
        };
        if layers.is_empty() {
            words.push(material);
        }
        words.extend(
            layers
                .iter()
                .map(|x| x.fill.as_ref().unwrap_or(&x.material).as_str()),
        );
    }
    words.sort_unstable();
    words.dedup();
    let say = |w: &&str| match of(p, w) {
        Some(Stuff::Conducts(v)) if p.types.conducts.contains_key(*w) => {
            Some(format!("{w} {v} (set in the model)"))
        }
        Some(Stuff::Conducts(v)) => Some(format!("{w} {v}")),
        _ => None,
    };
    words.iter().filter_map(say).collect()
}
