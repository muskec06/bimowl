// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `rule room sound` and `rule room steps`: what is asked from room to room, held against the estimate.

use crate::{Pair, Step, rooms};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Calm, Kind, PartRule, Project, Quiet};
use bimowl_geom::Geometry;
use bimowl_sides::rules::{lies, under};
use bimowl_sides::{Names, Side};
use std::collections::{BTreeMap, BTreeSet};

/// Whether a line speaks of rooms of one home. A pack asks of an `office` and its `corridor`; in a flat they
/// are no office, so only lines that name rooms to live and sleep in count there.
fn within(p: &Project, names: &Names, rooms: [usize; 2], r: &PartRule<Calm>) -> bool {
    let [a, b] = rooms.map(|i| names.home(i));
    let own = |w: &String| matches!(w.as_str(), "living" | "bedroom" | "bed" | "master" | "home");
    let lived = (r.between.iter().flatten().flatten()).any(own);
    a.is_none() || a != b || lived || !p.by(&r.measure(), "").contains(", rules ")
}

/// The rule that asks most of a pair, and its dB; with a door between them those for a door.
pub fn asked<'a>(p: &'a Project, names: &Names, x: &Pair) -> Option<(&'a PartRule<Calm>, i32)> {
    let sides = x.rooms.map(Side::Room);
    let door = x.parts.iter().any(|q| q.kind == Kind::Door);
    let of = p.calms.iter().filter_map(|r| match r.least {
        Calm::Air { least, door: d, .. } => {
            let min = d.filter(|_| door).unwrap_or(least);
            let here = r.between.as_ref().is_none_or(|b| lies(p, names, sides, b));
            (here && within(p, names, x.rooms, r)).then_some((r, min))
        }
        Calm::Steps { .. } => None,
    });
    of.reduce(|a, b| if b.1 > a.1 { b } else { a })
}

/// The rule that asks most of a floor between two rooms, and its dB.
pub fn asked_below<'a>(
    p: &'a Project,
    names: &Names,
    x: &Step,
) -> Option<(&'a PartRule<Calm>, i32)> {
    let sides = x.rooms.map(Side::Room);
    let of = p.calms.iter().filter_map(|r| match r.least {
        Calm::Steps { most } => {
            let here = r.between.as_ref().is_none_or(|b| under(p, names, sides, b));
            (here && within(p, names, x.rooms, r)).then_some((r, most))
        }
        Calm::Air { .. } => None,
    });
    of.reduce(|a, b| if b.1 < a.1 { b } else { a })
}

/// With C or Ctr, as the rule says.
pub fn word(r: &PartRule<Calm>) -> Option<&'static str> {
    match r.least {
        Calm::Air { with, .. } => with,
        Calm::Steps { .. } => None,
    }
}

/// A pack asks for quiet and no type says a dB: nothing to judge yet.
fn unsaid(p: &Project) -> bool {
    let pack = |r: &PartRule<Calm>| p.by(&r.measure(), "").contains(", rules ");
    p.types.sound.is_empty() && !p.calms.is_empty() && p.calms.iter().all(pack)
}

/// A line that says so; no warning, for an early design has none.
pub fn note(p: &Project) -> Option<String> {
    unsaid(p).then(|| {
        "note: rules of sound not judged, no type says its dB: `type wall … sound Rw 55 C -2 by \"…\"`"
            .to_string()
    })
}

/// Homes with a door to a place inside that is no room: nobody can say how loud it is there, and `check` would
/// be silent as if all were well.
pub fn nowhere(p: &Project, g: &Geometry) -> Option<String> {
    if p.calms.is_empty() || p.types.sound.is_empty() {
        return None;
    }
    let names = Names::of(p, g, &bimowl_homes::homes(p, g));
    let mut all: Vec<[usize; 2]> = Vec::new();
    for x in bimowl_sides::pieces(p, g, &bimowl_qto::takeoff(p, g)) {
        let room = match x.sides {
            [Side::Room(r), Side::None] | [Side::None, Side::Room(r)] => r,
            _ => continue,
        };
        // a hatch in the wall of a riser leads to no place where one hears anything
        let door = p.elements[x.element].kind() == Kind::Door && !p.hatch(&p.elements[x.element]);
        if door && names.home(room).is_some() {
            all.push([x.element, room]);
        }
    }
    let [door, room] = (*all.first()?).map(|i| p.elements[i].id().to_string());
    let more = match all.len() {
        1 => String::new(),
        n => format!(" (and {} more)", n - 1),
    };
    Some(format!(
        "note: rules of sound cannot judge {room} beyond {door}{more}: what lies there is no room; `space stairwell within …` makes it one"
    ))
}

/// What a rule finds, each with how far off it is; the worst comes first.
#[derive(Default)]
struct Found {
    weak: Vec<(f64, [usize; 2], String)>,
    open: Vec<[usize; 2]>,
    none: Vec<[usize; 2]>,
    /// Types that do not say what it takes.
    types: BTreeSet<String>,
}

fn air(p: &Project, names: &Names, pairs: &[Pair], r: &PartRule<Calm>) -> Found {
    let mut out = Found::default();
    for x in pairs {
        let Some((_, min)) = asked(p, names, x).filter(|a| std::ptr::eq(a.0, r)) else {
            continue;
        };
        let with = word(r);
        let homes = x.rooms.map(|i| names.home(i));
        if x.open.is_some() {
            // a kitchen may stand open to its own living room
            if homes[0].is_none() || homes[0] != homes[1] {
                out.open.push(x.rooms);
            }
        } else if let Some(v) = x.dnt(with) {
            if v.round() < f64::from(min) {
                let door = x.parts.iter().any(|q| q.kind == Kind::Door);
                let by = x.weakest().map_or(String::new(), |(q, s)| {
                    let s = s * (1.0 - x.by_round().unwrap_or(0.0));
                    format!(
                        ", {} {} lets {:.0} % of it through",
                        q.kind,
                        q.type_name,
                        s * 100.0
                    )
                });
                let door = if door { " with a door" } else { "" };
                let most = if x.left.is_empty() { "" } else { " at most" };
                let said = format!("{v:.0} dB{most} (min {min}{door}){by}");
                out.weak.push((v - f64::from(min), x.rooms, said));
            }
        } else {
            out.none.push(x.rooms);
            let silent = x
                .parts
                .iter()
                .filter(|q| q.sound.as_ref().and_then(|s| s.value(with)).is_none());
            out.types
                .extend(silent.map(|q| format!("{} {}", q.kind, q.type_name)));
        }
    }
    out
}

fn steps(p: &Project, names: &Names, all: &[Step], r: &PartRule<Calm>) -> Found {
    let mut out = Found::default();
    for x in all {
        let Some((_, max)) = asked_below(p, names, x).filter(|a| std::ptr::eq(a.0, r)) else {
            continue;
        };
        match x.level() {
            Some(v) if v.round() > f64::from(max) => {
                let least = if x.walls.is_none() { " at least" } else { "" };
                let on = match &x.takes {
                    Some((db, what)) => format!("dLw {db} of {what}"),
                    None => "nothing on it says dLw".into(),
                };
                let said = format!("{v:.0} dB{least} (max {max}), slab {}, {on}", x.type_name);
                out.weak.push((f64::from(max) - v, x.rooms, said));
            }
            Some(_) => {}
            None => {
                out.none.push(x.rooms);
                out.types.insert(format!("slab {}", x.type_name));
            }
        }
    }
    out
}

/// What a plan of sound shows.
pub struct Heard {
    /// Walls, doors and windows of which a rule asks more, or that let most through where one does from room
    /// to room.
    pub weak: Vec<usize>,
    /// Of each room the least DnT,w to a neighbour and the loudest steps from above. In homes only what
    /// comes from outside of the home.
    pub rooms: BTreeMap<usize, (Option<f64>, Option<f64>)>,
}

pub fn by_room(p: &Project, g: &Geometry) -> Heard {
    let t = bimowl_qto::takeoff(p, g);
    let (pairs, floors) = rooms(p, g, &t);
    let names = Names::of(p, g, &bimowl_homes::homes(p, g));
    let meets = |k: &(Kind, String), q: &Quiet| p.types.sound.get(k).is_some_and(|s| s.meets(q));
    let faults = bimowl_sides::rules::faults(p, g, &t, &p.sounds, meets);
    let mut weak: Vec<usize> = faults.into_iter().flat_map(|f| f.elements).collect();
    let mut all: BTreeMap<usize, (Option<f64>, Option<f64>)> = BTreeMap::new();
    let one = |r: [usize; 2]| names.home(r[0]).is_some() && names.home(r[0]) == names.home(r[1]);
    for x in &pairs {
        if let Some((r, min)) = asked(p, &names, x)
            && x.dnt(word(r)).is_some_and(|v| v.round() < f64::from(min))
        {
            weak.extend(x.weakest().map(|(q, _)| q.element));
        }
        if let Some(v) = x.dnt(None).filter(|_| !one(x.rooms)) {
            for r in x.rooms {
                let e = all.entry(r).or_default();
                e.0 = Some(e.0.map_or(v, |o| o.min(v)));
            }
        }
    }
    for x in floors.iter().filter(|x| !one(x.rooms)) {
        if let Some(v) = x.level() {
            let e = all.entry(x.rooms[1]).or_default();
            e.1 = Some(e.1.map_or(v, |o| o.max(v)));
        }
    }
    weak.sort_unstable();
    weak.dedup();
    Heard { weak, rooms: all }
}

/// W0615: rooms that hear more of each other than `rule room sound` or `rule room steps` lets them, that
/// stand open, or of which it cannot be told; once each for a rule.
pub fn judged(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    if p.calms.is_empty() || unsaid(p) {
        return Vec::new();
    }
    let (pairs, floors) = rooms(p, g, &bimowl_qto::takeoff(p, g));
    let names = Names::of(p, g, &bimowl_homes::homes(p, g));
    let mut out = Vec::new();
    for r in &p.calms {
        let below = matches!(r.least, Calm::Steps { .. });
        let mut f = match below {
            true => steps(p, &names, &floors, r),
            false => air(p, &names, &pairs, r),
        };
        f.weak.sort_by(|a, b| a.0.total_cmp(&b.0));
        let by = p.by(&r.measure(), "");
        let (join, word) = match below {
            true => (" over ", "over"),
            false => (" | ", "and"),
        };
        let place = r.between.as_ref().map_or(String::new(), |[a, b]| {
            let of = if below { "of" } else { "between" };
            format!(" {of} {} {word} {}", a.join(", "), b.join(", "))
        });
        let mut say = |first: [usize; 2], n: usize, said: String, hint: &str| {
            let Some((file, line, col)) = origins.get(first[1]) else {
                return;
            };
            let ids = first.map(|i| p.elements[i].id().to_string()).join(join);
            let more = match n {
                1 => String::new(),
                n => format!(" (and {} more)", n - 1),
            };
            let what = if below { "steps" } else { "sound" };
            let msg = format!("{what}{place}{by}: {said}: {ids}{more}");
            out.push(Diagnostic::warning(file, *line, *col, "W0615", msg).with_hint(hint));
        };
        if let Some((_, first, said)) = f.weak.first() {
            let hint = match below {
                true => {
                    "a floating screed (`dLw` of the slab) or a softer floor (`finish … floor carpet dLw 24`); `bimowl sound` lists them"
                }
                false => {
                    "a better type where most goes through, a lobby before the door, or other neighbours; `bimowl sound` lists them"
                }
            };
            say(*first, f.weak.len(), said.clone(), hint);
        }
        if let Some(first) = f.open.first() {
            let hint = "take the wall up to the slab (a short piece of its own under a beam that crosses), or close the opening";
            say(
                *first,
                f.open.len(),
                "they stand open to each other".into(),
                hint,
            );
        }
        if let Some(first) = f.none.first() {
            let types: Vec<&str> = f.types.iter().map(String::as_str).collect();
            let db = match (below, self::word(r)) {
                (true, _) => "Lnw".to_string(),
                (_, Some(w)) => format!("Rw with {w}"),
                _ => "Rw".into(),
            };
            let said = format!("cannot be told, no {db} of {}", types.join(", "));
            say(
                *first,
                f.none.len(),
                said,
                "`sound … by \"…\"` of the type, as a test of its maker says",
            );
        }
    }
    out
}
