// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What is loud beside or over what wants quiet: seen in the plan, before anyone types a dB. The uses
//! are by annex 2 of the Turkish regulation of 2017 on noise in buildings; `rule quiet` puts others
//! in their place, such as class rooms and meeting rooms.

use crate::round::Shell;
use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Project};
use bimowl_geom::Geometry;
use bimowl_sides::{Names, Piece, Side, Tie};
use std::collections::BTreeMap;

/// Rooms to sleep in: no pipes in their walls either.
const SLEEP: [&str; 8] = [
    "bedroom",
    "bed",
    "master",
    "child",
    "guest",
    "dormitory",
    "ward",
    "patient",
];
/// Rooms the annex calls loud. Shops are too, but homes over shops are common: a rule may name them.
const LOUD: [&str; 11] = [
    "plant",
    "gym",
    "sports",
    "music",
    "workshop",
    "restaurant",
    "canteen",
    "bar",
    "club",
    "cinema",
    "pool",
];
/// Water runs here, also at night.
const WET: [&str; 5] = ["bath", "wc", "shower", "laundry", "kitchen"];

/// A shaft this near to a room, through its wall, is beside it.
const REACH: Mm = 450.0;
/// At least so much of a shaft along a room, not a corner.
const ALONG: Mm = 300.0;
const STEP: Mm = 100.0;
/// m² two rooms share before one speaks of it.
const MIN_PART: f64 = 1.0;

/// Whether a room of use `quiet` should not lie by a source: `lift`, `riser`, `wet` or a use.
fn asked(p: &Project, quiet: &str, source: &str) -> bool {
    let has = |all: &[&str], w: &str| all.contains(&w);
    match &p.services.quiet {
        Some(lines) => lines.iter().any(|[uses, from]| {
            let wet = source != "lift" && source != "riser" && WET.contains(&source);
            uses.iter().any(|u| u == quiet)
                && from.iter().any(|w| w == source || (w == "wet" && wet))
        }),
        None => {
            has(&SLEEP, quiet)
                && (["lift", "riser"].contains(&source) || has(&LOUD, source) || has(&WET, source))
        }
    }
}

fn usage(p: &Project, room: usize) -> &str {
    match &p.elements[room].data {
        ElementData::Space(s) => &s.usage,
        _ => "",
    }
}

/// Where a loud thing lies by a quiet room.
struct Place {
    room: usize,
    /// The other room, or the name of the shaft.
    from: String,
    /// The wall or floor between, if one stands there.
    part: Option<usize>,
}

/// What was found, by the source, how it lies and the quiet use.
type Found = BTreeMap<(String, &'static str, String), Vec<Place>>;

/// `alone`: one home fills the building, and its pipes carry only its own water.
fn shafts(p: &Project, shell: &Shell, alone: bool, out: &mut Found) {
    for s in &p.shafts {
        let carries = p.elements.iter().any(|e| match &e.data {
            ElementData::Lift(l) => l.shaft == s.name,
            _ => false,
        });
        let source = match carries {
            true => "lift",
            false
                if !alone
                    && s.media
                        .iter()
                        .any(|m| ["water", "drain", "air"].contains(&&**m)) =>
            {
                "riser"
            }
            false => continue,
        };
        let ring = s.outline(p);
        let turn: f64 = (0..ring.len())
            .map(|i| (ring[i], ring[(i + 1) % ring.len()]))
            .map(|(a, b)| a.x * b.y - b.x * a.y)
            .sum();
        let mut along: BTreeMap<usize, (Mm, Option<usize>)> = BTreeMap::new();
        for (r, z) in shell.on(p, &s.levels) {
            if !asked(p, usage(p, r), source) {
                continue;
            }
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                let l = (b.x - a.x).hypotenuse(b.y - a.y);
                // outwards
                let (dx, dy) = ((b.x - a.x) / l, (b.y - a.y) / l);
                let (nx, ny) = (dy * turn.signum(), -dx * turn.signum());
                let n = (l / STEP).ceil().max(1.0);
                for k in 0..n as usize {
                    let u = l * (k as f64 + 0.5) / n;
                    let at = |v: Mm| {
                        bimowl_core::model::Point2::new(
                            a.x + dx * u + nx * v,
                            a.y + dy * u + ny * v,
                        )
                    };
                    let far = (1..=(REACH / 50.0) as usize).map(|j| 50.0 * j as f64);
                    let Some(v) = far.clone().find(|v| shell.room(at(*v), z) == Some(r)) else {
                        continue;
                    };
                    let hit = along.entry(r).or_default();
                    hit.0 += l / n;
                    let wall = || far.clone().take_while(|x| *x <= v + 150.0);
                    hit.1 = hit
                        .1
                        .or_else(|| wall().find_map(|x| shell.stands(at(x), z)));
                }
            }
        }
        for (room, (long, part)) in along {
            if long >= ALONG {
                let key = (source.to_string(), "beside", usage(p, room).to_string());
                let from = s.name.clone();
                out.entry(key).or_default().push(Place { room, from, part });
            }
        }
    }
}

fn rooms(p: &Project, names: &Names, pieces: &[Piece], out: &mut Found) {
    for x in pieces {
        let e = &p.elements[x.element];
        let [Side::Room(a), Side::Room(b)] = x.sides else {
            continue;
        };
        // a type that says its dB is judged by them
        let known = e.type_name().map(|t| (e.kind(), t.to_string()));
        if a == b
            || x.area < MIN_PART
            || !matches!(e.kind(), Kind::Wall | Kind::Slab)
            || known.is_some_and(|k| p.types.sound.contains_key(&k))
        {
            continue;
        }
        // of a floor the first is below
        for (quiet, loud, how) in [(a, b, "over"), (b, a, "under")] {
            let how = if e.kind() == Kind::Wall {
                "beside"
            } else {
                how
            };
            let (q, l) = (usage(p, quiet), usage(p, loud));
            // one's own bath is no stranger; what runs down below is not heard above
            let water = WET.contains(&l);
            let one = names.tie(x.sides) == Tie::One;
            if !asked(p, q, l) || (water && (one || how == "under")) {
                continue;
            }
            let of = out.entry((l.to_string(), how, q.to_string())).or_default();
            if !of.iter().any(|o| o.room == quiet) {
                of.push(Place {
                    room: quiet,
                    from: p.elements[loud].id().to_string(),
                    part: Some(x.element),
                });
            }
        }
    }
}

/// W0614: a loud room, a lift or a riser beside, over or under a room that wants quiet; once for each
/// kind of source and use.
pub fn beside(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let wants = |e: &bimowl_core::model::Element| match (&e.data, &p.services.quiet) {
        (ElementData::Space(s), Some(l)) => l.iter().any(|[uses, _]| uses.contains(&s.usage)),
        (ElementData::Space(s), None) => SLEEP.contains(&s.usage.as_str()),
        _ => false,
    };
    if !p.elements.iter().any(wants) {
        return Vec::new();
    }
    let t = bimowl_qto::takeoff(p, g);
    let homes = bimowl_homes::homes(p, g);
    let names = Names::of(p, g, &homes);
    let mut found = Found::new();
    shafts(p, &Shell::of(p, g), homes.len() == 1, &mut found);
    rooms(p, &names, &bimowl_sides::pieces(p, g, &t), &mut found);
    let one = |((source, how, quiet), all): ((String, &str, String), Vec<Place>)| {
        let first = all.first()?;
        let (file, line, col) = origins.get(first.room)?;
        let what = match source.as_str() {
            "lift" => format!("lift shaft {}", first.from),
            "riser" => format!("riser {}", first.from),
            _ => format!("{source} {}", first.from),
        };
        let part = first.part.map_or(String::new(), |i| {
            let e = &p.elements[i];
            format!(", {} {} between", e.kind(), e.type_name().unwrap_or("-"))
        });
        let more = match all.len() {
            1 => String::new(),
            n => format!(" (and {} more {quiet})", n - 1),
        };
        let msg = format!(
            "loud by quiet: {what} {how} {}{part}{more}",
            p.elements[first.room].id()
        );
        let hint = match source.as_str() {
            "lift" => {
                "put a store, a bath or a corridor between, or give the shaft walls of its own with a gap; `rule quiet none` if this is not asked"
            }
            "riser" => {
                "put it by a bath or corridor, or plan a heavier shaft wall and pipes that hang soft; `rule quiet none` if this is not asked"
            }
            _ => {
                "change rooms, or say what is between keeps out: `type … sound Rw … by \"…\"`; `rule quiet none` if this is not asked"
            }
        };
        Some(Diagnostic::warning(file, *line, *col, "W0614", msg).with_hint(hint))
    };
    found.into_iter().filter_map(one).collect()
}
