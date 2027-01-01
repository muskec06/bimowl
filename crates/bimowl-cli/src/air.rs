// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl air`: how the rooms a rule speaks of get their air.

use crate::load;
use bimowl_air::Sort;
use bimowl_air::{Room, Ways};
use bimowl_core::model::{ElementData, Project};
use bimowl_geom::Geometry;
use std::process::ExitCode;

/// How far a ceiling hangs that hides all over a room.
use bimowl_pipes::Drops;

/// So many rooms of a level are told one by one.
const SHOWN: usize = 12;

fn usage(p: &Project, r: &Room) -> String {
    match &p.elements[r.room].data {
        ElementData::Space(s) => s.usage.clone(),
        _ => String::new(),
    }
}

/// `0.56 m2 of window`, `shaft vent, 40 m3/h`, `no air`.
fn way(p: &Project, r: &Room) -> String {
    let amount = r.extract.map_or(String::new(), |m| format!(", {m} m3/h"));
    match (r.aired(), r.duct, r.riser()) {
        (true, ..) => format!("{:.2} m2 of window", r.window),
        (_, Some(d), _) => format!("duct {}{amount}", p.elements[d].name),
        (_, _, Some((s, far))) if far < 500.0 => format!("shaft {}{amount}", p.shafts[s].name),
        (_, _, Some((s, far))) => {
            format!(
                "shaft {}, {:.1} m away{amount}",
                p.shafts[s].name,
                far / 1000.0
            )
        }
        _ if r.shaft.is_some() => "no air: its shaft is too far".into(),
        _ if r.window > 0.0 => format!("only {:.2} m2 of window", r.window),
        _ => "no air".into(),
    }
}

/// `D100`, or `no size` for more than the largest takes.
fn size(w: &Ways, flow: f64) -> String {
    w.size(flow)
        .map_or("no size".into(), |d| format!("D{d:.0}"))
}

/// The ducts of a level to one shaft: `to vent: 12.4 m, D100 to D125, longest 6.1 m; under the slab of hall 175 mm`.
fn ducts(p: &Project, g: &Geometry, w: &Ways, f: &bimowl_air::Floor, drops: &Drops) -> String {
    let metres: f64 = f.legs.iter().map(bimowl_air::Leg::length).sum::<f64>() / 1000.0;
    let flow = |pick: fn(f64, f64) -> f64| f.legs.iter().map(|l| l.flow).reduce(pick);
    let (Some(least), Some(most)) = (flow(f64::min), flow(f64::max)) else {
        let to = match f.sort {
            Sort::Supply => "from",
            _ => "to",
        };
        return format!("{to} {}: no way", p.shafts[f.shaft].name);
    };
    let sizes = match (size(w, least), size(w, most)) {
        (a, b) if a == b => a,
        (a, b) => format!("{a} to {b}"),
    };
    let far = f.from.iter().filter_map(|x| x.1).reduce(f64::max);
    // on the level of a unit without rooms of its own it is the way for the others
    let far = far.map_or("for the other levels".to_string(), |v| {
        format!("the longest way {:.1} m", v / 1000.0)
    });
    // the same use needs one word: the most that any room of it needs
    let mut under: Vec<(String, f64)> = Vec::new();
    for x in bimowl_air::passed(p, g, w, f) {
        let ElementData::Space(s) = &p.elements[x.room].data else {
            continue;
        };
        let needs = drops.get(&x.room).map_or(x.needs, |d| d.0.max(x.needs));
        match under.iter_mut().find(|u| u.0 == s.usage) {
            Some(u) => u.1 = u.1.max(needs),
            None => under.push((s.usage.clone(), needs)),
        }
    }
    let under: Vec<String> = under
        .iter()
        .map(|u| format!("{} {:.0}", u.0, u.1))
        .collect();
    let to = match f.sort {
        Sort::Extract => "to",
        Sort::Supply => "brought from",
        Sort::Back => "back to",
    };
    format!(
        "{to} {}: {metres:.1} m of {sizes}, {far}; mm needed under the slab: {}",
        p.shafts[f.shaft].name,
        under.join(", ")
    )
}

fn stacks(p: &Project, w: &Ways) -> Vec<String> {
    let fans = bimowl_air::fans(p, w);
    let one = |s: &bimowl_air::Stack| {
        // a size and the level it begins on
        let mut steps: Vec<(String, &str)> = Vec::new();
        for (level, _, flow) in &s.up {
            let d = size(w, *flow);
            if steps.last().is_none_or(|x| x.0 != d) {
                steps.push((d, level));
            }
        }
        let steps: Vec<String> = steps
            .iter()
            .map(|x| format!("{} from {}", x.0, x.1))
            .collect();
        let last = s.up.last().map_or("", |u| &u.0);
        let name = &p.shafts[s.shaft].name;
        let fan = fans.iter().find(|f| f.shaft == s.shaft && f.sort == s.sort);
        let fan = fan.map_or(String::new(), |f| {
            let room = p.elements[f.room].id();
            let (pa, w) = (f.all(), f.watts());
            format!("; a fan of {pa:.0} Pa and {w:.0} W, most for {room}")
        });
        let flow = s.total;
        let way = match (s.sort, s.unit) {
            (Sort::Extract, _) => format!("out over {last}"),
            (Sort::Supply, Some(u)) => format!("brought by {}", p.elements[u].id()),
            (Sort::Back, Some(u)) => format!("back to {}", p.elements[u].id()),
            _ => format!("brought from over {last}"),
        };
        let steps = match steps.is_empty() {
            true => String::new(),
            false => format!(", {}", steps.join(", ")),
        };
        Some(format!("{name}: {flow:.0} m3/h {way}{steps}{fan}"))
    };
    w.stacks.iter().filter_map(one).collect()
}

fn kind(sort: Sort) -> &'static str {
    match sort {
        Sort::Extract => "",
        Sort::Supply => "\"supply\":true,",
        Sort::Back => "\"return\":true,",
    }
}

fn json_ways(p: &Project, w: &Ways) -> String {
    let floor = |f: &bimowl_air::Floor| {
        let legs = f.legs.iter().map(|l| {
            let d = w.size(l.flow).unwrap_or(0.0);
            format!("[{},{},{},{},{},{d}]", l.a.x, l.a.y, l.b.x, l.b.y, l.flow)
        });
        let legs: Vec<String> = legs.collect();
        format!(
            "{{\"shaft\":\"{}\",\"level\":\"{}\",{}\"legs\":[{}]}}",
            p.shafts[f.shaft].name,
            f.level,
            kind(f.sort),
            legs.join(",")
        )
    };
    let fans = bimowl_air::fans(p, w);
    let stack = |s: &bimowl_air::Stack| {
        let up = s.up.iter().map(|(level, high, flow)| {
            let d = w.size(*flow).unwrap_or(0.0);
            format!("[\"{level}\",{high},{flow},{d}]")
        });
        let up: Vec<String> = up.collect();
        let fan = fans.iter().find(|f| f.shaft == s.shaft && f.sort == s.sort);
        let fan = fan.map_or(String::new(), |f| {
            let room = p.elements[f.room].id();
            format!(
                ",\"fan\":{{\"m3/h\":{},\"Pa\":{:.1},\"W\":{:.1},\"ducts_Pa\":{:.1},\"stack_Pa\":{:.1},\"to\":\"{room}\"}}",
                f.flow,
                f.all(),
                f.watts(),
                f.ducts,
                f.stack
            )
        });
        format!(
            "{{\"shaft\":\"{}\",{}\"up\":[{}]{fan}}}",
            p.shafts[s.shaft].name,
            kind(s.sort),
            up.join(",")
        )
    };
    let floors: Vec<String> = w.floors.iter().map(floor).collect();
    let stacks: Vec<String> = w.stacks.iter().map(stack).collect();
    format!(
        "\"ducts\":[{}],\"stacks\":[{}]",
        floors.join(",\n"),
        stacks.join(",\n")
    )
}

fn json(p: &Project, rooms: &[Room], w: &Ways) -> String {
    let num = |v: Option<f64>| v.map_or("null".into(), |v| v.to_string());
    let one = |r: &Room| {
        let duct = r
            .duct
            .map_or("null".into(), |i| format!("\"{}\"", p.elements[i].id()));
        let shaft = r
            .shaft
            .map_or("null".into(), |i| format!("\"{}\"", p.shafts[i.0].name));
        format!(
            "{{\"room\":\"{}\",\"window\":{:.3},\"least\":{},\"extract\":{},\"duct\":{duct},\"shaft\":{shaft},\"air\":{}}}",
            p.elements[r.room].id(),
            r.window,
            num(r.least),
            num(r.extract),
            !r.stale()
        )
    };
    let all: Vec<String> = rooms.iter().map(one).collect();
    format!("{{\"rooms\":[{}],\n{}}}", all.join(",\n"), json_ways(p, w))
}

/// The air of rooms in one line for `test --final`, where a rule asks for any.
pub fn told(p: &Project, g: &Geometry) -> Option<String> {
    let rooms = bimowl_air::rooms(p, g);
    if rooms.is_empty() {
        return None;
    }
    let w = bimowl_air::ways(p, g);
    let far = w.floors.iter();
    let far = far.flat_map(|f| f.from.iter().filter_map(|x| Some((x.1?, f.shaft))));
    let far = far.reduce(|a, b| if b.0 > a.0 { b } else { a });
    let far = far.map_or(String::new(), |(long, s)| {
        format!(
            ", the longest way {:.1} m to {}",
            long / 1000.0,
            p.shafts[s].name
        )
    });
    Some(format!(
        "air: {} rooms, {} without{far}",
        rooms.len(),
        rooms.iter().filter(|r| r.stale()).count()
    ))
}

pub fn run(path: &str, as_json: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let rooms = bimowl_air::rooms(&p, &g);
    let w = bimowl_air::ways(&p, &g);
    if as_json {
        println!("{}", json(&p, &rooms, &w));
        return ExitCode::SUCCESS;
    }
    if rooms.is_empty() && w.floors.is_empty() {
        println!(
            "{}: no rule for the air of rooms\n  hint: rule room window min 0.09 for bath, wc; rule room extract min 40 for bath; or a pack (`bimowl rules`)",
            p.name
        );
        return ExitCode::SUCCESS;
    }
    let stale = rooms.iter().filter(|r| r.stale()).count();
    let extract: f64 = (rooms.iter())
        .filter(|r| !r.aired() && !r.stale())
        .filter_map(|r| r.extract)
        .sum();
    let more = match extract > 0.0 {
        true => format!(", {extract} m3/h of extract"),
        false => String::new(),
    };
    let supply: f64 = (w.stacks.iter())
        .filter(|s| s.sort == Sort::Supply)
        .map(|s| s.total)
        .sum();
    let more = match supply > 0.0 {
        true => format!("{more}, {} m3/h of supply", bimowl_services::say(supply)),
        false => more,
    };
    let fed: usize = (w.floors.iter().filter(|f| f.sort == Sort::Supply))
        .map(|f| f.from.len())
        .sum();
    println!(
        "{}: {} rooms, {stale} without air{more}",
        p.name,
        rooms.len() + fed
    );
    let drops = bimowl_ceilings::drops(&bimowl_ceilings::over(&p, &g));
    // levels are often alike: the same lines once
    let mut told: Vec<(Vec<&str>, Vec<String>, Vec<String>)> = Vec::new();
    for l in &p.levels {
        let here = rooms.iter().filter(|r| p.elements[r.room].level == l.name);
        let lines: Vec<String> = here
            .map(|r| {
                format!(
                    "{} ({}): {}",
                    p.elements[r.room].name,
                    usage(&p, r),
                    way(&p, r)
                )
            })
            .collect();
        let to = w.floors.iter().filter(|f| f.level == l.name);
        let to: Vec<String> = to.map(|f| ducts(&p, &g, &w, f, &drops)).collect();
        if lines.is_empty() && to.is_empty() {
            continue;
        }
        match told.iter_mut().find(|t| t.1 == lines && t.2 == to) {
            Some(t) => t.0.push(&l.name),
            None => told.push((vec![&l.name], lines, to)),
        }
    }
    for (levels, lines, to) in &told {
        let more = match levels.len() {
            1 => String::new(),
            n => format!(" and {} more like it", n - 1),
        };
        println!("{}{more}", levels[0]);
        for l in lines.iter().take(SHOWN) {
            println!("  {l}");
        }
        if lines.len() > SHOWN {
            println!("  … {} more (--json has all)", lines.len() - SHOWN);
        }
        for l in to {
            println!("  {l}");
        }
    }
    for l in stacks(&p, &w) {
        println!("{l}");
    }
    println!(
        "note: a window is one to the open air, a door too; ducts are sized by {} m/s alone, without beams or noise; fans are a first estimate (docs/PIPES.md)",
        w.speed
    );
    ExitCode::SUCCESS
}

/// `--shaft`: a place for one, for all rooms without air.
pub fn shaft(path: &str, write: bool) -> ExitCode {
    if load::refuse_ifc("air --shaft", path) {
        return ExitCode::from(1);
    }
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let (found, stale, tried) = crate::places::air(path, &p, &g, &m.origins);
    if stale == 0 {
        println!("air: no room without air that `rule room window|extract` names");
        return ExitCode::SUCCESS;
    }
    if found.is_empty() {
        println!(
            "air: {stale} rooms without air; {tried} free places by their walls were tried and none does\n  hint: a shaft from another room near them, or move what stands in the way"
        );
        return ExitCode::from(1);
    }
    println!(
        "air: {stale} rooms without air; the best of {tried} free places by their walls for a shaft:"
    );
    for f in &found {
        println!("{}", f.line);
        let takes = f.takes.iter().map(|(r, m2)| format!("{m2:.2} m2 of {r}"));
        let more = match f.left {
            0 => String::new(),
            n => format!("; {n} rooms still have no air"),
        };
        println!(
            "  the longest way is {:.1} m{}; it takes {}{}{more}",
            f.far / 1000.0,
            match f.drop > 0.0 {
                true => format!(", its ducts need {:.0} mm under the slab", f.drop),
                false => String::new(),
            },
            takes.collect::<Vec<_>>().join(", "),
            if f.alone {
                "; it stands free in a room"
            } else {
                ""
            }
        );
    }
    if found.iter().all(|f| f.drop <= 0.0) {
        println!(
            "note: how much air is not said, so no duct was looked at: `rule room extract min <m3/h> for <use>`"
        );
    }
    if !write {
        println!("air: not written; --write puts the first of them into the model");
        return ExitCode::SUCCESS;
    }
    let texts = found.first().and_then(|f| f.edit.texts());
    for (file, text) in texts.into_iter().flatten() {
        if !crate::write_out(&file, text.as_bytes()) {
            return ExitCode::from(1);
        }
        println!("air: wrote {file}");
    }
    crate::check(path, true)
}
