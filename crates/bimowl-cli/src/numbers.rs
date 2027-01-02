// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What the reports of a model come to, a line each, under `test --final`: who has met a brief
//! need not ask for heat, light, sound and areas one by one to be sure. Only what lines of the
//! model ask for; whether it is enough is said by `check`.

use bimowl_areas::{ratio, sums};
use bimowl_brief::{Brief, Op, Subject, Unit, eval::Outcome, eval::row_matches};
use bimowl_core::model::{Kind, Project};
use bimowl_geom::Geometry;
use bimowl_qto::{Measure, Takeoff};
use bimowl_sides::{Names, Side, Tie};

/// Requirements with a limit that are told.
const MET: usize = 8;

/// `height 9.6 m (<= 10 m), …`: what is held against a limit, and how near to it.
pub fn met(b: &Brief, out: &[Outcome], p: &Project, g: &Geometry, t: &Takeoff) -> Option<String> {
    let limit = |op: &Op| !matches!(op, Op::Eq | Op::Ne);
    let measure = |s: &Subject| !matches!(s, Subject::Cost) && !matches!(s.unit(), Unit::None);
    let all: Vec<String> = (b.reqs.iter().zip(out))
        // what it costs stands in the line of the brief, and numbers of things are as they were drawn
        .filter(|(r, o)| o.pass && limit(&r.op) && measure(&r.subject))
        .map(|(r, o)| {
            let text = r.to_string();
            let subject = r.subject.to_string();
            let held = text.trim_start_matches("require ").strip_prefix(&subject);
            let also = also(&r.subject, p, g, t);
            format!(
                "{subject} {} ({}{also})",
                o.got,
                held.unwrap_or_default().trim()
            )
        })
        .collect();
    let more = match all.len().saturating_sub(MET) {
        0 => String::new(),
        n => format!(", … {n} more"),
    };
    let first = all[..all.len().min(MET)].join(", ");
    (!all.is_empty()).then(|| format!("measured: {first}{more}"))
}

/// What else one may take for the number: the ridge over the top level, and a room between its walls.
fn also(s: &Subject, p: &Project, g: &Geometry, t: &Takeoff) -> String {
    match s {
        Subject::Height => {
            let top = p.own_levels().next_back().map_or(0.0, |l| l.elevation);
            let roofs = g.items.iter().filter_map(|it| it.pitched.as_ref());
            let ridge = roofs.map(|r| r.highest()).fold(top, f64::max);
            match ridge > top + 300.0 {
                true => format!(
                    "; to the top level, the roof goes up to {:.1} m",
                    ridge / 1000.0
                ),
                false => String::new(),
            }
        }
        Subject::Sum(Kind::Space, f, Measure::Area) => {
            let rows = || t.outer(|x| x.kind == Kind::Space && row_matches(f, x));
            let sum = |m: Measure| rows().filter_map(|r| r.get(m)).sum::<f64>();
            let (drawn, net) = (sum(Measure::Area), sum(Measure::NetArea));
            match net > 0.0 && net < 0.99 * drawn {
                true => format!("; as drawn, between walls {net:.1} m2"),
                false => String::new(),
            }
        }
        _ => String::new(),
    }
}

pub fn of(p: &Project, g: &Geometry) -> Vec<String> {
    [
        areas(p, g),
        heat(p, g),
        cool(p, g),
        light(p, g),
        sound(p, g),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn areas(p: &Project, g: &Geometry) -> Option<String> {
    if p.ratio.is_empty() && p.quotas.is_empty() && p.site.pit.is_none() {
        return None;
    }
    let homes = bimowl_homes::homes(p, g);
    let sizes = bimowl_homes::measure(p, g, &homes);
    let levels = bimowl_areas::areas(p, g, &homes);
    let homes: Vec<_> = homes.into_iter().zip(sizes).collect();
    let counted = ratio::counted(p, &levels, &homes);
    let mut all: Vec<String> = Vec::new();
    if let Some(c) = &counted {
        all.push(format!("{:.1} m2 built", c.built));
        all.push(format!("{:.1} count for the floor ratio", c.counts));
    }
    let of = |name: &str, c: Option<sums::Count>| {
        c.map(|c| format!("{} {name} of {} asked", c.there, c.asked()))
    };
    all.extend(of("cars", sums::cars(p, g, &levels, &homes)));
    all.extend(of("trees", sums::trees(p, g)));
    all.extend(sums::dug(p, g).map(|d| format!("{:.0} m3 dug", d.cut)));
    (!all.is_empty()).then(|| format!("areas: {}", all.join(", ")))
}

fn heat(p: &Project, g: &Geometry) -> Option<String> {
    let at = p.site.cold?;
    let nets = bimowl_homes::nets(p, g, None);
    let e = bimowl_heat::envelope(p, g);
    let net = |i: usize| nets.get(&i).copied().unwrap_or(0.0);
    let mut h = bimowl_heat::need(p, g, &e, at, net);
    bimowl_heat::as_laid(&mut h, p, g);
    let n = h.rooms.len();
    let most = (h.rooms.iter()).max_by(|a, b| a.watts().total_cmp(&b.watts()))?;
    let has: f64 = h.rooms.iter().filter_map(|r| r.has).sum();
    let has = match has > 0.0 {
        true => format!(", radiators give {:.1}", has / 1000.0),
        false => String::new(),
    };
    let air = crate::heat::brought(p, g, at, bimowl_heat::WARM);
    let air = air.map_or(String::new(), |a| {
        format!(", {:.1} kW more for the air that ducts bring", a.1 / 1000.0)
    });
    Some(format!(
        "heat: {:.1} kW needed at {at} C in {n} rooms{has}{air}; most in {}, {:.0} W",
        h.watts() / 1000.0,
        p.elements[most.room].id(),
        most.watts()
    ))
}

fn cool(p: &Project, g: &Geometry) -> Option<String> {
    let hot = p.site.hot?;
    let nets = bimowl_homes::nets(p, g, None);
    let e = bimowl_heat::envelope(p, g);
    let net = |i: usize| nets.get(&i).copied().unwrap_or(0.0);
    let all = bimowl_heat::cool(p, g, &e, net)?;
    let most = (all.iter()).max_by(|a, b| a.peak().1.total_cmp(&b.peak().1))?;
    let (hour, watts) = most.peak();
    let has: f64 = all.iter().filter_map(|c| c.has).sum();
    let without = all.iter().filter(|c| c.has.is_none()).count();
    let has = match has > 0.0 {
        true if without > 0 => format!(", {:.1} kW of units, none in {without}", has / 1000.0),
        true => format!(", {:.1} kW of units", has / 1000.0),
        false => String::new(),
    };
    Some(format!(
        "cooling: {} rooms at {hot} C outside{has}; most in {}, {watts:.0} W at {hour}:00",
        all.len(),
        p.elements[most.room].id()
    ))
}

fn light(p: &Project, g: &Geometry) -> Option<String> {
    let rooms = bimowl_lux::rooms(p, g);
    // lamps nobody chose yet
    if rooms.is_empty() || rooms.iter().any(|r| r.plain > 0) {
        return None;
    }
    let low = (rooms.iter()).min_by(|a, b| a.lux().total_cmp(&b.lux()))?;
    Some(format!(
        "light: {} lights in {} rooms; least in {}, {:.0} lx",
        rooms.iter().map(|r| r.lights).sum::<u32>(),
        rooms.len(),
        p.elements[low.room].id(),
        low.lux()
    ))
}

fn sound(p: &Project, g: &Geometry) -> Option<String> {
    let t = bimowl_qto::takeoff(p, g);
    let (pairs, steps) = bimowl_sound::rooms(p, g, &t);
    let names = Names::of(p, g, &bimowl_homes::homes(p, g));
    let apart = |r: [usize; 2]| names.tie(r.map(Side::Room)) != Tie::One;
    let all = pairs.iter().filter(|x| apart(x.rooms));
    let all = all.filter_map(|x| Some((x.dnt(None)?, x.rooms)));
    let (db, [a, b]) = all.min_by(|a, b| a.0.total_cmp(&b.0))?;
    let loud = steps.iter().filter(|x| apart(x.rooms));
    let loud = loud.filter_map(|x| x.level()).max_by(f64::total_cmp);
    let loud = loud.map_or(String::new(), |l| format!("; steps {l:.0} dB at most"));
    let id = |i: usize| p.elements[i].id();
    Some(format!(
        "sound: {db:.0} dB at least between homes and others, {} | {}{loud}",
        id(a),
        id(b)
    ))
}
