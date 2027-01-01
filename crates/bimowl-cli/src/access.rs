// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl access`: which rooms one reaches on wheels, and what ends the way to the others.

use crate::load;
use bimowl_access::{Access, CLEAR, LONG, WIDE, Way, slope, told};
use bimowl_core::model::Project;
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
    format!(
        "{{\"step\":{},\"places\":[{}]}}",
        a.step,
        places.join(",\n")
    )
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
    println!(
        "bimowl's own numbers, no standard's; furniture and room to turn are not looked at. `rule room step max 20 [for office]` makes `check` ask for it"
    );
    ExitCode::SUCCESS
}
