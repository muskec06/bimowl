// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl light`: how bright the lights of a room make it.

use crate::load;
use bimowl_core::model::{ElementData, Project};
use bimowl_light::{KEPT, Room, TABLE, USUAL};
use std::process::ExitCode;

/// So many rooms of a level are told one by one.
const SHOWN: usize = 12;

/// What the numbers rest on.
const NOTE: &str = "note: the mean at the height of a table, by light that goes from surface to surface; no daylight, furniture, floor lamps or glare; what a room needs is for you to say (--lux)";

fn usage(p: &Project, r: &Room) -> String {
    match &p.elements[r.room].data {
        ElementData::Space(s) => s.usage.clone(),
        _ => String::new(),
    }
}

/// `house.living (living, 32.4 m2, 2640 high): 3 lights, 4500 lm, 78 lx`
fn line(p: &Project, r: &Room, wanted: Option<f64>) -> String {
    let lights = match r.lights {
        1 => "1 light".to_string(),
        n => format!("{n} lights"),
    };
    let lit = match (r.line > 0.0, r.up > 0.0) {
        (false, _) => String::new(),
        (_, true) => format!(" and {:.1} m of lit border", r.line),
        _ => " and a lit border (not counted, `type lamp cove` says what a metre gives)".into(),
    };
    let watts = r.watts.map_or(String::new(), |w| {
        format!(", {w:.0} W ({:.1} per m2)", w / r.shape.area)
    });
    let takes = wanted.map_or(String::new(), |lux| {
        let more = r.lacks(lux);
        match more > 0.0 {
            true => format!("; {lux} lx take {more:.0} lm more"),
            false => format!("; {lux} lx are there"),
        }
    });
    format!(
        "{} ({}, {:.1} m2, {:.0} high): {lights}{lit}, {:.0} lm{watts}, {:.0} lx{takes}",
        p.elements[r.room].name,
        usage(p, r),
        r.shape.area,
        r.shape.over + TABLE,
        r.lumens + r.up,
        r.lux()
    )
}

fn json(p: &Project, rooms: &[Room]) -> String {
    let one = |r: &Room| {
        let [c, w, f] = r.shape.back;
        format!(
            "{{\"room\":\"{}\",\"area\":{:.3},\"over\":{:.0},\"back\":[{c:.3},{w:.3},{f:.3}],\"used\":[{:.4},{:.4}],\"lights\":{},\"line\":{:.3},\"lumens\":[{:.0},{:.0}],\"watts\":{},\"lux\":{:.1}}}",
            p.elements[r.room].id(),
            r.shape.area,
            r.shape.over,
            r.shape.used,
            r.shape.used_up,
            r.lights,
            r.line,
            r.lumens,
            r.up,
            r.watts.map_or("null".into(), |w| format!("{w:.1}")),
            r.lux()
        )
    };
    let all: Vec<String> = rooms.iter().map(one).collect();
    format!("{{\"rooms\":[{}],\"kept\":{KEPT}}}", all.join(",\n"))
}

pub fn run(path: &str, wanted: Option<&str>, as_json: bool) -> ExitCode {
    let wanted = match wanted.map(str::parse::<f64>) {
        None => None,
        Some(Ok(n)) if (1.0..=10_000.0).contains(&n) => Some(n),
        Some(_) => {
            eprintln!("bimowl light: --lux takes a number from 1 to 10000\n  hint: --lux 300");
            return ExitCode::from(2);
        }
    };
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let rooms = bimowl_light::rooms(&p, &g);
    if as_json {
        println!("{}", json(&p, &rooms));
        return ExitCode::SUCCESS;
    }
    if rooms.is_empty() {
        println!(
            "light: no room with a light in it\n  hint: a room of a home or an office has one in its middle by itself; else `points hall: light centre`"
        );
        return ExitCode::SUCCESS;
    }
    let lights: u32 = rooms.iter().map(|r| r.lights).sum();
    let guess = match rooms.iter().map(|r| r.plain).sum::<u32>() {
        0 => String::new(),
        n => format!(
            ", {n} of them with {USUAL:.0} lm as a guess (`type lamp light lumens … watts …` says it)"
        ),
    };
    println!(
        "{}: {} rooms, {lights} lights{guess}; after some years {:.0} % of it is left",
        p.name,
        rooms.len(),
        KEPT * 100.0
    );
    for l in &p.levels {
        let here: Vec<&Room> = (rooms.iter())
            .filter(|r| p.elements[r.room].level == l.name)
            .collect();
        if here.is_empty() {
            continue;
        }
        println!("{}", l.name);
        for r in here.iter().take(SHOWN) {
            println!("  {}", line(&p, r, wanted));
        }
        if here.len() > SHOWN {
            let rest = &here[SHOWN..];
            let least = rest.iter().map(|r| r.lux()).fold(f64::MAX, f64::min);
            println!("  and {} more, {least:.0} lx or more", rest.len());
        }
    }
    println!("{NOTE}");
    ExitCode::SUCCESS
}
