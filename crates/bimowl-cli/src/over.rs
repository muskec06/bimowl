// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What hangs over the rooms, in words: the note of `check` and the line of `show`.

use bimowl_ceilings::{Over, Sort};
use bimowl_core::model::{ElementData, Project};

/// So many rooms are named.
const MOST: usize = 8;

fn usage(p: &Project, o: &Over) -> String {
    match &p.elements[o.room].data {
        ElementData::Space(s) => s.usage.clone(),
        _ => String::new(),
    }
}

/// Uses of rooms where pipes and ducts hang in sight as a matter of course.
const WORKS: [&str; 5] = ["plant", "service", "store", "garage", "parking"];

/// A line that names rooms in which waste pipes or ducts hang in sight; no warning, one may like them.
pub fn seen(p: &Project, all: &[Over]) -> Option<String> {
    // those a ceiling can hide, and those that would get too low; one for each use and drop
    let mut rooms: [Vec<(String, String)>; 2] = Default::default();
    let mut told: Vec<(String, String)> = Vec::new();
    let (mut waste, mut ducts) = (false, false);
    let works = |o: &&Over| WORKS.contains(&usage(p, o).as_str());
    for o in all.iter().filter(|o| o.bare() && !works(o)) {
        let long = || o.found().map(|t| t.long).sum::<f64>() / 1000.0;
        let more = bimowl_ceilings::words(o).unwrap_or_else(|| format!("{:.1} m", long()));
        // levels are often alike
        let one = (usage(p, o), more.clone());
        if told.contains(&one) {
            continue;
        }
        told.push(one);
        for t in o.found() {
            waste |= t.sort == Sort::Waste;
            ducts |= t.sort == Sort::Duct;
        }
        rooms[usize::from(o.low() && o.strip.is_none())]
            .push((p.elements[o.room].id().to_string(), more));
    }
    let list = |v: &[(String, String)]| {
        let more = match v.len().saturating_sub(MOST) {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        let all = v
            .iter()
            .take(MOST)
            .map(|(id, what)| format!("{id} ({what})"));
        format!("{}{more}", all.collect::<Vec<_>>().join(", "))
    };
    let mut said = Vec::new();
    if !rooms[0].is_empty() {
        said.push(format!(
            "in {}: `finish <use> … ceiling board` with that hides them",
            list(&rooms[0])
        ));
    }
    if !rooms[1].is_empty() {
        // a duct can go another way, a waste pipe of the room above can not
        let why = match waste {
            true => {
                "`bimowl furnish <model> <wet room above> --pipes` looks for other places of its pieces or a shaft for it"
            }
            false => "a shaft nearer",
        };
        said.push(format!(
            "in {}, too low for a ceiling (rule room height): {why}",
            list(&rooms[1])
        ));
    }
    let what = match (waste, ducts) {
        (true, true) => "waste pipes and ducts",
        (false, _) => "ducts",
        _ => "waste pipes",
    };
    (!said.is_empty()).then(|| format!("note: {what} hang in sight {}", said.join("; ")))
}

/// `over it, mm under the slab: beam B40 300, extract-100 450 (under B40); drop 450 hides all but beams, 2350 mm are left`
pub fn line(o: &Over) -> String {
    let of = |t: &bimowl_ceilings::Thing| {
        let name = match t.sort {
            Sort::Beam | Sort::Waste if !t.name.starts_with(t.sort.word()) => {
                format!("{} {}", t.sort.word(), t.name)
            }
            _ => t.name.clone(),
        };
        let under = o.under.iter().find(|u| u.duct == t.name);
        let under = under.map_or(String::new(), |u| format!(" (under {})", u.what));
        format!("{name} {:.0}{under}", t.low)
    };
    let things: Vec<String> = o.things.iter().map(of).collect();
    let mut said = format!("over it, mm under the slab: {}", things.join(", "));
    if o.needs > 0.0 {
        let has = match o.has {
            Some(h) if h + 0.5 >= o.needs => {
                format!("its ceiling hangs {h:.0} and hides all but beams")
            }
            Some(h) => format!(
                "its ceiling hangs {h:.0}, drop {:.0} hides all but beams",
                o.needs
            ),
            None => format!("drop {:.0} hides all but beams", o.needs),
        };
        let left = o.high - o.has.unwrap_or_default().max(o.needs);
        let min = match (o.low(), o.may) {
            (true, Some(m)) => format!(", too low (min {:.0})", o.high - m),
            _ => String::new(),
        };
        said += &format!("; {has}, {left:.0} mm are left{min}");
        if let (false, true, Some(what)) =
            (o.hidden(), o.strip.is_some(), bimowl_ceilings::words(o))
        {
            said += &format!("; a strip along one wall would do: `{what}`");
        }
    }
    said
}
