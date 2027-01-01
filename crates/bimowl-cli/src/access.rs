// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl access`: which rooms one reaches on wheels, and what ends the way to the others.

use crate::load;
use bimowl_access::{Access, Bay, CLEAR, LONG, WIDE, Way, slope, told, wide};
use bimowl_core::model::{Kind, Project};
use std::process::ExitCode;

/// So many places are named for a bar.
const NAMED: usize = 4;

fn json(p: &Project, a: &Access) -> String {
    let places = a.places.iter().map(|x| {
        let free = x.way == Way::Free;
        let why: Vec<String> = match &x.way {
            Way::Free => Vec::new(),
            Way::Barred(all) => all.iter().map(|b| told(p, a, Some(*b)).0).collect(),
            Way::Closed => vec![told(p, a, None).0],
        };
        format!(
            "{{\"place\":{:?},\"use\":{:?},\"reached\":{free},\"why\":{why:?}}}",
            x.name, x.usage
        )
    });
    let places: Vec<String> = places.collect();
    let bays = a.bays.iter().map(|b| {
        let (lift, way) = match b.lift {
            Some((i, m)) => (
                format!("{:?}", p.elements[i].id().to_string()),
                format!("{m:.1}"),
            ),
            None => ("null".into(), "null".into()),
        };
        format!(
            "{{\"row\":{:?},\"bay\":{},\"lift\":{lift},\"metres\":{way}}}",
            p.elements[b.row].id().to_string(),
            b.number
        )
    });
    let bays: Vec<String> = bays.collect();
    format!(
        "{{\"step\":{},\"places\":[{}],\"bays\":[{}]}}",
        a.step,
        places.join(",\n"),
        bays.join(",\n")
    )
}

/// Which bays have room for a chair, row by row, and the way from them to a lift.
fn bays(p: &Project, a: &Access) -> Option<String> {
    let parked = |e: &&bimowl_core::model::Element| e.kind() == Kind::Parking;
    p.elements.iter().find(parked)?;
    let need = wide(p);
    if a.bays.is_empty() {
        return Some(format!(
            "  no bay has room for a chair beside the car: {need:.0} wide\n    hint: parking along … size {need:.0}x5000, near the lift"
        ));
    }
    let mut out = format!(
        "  {} bays have room for a chair beside the car, {need:.0} wide:",
        a.bays.len()
    );
    let mut rows: Vec<usize> = a.bays.iter().map(|b| b.row).collect();
    rows.dedup();
    for row in rows {
        let all: Vec<&Bay> = a.bays.iter().filter(|b| b.row == row).collect();
        let ways = all.iter().filter_map(|b| b.lift);
        let far = ways.clone().map(|l| l.1).fold(0.0, f64::max);
        let near = ways.min_by(|a, b| a.1.total_cmp(&b.1));
        let cut = all.iter().filter(|b| b.lift.is_none()).count();
        let to = near.map_or("no way on wheels to a lift".to_string(), |(i, m)| {
            format!("{m:.1} to {far:.1} m to {}", p.elements[i].id())
        });
        let more = match cut {
            n if n > 0 && near.is_some() => format!(", no way from {n}"),
            _ => String::new(),
        };
        out += &format!(
            "\n    {} in {}: {to}{more}",
            all.len(),
            p.elements[row].id()
        );
    }
    Some(out)
}

pub fn run(path: &str, as_json: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let a = bimowl_access::access(&p, &m.geometry(&p));
    if as_json {
        println!("{}", json(&p, &a));
        return ExitCode::SUCCESS;
    }
    if a.places.is_empty() {
        println!(
            "{}: no rooms\n  hint: space office within A/1 .. C/3",
            p.name
        );
        return ExitCode::SUCCESS;
    }
    let got = a.places.iter().filter(|x| x.way == Way::Free).count();
    println!(
        "{}: on wheels one reaches {got} of {} rooms and homes from {}; a chair of {WIDE:.0} x {LONG:.0} mm, doors {CLEAR:.0} clear, steps to {:.0}, slopes to {:.0} %",
        p.name,
        a.places.len(),
        if a.street { "the street" } else { "outside" },
        a.step,
        slope(&p)
    );
    for (bar, all) in a.bars() {
        let (why, hint) = told(&p, &a, bar);
        let names: Vec<&str> = all.iter().take(NAMED).map(|x| x.name.as_str()).collect();
        let more = if all.len() > NAMED { ", …" } else { "" };
        println!("  not {}: {why}", all.len());
        println!("    {}{more}", names.join(", "));
        println!("    hint: {hint}");
    }
    if let Some(said) = bays(&p, &a) {
        println!("{said}");
    }
    let ask = match bimowl_access::asked(&p).is_some() {
        true => "",
        false => "; `rule room step max 20 [for office]` makes `check` ask for it",
    };
    println!(
        "bimowl's own numbers, no standard's; furniture and room to turn are not looked at here, stairs are no rooms{ask}"
    );
    ExitCode::SUCCESS
}
