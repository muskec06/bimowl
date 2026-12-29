// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl air`: how the rooms a rule speaks of get their air.

use crate::load;
use bimowl_air::Room;
use bimowl_core::model::{ElementData, Project};
use std::process::ExitCode;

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

fn json(p: &Project, rooms: &[Room]) -> String {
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
    format!("{{\"rooms\":[{}]}}", all.join(",\n"))
}

pub fn run(path: &str, as_json: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let rooms = bimowl_air::rooms(&p, &g);
    if as_json {
        println!("{}", json(&p, &rooms));
        return ExitCode::SUCCESS;
    }
    if rooms.is_empty() {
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
    println!(
        "{}: {} rooms, {stale} without air{more}",
        p.name,
        rooms.len()
    );
    // levels are often alike: the same lines once
    let mut told: Vec<(Vec<&str>, Vec<String>)> = Vec::new();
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
        if lines.is_empty() {
            continue;
        }
        match told.iter_mut().find(|t| t.1 == lines) {
            Some(t) => t.0.push(&l.name),
            None => told.push((vec![&l.name], lines)),
        }
    }
    for (levels, lines) in &told {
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
    }
    println!(
        "note: a window is one to the open air, a door too; ways of ducts and what drives the air are not looked at"
    );
    ExitCode::SUCCESS
}
