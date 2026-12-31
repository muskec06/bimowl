// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Quiet a building is planned for: whether the types of its walls, floors, doors and windows say to
//! keep out as many dB as the rules of the model ask, by the rooms they lie between. The dB are what the
//! maker had tested (`sound Rw 52 C -2 by "…"`), never worked out here, and of the part alone: in a
//! building sound goes round it too, and less is kept out.

mod beside;
mod judge;
mod rooms;
mod round;
mod steps;

pub use beside::beside;
pub use judge::{Heard, asked, asked_below, by_room, judged, note, nowhere, word};
pub use rooms::{Pair, Part, level, rooms, through};
pub use round::{Edge, Meet, round};
pub use steps::{Step, by_walls, heard};

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Kind, Project, Quiet};
use bimowl_geom::Geometry;
use bimowl_sides::Side;
use bimowl_sides::rules::{Fault, faults};

/// W0613: a type keeps out fewer dB than a `rule … sound` asks where it stands, or says nothing; once
/// for each rule and type.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    if p.sounds.is_empty() {
        return Vec::new();
    }
    let t = bimowl_qto::takeoff(p, g);
    let has = |key: &(Kind, String)| p.types.sound.get(key);
    let all = faults(p, g, &t, &p.sounds, |key, least| {
        has(key).is_some_and(|x| x.meets(least))
    });
    let room = |s: Side| match s {
        Side::Room(r) => p.elements[r].id().to_string(),
        Side::Out => "outside".into(),
        _ => "no room".into(),
    };
    let one = |f: Fault<Quiet>| {
        let (file, line, col) = origins.get(*f.elements.first()?)?;
        let (kind, ty, least) = (f.rule.kind, &f.type_name, &f.rule.least);
        let said = match (has(&(kind, ty.clone())), least.with) {
            (None, _) => "says no sound".into(),
            (Some(x), None) => format!("has Rw {}", x.rw),
            (Some(x), Some(w)) => match x.value(Some(w)) {
                Some(v) => format!("has Rw {} with {w}", v),
                None => format!("has Rw {} and says no {w}", x.rw),
            },
        };
        let by = p.by(&f.rule.measure(), ty);
        let (place, n) = (f.place(), f.which(p));
        let sides = f.sides.map_or(String::new(), |[a, b]| {
            format!(" ({} | {})", room(a), room(b))
        });
        let msg = format!(
            "{kind} {ty}{place} {said}, dB of the part alone (min {least}{by}): {n}{sides}"
        );
        let more = least.with.map_or(String::new(), |w| format!(" {w} …"));
        let hint = format!(
            "`type {kind} {ty} … sound Rw …{more} by \"…\"` as a test of its maker says, or a type that keeps out more there"
        );
        Some(Diagnostic::warning(file, *line, *col, "W0613", msg).with_hint(&hint))
    };
    all.into_iter().filter_map(one).collect()
}

#[cfg(test)]
mod tests;
