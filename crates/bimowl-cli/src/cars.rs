// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl cars`: whether a car gets to each parking bay, and how.

use crate::load;
use bimowl_cars::{Cars, LONG, Row, WIDE, Way};
use bimowl_core::model::Project;
use std::process::ExitCode;

/// `12 bays: 9 straight in, 2 with a change, 1 none: 12`.
fn row(r: &Row) -> String {
    let n = |f: fn(&Way) -> bool| r.bays.iter().filter(|w| f(w)).count();
    let all = r.bays.len();
    let mut out = Vec::new();
    for (k, word) in [
        (n(|w| matches!(w, Way::In(0))), "forwards"),
        (n(|w| matches!(w, Way::In(1))), "backwards"),
        (n(|w| matches!(w, Way::In(2..))), "with more changes"),
        (n(|w| *w == Way::Hard), "only backing up on the way there"),
    ] {
        if k > 0 {
            out.push(format!("{k} {word}"));
        }
    }
    let which = |f: fn(&Way) -> bool| {
        let of = r.bays.iter().enumerate().filter(|(_, w)| f(w));
        of.map(|x| (x.0 + 1).to_string()).collect::<Vec<_>>()
    };
    let hard = which(|w| *w == Way::Hard);
    if let Some(last) = out
        .last_mut()
        .filter(|_| !hard.is_empty() && hard.len() < all)
    {
        last.push_str(&format!(": {}", hard.join(", ")));
    }
    let lost = which(Way::lost);
    if !lost.is_empty() {
        out.push(format!("no car gets into {}", lost.join(", ")));
    }
    format!("{all} bays: {}", out.join(", "))
}

fn json(p: &Project, c: &Cars) -> String {
    let way = |w: &Way| match w {
        Way::In(n) => n.to_string(),
        Way::Hard => "\"backing up\"".to_string(),
        _ => "null".to_string(),
    };
    let one = |r: &Row| {
        let ways: Vec<String> = r.bays.iter().map(way).collect();
        let id = p.elements[r.row].id();
        format!("{{\"row\":\"{id}\",\"changes\":[{}]}}", ways.join(","))
    };
    let rows: Vec<String> = c.rows.iter().map(one).collect();
    format!("{{\"turn\":{},\"rows\":[{}]}}", c.turn, rows.join(",\n"))
}

pub fn run(path: &str, as_json: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let c = bimowl_cars::cars(&p, &m.geometry(&p));
    if as_json {
        println!("{}", json(&p, &c));
        return ExitCode::SUCCESS;
    }
    if c.rows.is_empty() {
        println!("{}: no parking bays\n  hint: bimowl forms cars", p.name);
        return ExitCode::SUCCESS;
    }
    let all: usize = c.rows.iter().map(|r| r.bays.len()).sum();
    let into = |r: &Row| r.bays.iter().filter(|w| !w.lost()).count();
    let got: usize = c.rows.iter().map(into).sum();
    println!(
        "{}: a car gets into {got} of {all} bays; it is {LONG:.0} x {WIDE:.0} mm and turns within {:.0}",
        p.name, c.turn
    );
    for r in &c.ramps {
        if let Some(not) = &r.not {
            println!("  ramp {}: no car takes it, {not}", p.elements[r.ramp].id());
        }
    }
    for r in &c.rows {
        println!("  {}: {}", p.elements[r.row].id(), row(r));
    }
    let hard = |r: &Row| r.bays.iter().any(|w| matches!(w, Way::Hard));
    if c.rows.iter().any(hard) {
        println!(
            "  hint: backing up on the way passes `check`; more room or a column less where it turns spares it (`draw --level … --cars` shows the place)"
        );
    }
    ExitCode::SUCCESS
}
