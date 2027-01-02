// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What is in the picture of a shot, in words: for who cannot look at it.

use bimowl_core::model::{ElementData, Kind, Project, Shot, Stand};
use bimowl_geom::Geometry;
use bimowl_geom::shots::Camera;
use std::collections::{BTreeMap, BTreeSet};

/// Less than this of a picture is not seen in it.
const LITTLE: f64 = 0.002;
/// So many things are named.
const NAMED: usize = 7;

/// What something in the garden is called.
fn outdoors(p: &Project, name: &str) -> Option<String> {
    let first = name.split('.').next()?;
    let word = match first {
        "tree" => "trees",
        "hedge" | "fence" | "pool" => first,
        "bed" | "plants" => "beds",
        "street" => "street",
        "neighbour" => "neighbours",
        "paving" => {
            let n: usize = name.split('.').nth(1)?.parse().ok()?;
            let mut laid = p.site.patches.iter().filter(|x| x.rim.is_none());
            match laid.nth(n.checked_sub(1)?)?.path {
                true => "path",
                false => "terrace",
            }
        }
        _ => return None,
    };
    Some(word.into())
}

/// `shows building 41 %, pool 12 %; not in it: terrace`.
pub fn picture(p: &Project, g: &Geometry, shot: &Shot, c: &Camera) -> String {
    let room = match &shot.stand {
        Stand::Room { space, .. } | Stand::Door { space, .. } => Some(space.as_str()),
        _ => None,
    };
    let types: BTreeMap<String, (&str, &str)> = (p.elements.iter())
        .filter_map(|e| match &e.data {
            ElementData::Piece(x) => {
                let id = e.id().to_string();
                Some((id, (x.piece_type.as_str(), x.room.as_str())))
            }
            _ => None,
        })
        .collect();
    // by word: how many, and how much of the picture
    let mut all: BTreeMap<String, (BTreeSet<String>, f64)> = BTreeMap::new();
    let mut counted = [0usize; 2];
    let own = room.and_then(|r| r.split_once("/space/"));
    for (id, kind, share) in bimowl_glb::svg::shares(p, g, c) {
        let piece = types.get(&id.to_string());
        let word = match (kind, piece) {
            _ if id.level() == "site" => outdoors(p, id.name()),
            (_, Some((t, _))) => Some((*t).to_string()),
            (Kind::Window | Kind::Door, _) if room.is_some() => {
                if share >= LITTLE {
                    counted[usize::from(kind == Kind::Door)] += 1;
                }
                None
            }
            (Kind::Stair, _) if room.is_some() => Some("stair".into()),
            _ if room.is_none() => Some("building".into()),
            _ => None,
        };
        if let Some(word) = word {
            let x = all.entry(word).or_default();
            x.0.insert(id.to_string());
            x.1 += share;
        }
    }
    all.retain(|_, x| x.1 >= LITTLE);
    let mut out: Vec<(&String, usize, f64)> =
        all.iter().map(|(w, (n, s))| (w, n.len(), *s)).collect();
    out.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(b.0)));
    let more = out.len().saturating_sub(NAMED);
    let mut said: Vec<String> = (out.iter().take(NAMED))
        .map(|(w, n, s)| {
            let many = match types.values().any(|t| t.0 == w.as_str()) && *n > 1 {
                true => format!(" x{n}"),
                false => String::new(),
            };
            format!("{w}{many} {:.0} %", (100.0 * s).max(1.0))
        })
        .collect();
    if more > 0 {
        said.push(format!("{more} more"));
    }
    for (n, word) in counted.into_iter().zip(["window", "door"]) {
        if n > 0 {
            said.push(format!("{n} {word}{}", if n == 1 { "" } else { "s" }));
        }
    }
    // what one may have wanted in it
    let mut gone: BTreeSet<&str> = BTreeSet::new();
    match own {
        Some((level, name)) => {
            let here = (types.iter())
                .filter(|(id, (_, r))| *r == name && id.split('/').next() == Some(level));
            gone.extend(here.map(|(_, (t, _))| *t).filter(|t| !all.contains_key(*t)));
        }
        None if room.is_none() => {
            for x in p.site.patches.iter().filter(|x| !x.path) {
                let word = if x.rim.is_some() { "pool" } else { "terrace" };
                if !all.contains_key(word) {
                    gone.insert(word);
                }
            }
        }
        None => {}
    }
    let mut s = match said.is_empty() {
        true => "shows nothing of it".to_string(),
        false => format!("shows {}", said.join(", ")),
    };
    if !gone.is_empty() {
        let all: Vec<&str> = gone.into_iter().collect();
        s += &format!("; not in it: {}", all.join(", "));
    }
    s
}
