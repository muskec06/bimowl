// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! W0583: a room whose radiators give less than it needs on the coldest day. W0578: what the envelope lets through against the `rule heat` lines of the model, or of a pack in the
//! climate of the site.

use crate::matter::{Stuff, of};
use crate::sizes::would;
use crate::{Envelope, From, Heat, Line, Part, envelope, need};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Kind, Layer, Mm, Project};
use bimowl_geom::Geometry;

/// Less than this is a material one insulates with, in W/mK.
const WARM: f64 = 0.07;
/// Less of a gap between rooms is no matter, in m².
const SMALL: f64 = 0.1;

impl Part {
    /// The word of a rule for it.
    pub fn rule(self) -> &'static str {
        match self {
            Part::Wall | Part::Buried => "wall",
            Part::Roof => "roof",
            Part::Floor | Part::Over => "floor",
            Part::Window | Part::Glass => "window",
            Part::Door => "door",
        }
    }
}

/// The most a line may let through: the rule that names its type before the one for all. A floor over
/// open air loses as a roof does: without a rule for its type it has the limit of roofs.
pub fn limit(p: &Project, l: &Line) -> Option<f64> {
    let lines = |part: &'static str| p.heat.iter().filter(move |r| r.part == part);
    let named = lines(l.part.rule()).find(|r| r.types.contains(&l.type_name));
    let all = |part| lines(part).find(|r| r.types.is_empty());
    let one = named.or_else(|| match l.part {
        Part::Over => all("roof").or_else(|| all("floor")),
        _ => all(l.part.rule()),
    });
    one.map(|r| r.max)
}

/// How thick a layer that conducts `by` makes up for what is missing to `max`, in steps of 10 mm.
pub fn missing(u: f64, max: f64, by: f64) -> Mm {
    ((1.0 / max - 1.0 / u) * by * 100.0 - 1e-9).ceil().max(0.0) * 10.0
}

/// What would do: more of what insulates it already, or a layer of its own.
fn hint(p: &Project, l: &Line, u: f64, from: &From, max: f64) -> String {
    let name = &l.type_name;
    let layers: &[Layer] = match l.part {
        Part::Wall | Part::Buried => p.types.wall.get(name).map_or(&[], |t| &t.layers),
        Part::Roof | Part::Floor | Part::Over => p.types.slab.get(name).map_or(&[], |t| &t.layers),
        _ => &[],
    };
    if *from == From::Own {
        return format!("a type with `u {max}` or less");
    }
    let warm = layers.iter().filter_map(|x| match of(p, &x.material) {
        Some(Stuff::Conducts(v)) if v < WARM && x.fill.is_none() => Some((x, v)),
        _ => None,
    });
    match warm.max_by(|a, b| a.0.total().total_cmp(&b.0.total())) {
        Some((x, v)) => {
            let all = x.total() + missing(u, max, v);
            format!(
                "{} {all} instead of {} in its layers",
                x.material,
                x.total()
            )
        }
        None => {
            let word = match l.part {
                Part::Wall => "wool",
                _ => "xps",
            };
            let v = match of(p, word) {
                Some(Stuff::Conducts(v)) => v,
                _ => 0.040,
            };
            format!("a layer more: {word} {}", missing(u, max, v))
        }
    }
}

pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let heaters = p.site.cold.is_some()
        && p.elements_of(Kind::Piece)
            .any(|e| e.type_name().is_some_and(|t| p.types.heats(t).is_some()));
    let floors = p.elements.iter().filter_map(|e| p.worn(e));
    let floors = p.site.cold.is_some() && floors.into_iter().any(|f| f.warm.is_some());
    let damp = crate::damp::suspect(p);
    let coolers = p.site.hot.is_some()
        && p.elements_of(Kind::Piece)
            .any(|e| e.type_name().is_some_and(|t| p.types.cools(t).is_some()));
    if p.heat.is_empty() && !heaters && !floors && !damp && !coolers {
        return Vec::new();
    }
    let e = envelope(p, g);
    let mut out = against(p, &e, origins);
    if damp {
        out.extend(crate::damp::warnings(p, &e, origins));
    }
    if coolers {
        out.extend(crate::cool::warnings(p, g, &e, origins));
    }
    if let (Some(at), true) = (p.site.cold, heaters || floors) {
        // a floor gives by its area
        let nets = floors.then(|| bimowl_homes::nets(p, g, None));
        let net = |i: usize| nets.as_ref().and_then(|n| n.get(&i).copied());
        let mut needs = need(p, g, &e, at, |i| net(i).unwrap_or(0.0));
        crate::warm::as_laid(&mut needs, p, g);
        out.extend(too_cold(p, g, &needs, origins));
    }
    out
}

/// W0583
fn too_cold(
    p: &Project,
    g: &Geometry,
    h: &Heat,
    origins: &[(String, u32, u32)],
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for n in &h.rooms {
        let (Some(has), needs) = (n.gives(), n.watts()) else {
            continue;
        };
        // half a per cent is no matter
        if has > needs * 0.995 {
            continue;
        }
        let (file, line, col) = origins.get(n.room).cloned().unwrap_or_default();
        let what = match (&n.floor, n.has) {
            (Some(_), Some(_)) => "radiators and a warm floor",
            (Some(_), None) => "a warm floor",
            _ => "radiators",
        };
        let msg = format!(
            "{} has {what} of {has:.0} W and needs {needs:.0} W at {} C outside, a first estimate",
            p.elements[n.room].name, h.at
        );
        let would = would(p, g, n).map_or("a larger one".into(), |w| w.0);
        let more = needs - has;
        let hint = match &n.floor {
            Some(f) if f.every > 100.0 => {
                format!("{more:.0} W more: a radiator beside it ({would}), or `warm 100`")
            }
            Some(_) => format!("{more:.0} W more: a radiator beside it ({would})"),
            None => format!("{more:.0} W more: {would}, or a type with its own `watts`"),
        };
        out.push(Diagnostic::warning(file, line, col, "W0583", msg).with_hint(hint));
    }
    out
}

/// A place that belongs to no room is air outside to the room over or under it: no matter of wool.
fn no_room(
    p: &Project,
    l: &Line,
    (room, m2): &(usize, f64),
    origins: &[(String, u32, u32)],
) -> Diagnostic {
    let way = if l.part == Part::Roof {
        "over"
    } else {
        "under"
    };
    let msg = format!(
        "{} has {m2:.1} m2 of {} {} with no room {way} it, inside the building, which count as air outside",
        p.elements[*room].id(),
        l.part.kind(),
        l.type_name
    );
    let hint = "a `space` in the gap, or the rooms beside it up to their walls";
    let (file, line, col) = origins.get(*room).cloned().unwrap_or_default();
    Diagnostic::warning(file, line, col, "W0578", msg).with_hint(hint)
}

fn against(p: &Project, e: &Envelope, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for l in &e.lines {
        let Some(max) = limit(p, l) else { continue };
        let Some(&first) = l.elements.first() else {
            continue;
        };
        let what = format!("{} {}", l.part.name(), l.type_name);
        let over = matches!(&l.u, Ok((u, from)) if *from != From::Usual && *u > max + 0.005);
        let gap: f64 = l.gaps.iter().map(|x| x.1).sum();
        if over && gap >= SMALL {
            out.extend(l.gaps.iter().map(|x| no_room(p, l, x, origins)));
            // the rest is as good as outside
            if l.area - gap < SMALL {
                continue;
            }
        }
        let area = if over { l.area - gap } else { l.area };
        let (msg, hint) = match &l.u {
            // nobody says how good it is
            Ok((_, From::Usual)) => continue,
            Ok((u, from)) if *u > max + 0.005 => (
                format!("{what} lets too much warmth through: U {u:.2} W/m2K, max {max}"),
                hint(p, l, *u, from, max),
            ),
            Ok(_) => continue,
            Err(word) => (
                format!(
                    "{what} cannot be held against its limit: nobody knows what {word} conducts"
                ),
                format!("conducts {word} 0.04 (W/mK), or `u` on the type"),
            ),
        };
        let msg = format!("{msg} ({area:.0} m2, first {})", p.elements[first].id());
        let by = p.by(&format!("heat {}", l.part.rule()), &l.type_name);
        let (file, line, col) = origins.get(first).cloned().unwrap_or_default();
        out.push(
            Diagnostic::warning(file, line, col, "W0578", msg).with_hint(format!("{hint}{by}")),
        );
    }
    out
}
