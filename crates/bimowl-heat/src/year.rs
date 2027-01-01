// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What heating a building takes in a year, month by month: what goes out at the mean degrees of the month
//! (`site months …`), less what sun, people and lamps bring, as far as that is of use. The way of EN ISO
//! 13790 for months, with the usual values of TABULA (docs/HEAT.md). A first estimate, no certificate (D-009).

use crate::{Envelope, Part, need};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Point2, Project};
use bimowl_geom::{Geometry, Item, Profile, outward};
use bimowl_qto::Measure;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

pub const LONG: [f64; 12] = [
    31.0, 28.0, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0,
];
/// Days of the year whose sun is that of the mean of the month (Klein).
const MIDDLE: [f64; 12] = [
    17.0, 47.0, 75.0, 105.0, 135.0, 162.0, 198.0, 228.0, 258.0, 288.0, 318.0, 344.0,
];
/// Of the sun on a pane so much passes: a double pane with a coating, if its type says no `g`.
pub const PASSES: f64 = 0.6;
/// What is left of it beside trees, reveals and curtains, on an upright pane and on a flat one, and for sun
/// that comes aslant.
pub const SHADE: (f64, f64) = (0.6, 0.8);
pub const ASLANT: f64 = 0.9;
/// W/m² of people, lamps and machines.
pub const PEOPLE: f64 = 3.0;
/// Wh/m²K that floors and walls hold.
pub const HOLDS: f64 = 45.0;
/// How much of what comes in is of use, by hours that a building keeps its warmth: 1 + hours/15.
const KEEPS: (f64, f64) = (1.0, 15.0);
/// Of the sun the ground throws back so much.
const GROUND: f64 = 0.2;

/// Where a pane looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Facing {
    /// Upright, degrees clockwise from true north.
    To(f64),
    Up,
}

/// kWh of a month.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Month {
    pub at: f64,
    pub lost: f64,
    pub sun: f64,
    pub people: f64,
    /// Share of both that is of use.
    pub of_use: f64,
}

impl Month {
    pub fn needs(&self) -> f64 {
        (self.lost - self.of_use * (self.sun + self.people)).max(0.0)
    }
}

/// Of a building or a home.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Year {
    /// m² between walls of its heated rooms.
    pub area: f64,
    pub months: [Month; 12],
    /// kWh by what they go through, the most first; `None` is air.
    pub through: Vec<(Option<Part>, f64)>,
    /// Hours it keeps its warmth.
    pub hours: f64,
}

impl Year {
    pub fn needs(&self) -> f64 {
        self.months.iter().map(Month::needs).sum()
    }
}

/// Share of the gains that is of use: `by` is gains over losses, `hours` how long the building keeps its warmth.
fn of_use(by: f64, a: f64) -> f64 {
    if by <= 0.0 {
        return 1.0;
    }
    if (by - 1.0).abs() < 1e-6 {
        return a / (a + 1.0);
    }
    let up = |x: f64| (x * by.logarithm()).exponential();
    (1.0 - up(a)) / (1.0 - up(a + 1.0))
}

/// Where the sun goes on a middling day of a month: sine and cosine of the latitude and of its tilt, and half of
/// the day as an angle.
fn way_of(latitude: f64, month: usize) -> ([f64; 4], f64) {
    let day = MIDDLE[month];
    let tilt = (23.45 * (TAU * (284.0 + day) / 365.0).sine()).to_radians();
    let lat = latitude.clamp(-66.0, 66.0).to_radians();
    let (sl, cl, st, ct) = (lat.sine(), lat.cosine(), tilt.sine(), tilt.cosine());
    let half = FRAC_PI_2 - (-sl * st / (cl * ct)).clamp(-1.0, 1.0).arcsine();
    ([sl, cl, st, ct], half)
}

/// The share of `flat` kWh/m² of a month that comes from the sky and not straight from the sun.
fn from_sky(([sl, cl, st, ct], half): ([f64; 4], f64), month: usize, flat: f64) -> f64 {
    let above = 24.0 / PI
        * 1.367
        * (1.0 + 0.033 * (TAU * MIDDLE[month] / 365.0).cosine())
        * (cl * ct * half.sine() + half * sl * st);
    let clear = flat / LONG[month] / above.max(1e-9);
    let more = half.to_degrees() - 90.0;
    let sky = 0.775 + 0.00653 * more
        - (0.505 + 0.00455 * more) * (115.0 * clear.min(0.8) - 103.0).to_radians().cosine();
    sky.clamp(0.1, 1.0)
}

/// W/m² that come from the sky on level ground on a middling day of a month of which `flat` kWh/m² fall, so
/// many `hours` after midnight by the sun: as high as the sun goes (Liu and Jordan).
pub fn sky_at(latitude: f64, month: usize, flat: f64, hours: f64) -> f64 {
    let path = way_of(latitude, month);
    let ([sl, cl, st, ct], half) = path;
    let all = 24.0 / PI * (cl * ct * half.sine() + half * sl * st);
    let up = sl * st + cl * ct * ((hours - 12.0) / 12.0 * PI).cosine();
    let day = flat * 1000.0 / LONG[month] * from_sky(path, month, flat);
    day * up.max(0.0) / all.max(1e-9)
}

/// kWh/m² of a month on a pane, of `flat` that fall on level ground: what comes straight, by where the sun
/// goes that day; what comes from the sky, equal from all of it (Liu and Jordan; the share of the sky after
/// Collares-Pereira and Rabl); what the ground throws back.
pub fn sun_on(latitude: f64, month: usize, flat: f64, facing: Facing) -> f64 {
    let Facing::To(way) = facing else {
        return flat;
    };
    let path = way_of(latitude, month);
    let ([sl, cl, st, ct], half) = path;
    let sky = from_sky(path, month, flat);
    // from south, westward
    let turn = (way - 180.0).to_radians();
    let (on, down) = (0..360).fold((0.0, 0.0), |(on, down), i| {
        let t = half * ((f64::from(i) + 0.5) / 180.0 - 1.0);
        let up = sl * st + cl * ct * t.cosine();
        let there = (cl * -st + sl * ct * t.cosine()) * turn.cosine() + ct * t.sine() * turn.sine();
        (on + there.max(0.0), down + up.max(0.0))
    });
    flat * ((1.0 - sky) * on / down.max(1e-9) + sky / 2.0 + GROUND / 2.0)
}

fn middle(it: &Item) -> Option<Point2> {
    let Profile::Polygon { outer, .. } = &it.solids.first()?.profile else {
        return None;
    };
    let n = outer.len().max(1) as f64;
    let sum = outer.iter().fold((0.0, 0.0), |a, q| (a.0 + q.x, a.1 + q.y));
    Some(Point2::new(sum.0 / n, sum.1 / n))
}

/// Outer glass: the room behind it, where it looks, m² of panes times how much of the sun they let pass.
pub(crate) type Pane = (usize, Facing, f64);

/// Where each wall, window and door of the outside looks, with the share of it that does: a round wall looks
/// to many sides. What is in no wall lies on a roof.
pub fn looks<'a>(p: &'a Project, g: &'a Geometry) -> impl Fn(usize) -> Vec<(Facing, f64)> + 'a {
    let north = p.site.place.map_or(0.0, |x| x.north);
    let mut walls = HashMap::new();
    for (i, left) in outward(p, g).into_iter().enumerate() {
        let x = &p.elements[i];
        if let (ElementData::Wall(w), Some(left)) = (&x.data, left)
            && let Some(line) = p.wall_track(&w.path)
        {
            walls.insert((x.level.as_str(), x.name.as_str()), (line, left));
        }
    }
    move |i: usize| {
        let x = &p.elements[i];
        let wall = match &x.data {
            ElementData::Door(d) => &d.wall,
            ElementData::Window(w) => &w.wall,
            _ => &x.name,
        };
        let Some((line, left)) = walls.get(&(x.level.as_str(), wall.as_str())) else {
            return vec![(Facing::Up, 1.0)];
        };
        let to = |d: Point2| {
            let (x, y) = if *left { (-d.y, d.x) } else { (d.y, -d.x) };
            Facing::To((x.arctangent2(y).to_degrees() - north).rem_euclid(360.0))
        };
        if x.kind() != Kind::Wall {
            let u = middle(&g.items[i]).map(|q| line.local(q).0);
            let d = line.at(u.unwrap_or(line.length() / 2.0), 0.0).1;
            return vec![(to(d), 1.0)];
        }
        let turns = line.points();
        let long = |q: &[Point2]| (q[1].x - q[0].x).hypotenuse(q[1].y - q[0].y);
        let all: f64 = turns.windows(2).map(long).sum();
        (turns.windows(2))
            .map(|q| {
                let d = Point2::new(q[1].x - q[0].x, q[1].y - q[0].y);
                (to(d), long(q) / all.max(1e-9))
            })
            .collect()
    }
}

pub(crate) fn panes(p: &Project, g: &Geometry, e: &Envelope) -> Vec<Pane> {
    let looks = looks(p, g);
    let rows = bimowl_qto::takeoff(p, g).rows;
    let rows: BTreeMap<String, _> = rows.iter().map(|r| (r.id.to_string(), r)).collect();
    let mut out = Vec::new();
    for l in &e.lines {
        if !matches!(l.part, Part::Window | Part::Glass | Part::Door) {
            continue;
        }
        let own = p.types.passes.get(&(l.part.kind(), l.type_name.clone()));
        for (i, room, area) in &l.each {
            let Some(row) = rows.get(&p.elements[*i].id().to_string()) else {
                continue;
            };
            let all = row.get(Measure::Area).or(row.get(Measure::NetSideArea));
            let glass = row.get(Measure::GlassArea).unwrap_or(0.0) / all.unwrap_or(0.0).max(1e-9);
            if glass > 0.0 {
                let lets = area * glass.min(1.0) * own.unwrap_or(&PASSES);
                out.extend(
                    looks(*i)
                        .into_iter()
                        .map(|(to, share)| (*room, to, lets * share)),
                );
            }
        }
    }
    out
}

/// What a whole building needs, and each of `homes` for itself; `net` are m² between walls. `None` without
/// `site months`. No sun counts without `site sun` and a latitude.
pub fn year(
    p: &Project,
    g: &Geometry,
    e: &Envelope,
    net: impl Fn(usize) -> f64,
    homes: &[Vec<usize>],
) -> Option<(Year, Vec<Year>)> {
    let at = p.site.months?;
    let sun = p.site.sun.zip(p.site.place);
    let panes = panes(p, g, e);
    let months: Vec<_> = at.iter().map(|t| need(p, g, e, *t, &net)).collect();
    // kWh that fall on a pane of 1 m² in each month
    let mut on: Vec<(Facing, [f64; 12])> = Vec::new();
    for (_, facing, _) in &panes {
        if let Some((sun, place)) = &sun
            && !on.iter().any(|o| o.0 == *facing)
        {
            let of = |m: usize| sun_on(place.latitude, m, sun[m], *facing);
            on.push((*facing, std::array::from_fn(of)));
        }
    }
    let of = |rooms: Option<&[usize]>| {
        let own = |r: usize| rooms.is_none_or(|v| v.contains(&r));
        let mut y = Year::default();
        let mut air = 0.0;
        for (m, h) in months.iter().enumerate() {
            let hours = LONG[m] * 24.0 / 1000.0;
            let mine = || h.rooms.iter().filter(|n| own(n.room));
            let area: f64 = mine().map(|n| n.area).sum();
            y.area = area;
            y.months[m].at = h.at;
            y.months[m].lost = mine().map(crate::Need::watts).sum::<f64>() * hours;
            y.months[m].people = area * PEOPLE * hours;
            air += mine().map(|n| n.air).sum::<f64>() * hours;
        }
        for (_, facing, m2) in panes.iter().filter(|x| own(x.0)) {
            let shade = match facing {
                Facing::Up => SHADE.1,
                Facing::To(_) => SHADE.0,
            };
            let falls = on.iter().find(|o| o.0 == *facing);
            for (m, x) in falls.iter().flat_map(|o| o.1.iter().enumerate()) {
                y.months[m].sun += x * m2 * shade * ASLANT;
            }
        }
        // at the coldest of the months: what all of it lets through for a degree
        let coldest = months.iter().min_by(|a, b| a.at.total_cmp(&b.at))?;
        let (mut lets, mut seen) = (0.0, BTreeSet::new());
        for n in coldest.rooms.iter().filter(|n| own(n.room)) {
            lets += n.watts() / (n.inside - coldest.at).max(1.0);
            seen.insert(n.room);
        }
        y.hours = HOLDS * y.area / lets.max(1e-9);
        let a = KEEPS.0 + y.hours / KEEPS.1;
        for m in &mut y.months {
            m.of_use = match m.lost > 0.0 {
                true => of_use((m.sun + m.people) / m.lost, a),
                false => 0.0,
            };
        }
        y.through = through(e, &months, &seen);
        y.through.push((None, air));
        y.through.sort_by(|a, b| b.1.total_cmp(&a.1));
        Some(y)
    };
    let each = homes.iter().filter_map(|h| of(Some(h))).collect();
    Some((of(None)?, each))
}

/// kWh of a year through each part of the envelope before those rooms.
fn through(
    e: &Envelope,
    months: &[crate::Heat],
    rooms: &BTreeSet<usize>,
) -> Vec<(Option<Part>, f64)> {
    let mut all: BTreeMap<Part, f64> = BTreeMap::new();
    for (m, h) in months.iter().enumerate() {
        let hours = LONG[m] * 24.0 / 1000.0;
        for n in h.rooms.iter().filter(|n| rooms.contains(&n.room)) {
            for l in &e.lines {
                let Some((_, m2)) = l.rooms.iter().find(|r| r.0 == n.room) else {
                    continue;
                };
                let there = match l.part {
                    Part::Floor | Part::Buried => crate::GROUND.max(h.at),
                    _ => h.at,
                };
                let u = l.u.as_ref().map_or(0.0, |u| u.0);
                *all.entry(l.part).or_default() += m2 * u * (n.inside - there).max(0.0) * hours;
            }
        }
    }
    all.into_iter().map(|(part, v)| (Some(part), v)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example worked out in the method of TABULA (block of 1958 to 1968): gains of 0.162 of the losses, 19
    /// hours, there with the 0.8 and 30 h of a whole season.
    #[test]
    fn as_much_is_of_use_as_in_the_example() {
        let share = of_use(0.162, 0.8 + 19.0 / 30.0);
        assert!((share - 0.94).abs() < 0.005, "{share}");
        assert!((of_use(1.0, 2.0) - 2.0 / 3.0).abs() < 1e-12);
        assert!((of_use(1.0001, 2.0) - 2.0 / 3.0).abs() < 1e-3);
        assert!(of_use(4.0, 5.0) < 0.26 && of_use(0.0, 2.0) == 1.0);
    }

    /// South has most in winter, east as much as west, the north side only what the sky and the ground send.
    #[test]
    fn the_sun_on_a_wall() {
        let on = |m: usize, way: f64| sun_on(51.0, m, 100.0, Facing::To(way));
        let near = |a: f64, b: f64| assert!((a / b - 1.0).abs() < 0.01, "{a} {b}");
        near(on(4, 90.0), on(4, 270.0));
        assert!(on(0, 180.0) > 200.0 && on(5, 180.0) < 60.0);
        assert!(on(0, 0.0) < 50.0);
        // south of the equator the north side has it
        let there = sun_on(-51.0, 0, 100.0, Facing::To(0.0));
        assert!((there / on(6, 180.0) - 1.0).abs() < 0.1, "{there}");
        assert!(sun_on(51.0, 3, 100.0, Facing::Up) == 100.0);
    }
}
