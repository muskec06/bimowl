// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How the rooms of a model get their air: by a window or a door to the open air, or by a shaft for air or
//! a duct. Which rooms need any, and how much, is said by `rule room window` and `rule room extract`:
//! no number is bimowl's own. No pressure, no noise, no design (D-009).

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, Mm, Project};
use bimowl_geom::{Geometry, Profile};
use bimowl_homes::{Home, measure};
use bimowl_services::Take;

mod parts;
mod press;
mod ways;
pub use parts::{Part, parts, parts_of};
pub use press::{Fan, fans};
pub use ways::{Floor, Leg, Passed, ROUND, SPEED, Sort, Stack, Ways, passed, untold, ways};

/// What air is called in `shaft … for` and `type duct … medium`.
pub const AIR: &str = "air";
/// Windows are drawn to the millimetre: so much (m²) under the least is no less.
const EVEN: f64 = 0.001;

/// A room that a rule for its air speaks of.
#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    /// Its place in `Project::elements`.
    pub room: usize,
    /// m² of windows and doors to the open air, skylights with them.
    pub window: f64,
    /// `rule room window min`: m² that are enough.
    pub least: Option<f64>,
    /// `rule room extract min`: m³ an hour, for a room without enough window.
    pub extract: Option<f64>,
    /// The nearest shaft for air that opens its level, as a place in `Project::shafts`, and how far it is.
    pub shaft: Option<(usize, Mm)>,
    /// `rule room shaft max` for air: one farther away is none.
    pub reach: Option<Mm>,
    /// A duct for air that comes into it, as a place in `Project::elements`.
    pub duct: Option<usize>,
}

impl Room {
    /// Whether its windows are enough; any window is, where no rule says how large.
    pub fn aired(&self) -> bool {
        match self.least {
            Some(m2) => self.window > m2 - EVEN,
            None => self.window > 0.0,
        }
    }

    /// The shaft, if it is near enough.
    pub fn riser(&self) -> Option<(usize, Mm)> {
        let far = |s: &(usize, Mm)| self.reach.is_some_and(|m| s.1 > m);
        self.shaft.filter(|s| !far(s))
    }

    /// No window, no shaft, no duct.
    pub fn stale(&self) -> bool {
        !self.aired() && self.riser().is_none() && self.duct.is_none()
    }
}

/// The rooms that `rule room window` or `rule room extract` names, in the order of the model.
pub fn rooms(p: &Project, g: &Geometry) -> Vec<Room> {
    let ruled = |m: &str| {
        p.rules
            .iter()
            .any(|r| r.kind == Kind::Space && r.measure == m)
    };
    if !ruled("window") && !ruled("extract") {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut alone = Vec::new();
    for (room, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let (least, extract) = (p.least("window", &s.usage), p.least("extract", &s.usage));
        if s.massing || g.items[room].solids.is_empty() || least.or(extract).is_none() {
            continue;
        }
        // each room by itself, as if it were a home: windows are counted once, in one place
        alone.push(Home {
            name: e.name.clone(),
            levels: vec![e.level.clone()],
            kind: None,
            rooms: vec![room],
            open: Vec::new(),
            mix: None,
        });
        out.push(Room {
            room,
            window: 0.0,
            least,
            extract,
            shaft: None,
            reach: p.services.reach(AIR),
            duct: None,
        });
    }
    let sizes = measure(p, g, &alone);
    for (r, size) in out.iter_mut().zip(sizes) {
        r.window = size.sides.iter().map(|s| s.1).sum();
        if r.aired() {
            continue;
        }
        let take = Take {
            room: r.room,
            of: AIR.to_string(),
            amount: 1.0,
        };
        let runs = bimowl_services::flows(p, g, &[take]);
        r.duct = runs.first().map(|f| f.run);
        r.shaft = near(p, g, r.room);
    }
    out
}

/// The nearest shaft for air on the level of a room.
fn near(p: &Project, g: &Geometry, room: usize) -> Option<(usize, Mm)> {
    let level = &p.elements[room].level;
    let Some(Profile::Polygon { outer: ring, .. }) =
        g.items[room].solids.first().map(|s| &s.profile)
    else {
        return None;
    };
    let on = p.shafts.iter().enumerate();
    let on = on.filter(|(_, s)| s.media.iter().any(|m| m == AIR) && s.levels.contains(level));
    let far =
        |s: &(usize, &bimowl_core::model::Shaft)| bimowl_services::distance(ring, &s.1.outline(p));
    on.map(|s| (s.0, far(&s)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// W0598: rooms that no air gets into, one line for each use.
pub fn warnings(p: &Project, rooms: &[Room], origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let usage = |r: &Room| match &p.elements[r.room].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    let mut uses: Vec<(&str, Vec<&Room>)> = Vec::new();
    for r in rooms.iter().filter(|r| r.stale()) {
        match uses.iter_mut().find(|u| u.0 == usage(r)) {
            Some(u) => u.1.push(r),
            None => uses.push((usage(r), vec![r])),
        }
    }
    let mut out = Vec::new();
    for (of, all) in uses {
        let first = all[0];
        let Some((file, line, col)) = origins.get(first.room) else {
            continue;
        };
        let more = match all.len() {
            1 => String::new(),
            n => format!(" (and {} more of {of})", n - 1),
        };
        let has = match (first.window > 0.0, first.least) {
            (true, Some(m2)) => format!("only {:.2} m2 of window (min {m2})", first.window),
            _ => "no window to the open air".to_string(),
        };
        let id = p.elements[first.room].id();
        let shaft = match first.shaft {
            Some((_, far)) => format!("its shaft for air is {:.1} m away", far / 1000.0),
            None => "no shaft for air".to_string(),
        };
        let msg = format!("{id} has {has}, {shaft} and no duct{more}");
        let measure = if first.least.is_some() {
            "window"
        } else {
            "extract"
        };
        let by = p.by(&format!("room {measure}"), of);
        let hint = format!(
            "`shaft vent within <its corner> levels <first>..<last> for air`, or a window{by}"
        );
        out.push(Diagnostic::warning(file, *line, *col, "W0598", msg).with_hint(&hint));
    }
    out
}

#[cfg(test)]
mod tests;
