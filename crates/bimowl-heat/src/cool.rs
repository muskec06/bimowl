// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What each room needs cooled on a hot clear day (`site hot 36`), hour by hour: sun through glass and on
//! walls and roofs, people and lamps, air, and what walls and floors hold back. The simple hourly way of
//! EN ISO 13790 (five resistances, one mass), day after day alike until nothing changes (docs/HEAT.md).
//! A first estimate, no design (D-009): no moisture.

use crate::year::{ASLANT, Facing, HOLDS, SHADE, looks, panes};
use crate::{Envelope, Part, need};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Project};
use bimowl_geom::Geometry;
use std::f64::consts::{PI, TAU};

/// °C a room is kept at.
pub const COOLED: f64 = 26.0;
/// Between the hottest hour of the day, 15, and the coolest (°C).
pub const SWING: f64 = 10.0;
/// Of the sun on a wall or roof so much is taken up, and W/m²K that go from its face to the air.
pub const DARK: f64 = 0.6;
const FACE: f64 = 25.0;
/// What warms a cubic metre of air by a degree, in Wh.
const AIR: f64 = 0.34;
/// Of the ground so much of the sun is thrown back.
const BACK: f64 = 0.2;
/// Clear sky of July and of January (ASHRAE): W/m² beyond the air, what the air takes, what the sky sends.
const JULY: (f64, f64, f64) = (1085.0, 0.207, 0.136);
const JANUARY: (f64, f64, f64) = (1230.0, 0.142, 0.058);
/// How far the sun stands from the equator on 21 July (degrees).
const TILT: f64 = 20.6;
/// The room of the method: m² of mass and of all faces for each m² of floor; W/m²K from mass to face, from
/// face to air.
const MASS: f64 = 2.5;
const FACES: f64 = 4.5;
const TO_MASS: f64 = 9.1;
const TO_AIR: f64 = 3.45;
/// Days alike until nothing changes.
const DAYS: usize = 40;

/// What brings warmth into a room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum From {
    /// Through glass that looks there.
    Sun(Facing),
    /// On walls and roofs.
    Faces,
    /// Through all that lies before the outside, by degrees.
    Through,
    People,
    Air,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cool {
    pub room: usize,
    /// m² between its walls.
    pub area: f64,
    /// W at each hour by the sun: 12 is when it stands highest.
    pub hours: [f64; 24],
    /// What brings most in the hour that needs most, and W of it.
    pub most: Option<(From, f64)>,
}

impl Cool {
    /// The hour that needs most, and its W.
    pub fn peak(&self) -> (usize, f64) {
        peak(&self.hours)
    }
}

/// The first of the hours that need most.
pub fn peak(hours: &[f64; 24]) -> (usize, f64) {
    let all = hours.iter().copied().enumerate();
    all.fold((0, 0.0), |a, b| if b.1 > a.1 + 1e-9 { b } else { a })
}

/// Rooms nobody cools: people pass through, or wash.
const NOT: [&str; 15] = [
    "bath",
    "shower",
    "ensuite",
    "wc",
    "toilet",
    "hall",
    "corridor",
    "entrance",
    "stair",
    "stairs",
    "lobby",
    "storage",
    "dressing",
    "laundry",
    "technical",
];

/// W/m² of people, lamps and machines in the day, the evening and the night (the usual ones of the method).
fn people(usage: &str, hour: usize) -> f64 {
    let by = match usage {
        "study" | "living" | "kitchen" | "dining" | "studio" | "family" => (8.0, 20.0, 2.0),
        "bedroom" | "master" | "kids" | "guest" => (1.0, 1.0, 6.0),
        _ => (20.0, 2.0, 2.0),
    };
    match hour {
        7..=16 => by.0,
        17..=22 => by.1,
        _ => by.2,
    }
}

/// °C outside at an hour of the day whose hottest is `hot`.
pub fn outside(hot: f64, hour: usize) -> f64 {
    hot - SWING / 2.0 * (1.0 - (TAU * (hour as f64 - 15.0) / 24.0).cosine())
}

/// W/m² on a face at an hour by the sun, 21 July north of the equator and 21 January south of it.
pub fn clear(latitude: f64, hour: usize, facing: Facing) -> f64 {
    let (tilt, sky) = match latitude < 0.0 {
        true => (-TILT, JANUARY),
        false => (TILT, JULY),
    };
    let (lat, tilt) = (latitude.to_radians(), tilt.to_radians());
    let turn = PI / 12.0 * (hour as f64 - 12.0);
    let (sl, cl, st, ct) = (lat.sine(), lat.cosine(), tilt.sine(), tilt.cosine());
    let up = sl * st + cl * ct * turn.cosine();
    if up <= 0.01 {
        return 0.0;
    }
    let straight = sky.0 * (-sky.1 / up).exponential();
    let level = straight * (up + sky.2);
    match facing {
        Facing::Up => level,
        Facing::To(way) => {
            let (north, east) = (cl * st - sl * ct * turn.cosine(), -ct * turn.sine());
            let way = way.to_radians();
            let there = (north * way.cosine() + east * way.sine()).max(0.0);
            straight * (there + sky.2 / 2.0) + level * BACK / 2.0
        }
    }
}

/// A room of the method: W/K of glass, of what is not, and of air; m² of floor.
struct Box5 {
    glass: f64,
    solid: f64,
    air: f64,
    area: f64,
}

impl Box5 {
    /// W of cooling at each hour that keep it at `COOLED`; `inside` and `sun` in W.
    fn day(&self, outside: &[f64; 24], inside: &[f64; 24], sun: &[f64; 24]) -> [f64; 24] {
        let (mass, faces) = (MASS * self.area, FACES * self.area);
        let (ms, is) = (TO_MASS * mass, TO_AIR * faces);
        let em = 1.0 / (1.0 / self.solid.max(1e-6) - 1.0 / ms).max(1e-6);
        let ve = self.air.max(1e-6);
        let one = 1.0 / (1.0 / ve + 1.0 / is);
        let two = one + self.glass;
        let three = 1.0 / (1.0 / two + 1.0 / ms);
        let holds = HOLDS * self.area;
        let mut before = COOLED;
        let mut out = [0.0; 24];
        for _ in 0..DAYS {
            for h in 0..24 {
                let t = outside[h];
                let falls = inside[h] / 2.0 + sun[h];
                let on_mass = mass / faces * falls;
                let on_face = (1.0 - mass / faces - self.glass / (TO_MASS * faces)) * falls;
                // the air and the mass after an hour, with so many W of cooling
                let with = |cool: f64| {
                    let air = inside[h] / 2.0 - cool;
                    let all = on_mass
                        + em * t
                        + three * (on_face + self.glass * t + one * (air / ve + t)) / two;
                    let half = f64::midpoint(three, em);
                    let after = (before * (holds - half) + all) / (holds + half);
                    let mean = f64::midpoint(before, after);
                    let face = (ms * mean + on_face + self.glass * t + one * (t + air / ve))
                        / (ms + self.glass + one);
                    ((is * face + ve * t + air) / (is + ve), after)
                };
                let (free, after) = with(0.0);
                let try_ = 10.0 * self.area;
                let cool = match free > COOLED {
                    true => try_ * (free - COOLED) / (free - with(try_).0).max(1e-9),
                    false => 0.0,
                };
                before = if cool > 0.0 { with(cool).1 } else { after };
                out[h] = cool;
            }
        }
        out
    }
}

/// What rooms people stay in need; `net` are m² between walls (`bimowl_homes::nets`). `None` without
/// `site hot` or a latitude.
pub fn cool(
    p: &Project,
    g: &Geometry,
    e: &Envelope,
    net: impl Fn(usize) -> f64,
) -> Option<Vec<Cool>> {
    let hot = p.site.hot?;
    let latitude = p.site.place?.latitude;
    let shade = |f: &Facing| match f {
        Facing::Up => SHADE.1,
        Facing::To(_) => SHADE.0,
    };
    let panes = panes(p, g, e);
    let looks = looks(p, g);
    let degrees: [f64; 24] = std::array::from_fn(|h| outside(hot, h));
    let mut out = Vec::new();
    // the air and the rooms are those of heating
    for n in need(p, g, e, 0.0, net).rooms {
        let ElementData::Space(s) = &p.elements[n.room].data else {
            continue;
        };
        if NOT.contains(&s.usage.as_str()) || n.area < 1.0 {
            continue;
        }
        let mut room = Box5 {
            glass: 0.0,
            solid: 0.0,
            air: AIR * n.volume * n.changes(),
            area: n.area,
        };
        // m² that take up sun, by where they look, with what of it comes in
        let mut dark: Vec<(Facing, f64)> = Vec::new();
        for l in &e.lines {
            let Ok((u, _)) = l.u else { continue };
            let glass = matches!(l.part, Part::Window | Part::Glass | Part::Door);
            for (i, _, m2) in l.each.iter().filter(|x| x.1 == n.room) {
                match l.part {
                    // the ground cools: not counted on
                    Part::Floor | Part::Buried => continue,
                    _ if glass => room.glass += m2 * u,
                    _ => room.solid += m2 * u,
                }
                let part = m2 * u * DARK / FACE;
                match l.part {
                    Part::Roof => dark.push((Facing::Up, part)),
                    Part::Wall => dark.extend(looks(*i).into_iter().map(|(f, s)| (f, part * s))),
                    _ => (),
                }
            }
        }
        let mine: Vec<_> = panes.iter().filter(|x| x.0 == n.room).collect();
        let falls = |h: usize, f: &Facing, m2: f64| clear(latitude, h, *f) * m2;
        let on_dark = |h: usize| dark.iter().map(|(f, m2)| falls(h, f, *m2)).sum::<f64>();
        let pane = |h: usize, x: &(usize, Facing, f64)| falls(h, &x.1, x.2) * shade(&x.1) * ASLANT;
        let sun =
            std::array::from_fn(|h| on_dark(h) + mine.iter().map(|x| pane(h, x)).sum::<f64>());
        let inside = std::array::from_fn(|h| people(&s.usage, h) * n.area);
        let hours = room.day(&degrees, &inside, &sun);
        let (h, watts) = peak(&hours);
        let warm = degrees[h] - COOLED;
        let mut brings = vec![
            (From::Faces, on_dark(h)),
            (From::Through, (room.glass + room.solid) * warm),
            (From::People, inside[h]),
            (From::Air, room.air * warm),
        ];
        for x in &mine {
            let w = pane(h, x);
            match brings.iter_mut().find(|b| b.0 == From::Sun(x.1)) {
                Some(b) => b.1 += w,
                None => brings.push((From::Sun(x.1), w)),
            }
        }
        let most = brings.into_iter().max_by(|a, b| a.1.total_cmp(&b.1));
        out.push(Cool {
            room: n.room,
            area: n.area,
            hours,
            most: most.filter(|_| watts > 0.0),
        });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// By hand at noon on 41 north: the sun 69.6 degrees high, 1085 exp(-0.207 / 0.937) straight.
    #[test]
    fn the_clear_day() {
        let straight = 1085.0 * (-0.207f64 / 0.9373).exponential();
        let level = straight * (0.9373 + 0.136);
        assert!((clear(41.0, 12, Facing::Up) - level).abs() < 0.5);
        // east in the morning is west in the afternoon
        let of = |h: usize, way: f64| clear(41.0, h, Facing::To(way));
        assert!((of(8, 90.0) - of(16, 270.0)).abs() < 1e-6);
        assert!(of(16, 270.0) > 600.0 && of(8, 270.0) < 150.0);
        assert_eq!(of(0, 180.0), 0.0);
        // south of the equator January is the hot month, and the sun is in the north
        assert!(clear(-34.0, 12, Facing::To(0.0)) > clear(-34.0, 12, Facing::To(180.0)));
        assert_eq!((outside(36.0, 15), outside(36.0, 3)), (36.0, 26.0));
    }

    /// In balance all that comes in has to go out: a day without a change, 30 outside, 10 W/K, 100 W.
    #[test]
    fn a_day_without_change_is_in_balance() {
        let room = Box5 {
            glass: 4.0,
            solid: 3.0,
            air: 3.0,
            area: 20.0,
        };
        let out = room.day(&[30.0; 24], &[100.0; 24], &[0.0; 24]);
        // faces are a little warmer than the air, so a little less comes in than 10 x 4 + 100
        assert!((130.0..=140.0).contains(&out[0]), "{}", out[0]);
        assert!((out[0] - out[23]).abs() < 1e-6);
        // sun at noon is held back: less than it brings, and later
        let mut sun = [0.0; 24];
        sun[12] = 1000.0;
        let day = room.day(&[26.0; 24], &[0.0; 24], &sun);
        assert!(day[12] < 700.0 && day[13] > 10.0, "{day:?}");
        assert!(day.iter().sum::<f64>() <= 1000.0);
    }
}
