// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What daylight saves of the power of lamps: a first estimate. Each quarter of an hour of a middling day of
//! each month the sky gives a room its percent of daylight; where that is as bright as the room asks in half
//! of it, all its lamps are off, else all are on.

use crate::days;
use bimowl_core::model::{ElementData, Project};
use bimowl_geom::Geometry;
use bimowl_heat::{LONG, sky_at};

/// Lumens of a watt that comes from the sky. Bimowl's own, as it is found in books.
pub const LUMENS: f64 = 115.0;
/// The hours in which lamps are wanted, if nobody says it.
pub const HOURS: (u32, u32) = (8, 18);
/// Looks in an hour.
const LOOKS: u32 = 4;

/// The lamps of a room through a year.
#[derive(Debug, Clone, PartialEq)]
pub struct Lamps {
    /// Its place in `Project::elements`.
    pub room: usize,
    pub watts: f64,
    /// Lux that are enough: of `rule room light min`, else as many as its lamps make.
    pub enough: f64,
    /// Whether a rule says so.
    pub asked: bool,
    /// Percent of the light outside that half of it has.
    pub percent: f64,
    /// Hours of each month in which the lamps are wanted, and of these the ones with enough daylight.
    pub wanted: [f64; 12],
    pub bright: [f64; 12],
}

impl Lamps {
    /// kWh without daylight.
    pub fn all(&self) -> f64 {
        self.watts * self.wanted.iter().sum::<f64>() / 1000.0
    }

    /// kWh that daylight saves.
    pub fn saved(&self) -> f64 {
        self.watts * self.bright.iter().sum::<f64>() / 1000.0
    }
}

/// What the model does not say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lacks {
    Place,
    Sun,
    /// Watts of any lamp.
    Watts,
}

/// Hours of one month with enough light, by the percent of a room.
fn bright(p: &Project, month: usize, (from, to): (u32, u32), need: f64) -> Option<f64> {
    let (at, sun) = (p.site.place?, p.site.sun?);
    // what the clock is ahead of the sun
    let ahead = at.zone() - at.longitude / 15.0;
    let looks = (from * LOOKS..to * LOOKS).filter(|k| {
        let clock = (f64::from(*k) + 0.5) / f64::from(LOOKS);
        LUMENS * sky_at(at.latitude, month, sun[month], clock - ahead) >= need
    });
    Some(looks.count() as f64 / f64::from(LOOKS) * LONG[month])
}

/// The rooms with lamps whose watts are known, used each day `from` … `to` o'clock.
pub fn year(p: &Project, g: &Geometry, hours: (u32, u32)) -> Result<Vec<Lamps>, Lacks> {
    if p.site.place.is_none() {
        return Err(Lacks::Place);
    }
    if p.site.sun.is_none() {
        return Err(Lacks::Sun);
    }
    let lit = bimowl_lux::rooms(p, g);
    let lit: Vec<(usize, f64, f64, bool)> = (lit.iter())
        .filter_map(|r| {
            let ElementData::Space(s) = &p.elements[r.room].data else {
                return None;
            };
            let asked = p.least("light", &s.usage);
            let enough = asked.unwrap_or_else(|| r.lux());
            Some((
                r.room,
                r.watts.filter(|w| *w > 0.0)?,
                enough,
                asked.is_some(),
            ))
        })
        .collect();
    if lit.is_empty() {
        return Err(Lacks::Watts);
    }
    let by_day = days(p, g, |i| lit.iter().any(|x| x.0 == i));
    let one = |(room, watts, enough, asked): (usize, f64, f64, bool)| {
        let day = by_day.iter().find(|d| d.room == room);
        let percent = day.map_or(0.0, crate::Day::median);
        let need = enough / (percent / 100.0).max(1e-9);
        let (from, to) = hours;
        let wanted = LONG.map(|days| days * f64::from(to.saturating_sub(from)));
        let mut of = [0.0; 12];
        if percent > 0.0 {
            for (m, v) in of.iter_mut().enumerate() {
                *v = bright(p, m, hours, need).unwrap_or(0.0);
            }
        }
        Lamps {
            room,
            watts,
            enough,
            asked,
            percent,
            wanted,
            bright: of,
        }
    };
    Ok(lit.into_iter().map(one).collect())
}
