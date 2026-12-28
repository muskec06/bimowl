// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl heat`: U-values of the envelope with their areas (docs/LANGUAGE.md, Heat).

use crate::load;
use bimowl_core::model::Project;
use bimowl_heat::{Envelope, From, envelope, limit};
use std::process::ExitCode;

fn json(p: &Project, e: &Envelope) -> String {
    let lines = e.lines.iter().map(|l| {
        let (u, from) = match &l.u {
            Ok((u, from)) => (
                format!("{u:.3}"),
                match from {
                    From::Own => "type",
                    From::Layers => "layers",
                    From::Usual => "usual",
                }
                .to_string(),
            ),
            Err(word) => ("null".to_string(), format!("unknown: {word}")),
        };
        format!(
            "{{\"part\":\"{}\",\"type\":\"{}\",\"u\":{u},\"from\":\"{from}\",\"area\":{:.2},\"loss\":{:.2},\"max\":{}}}",
            l.part.name(),
            l.type_name,
            l.area,
            l.loss(),
            limit(p, l).map_or("null".into(), |m| m.to_string())
        )
    });
    let (area, loss) = e.sums();
    format!(
        "{{\"lines\":[{}],\"area\":{area:.2},\"loss\":{loss:.2},\"mean\":{}}}",
        lines.collect::<Vec<_>>().join(","),
        e.mean().map_or("null".into(), |m| format!("{m:.3}"))
    )
}

pub fn run(path: &str, as_json: bool) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let e = envelope(p, &g);
    if as_json {
        println!("{}", json(p, &e));
        return ExitCode::SUCCESS;
    }
    let Some(mean) = e.mean() else {
        eprintln!(
            "bimowl heat: no wall, floor or roof between a room and outside\n  hint: write the rooms: space living within A/1 .. B/2"
        );
        return ExitCode::FAILURE;
    };
    let (area, loss) = e.sums();
    println!(
        "{}: what the envelope lets through, a first estimate (no certificate)",
        p.name
    );
    println!(
        "  {:<19}{:<12}{:>8}{:>10}{:>9}{:>7}",
        "", "type", "U W/m2K", "m2", "W/K", "share"
    );
    for l in &e.lines {
        let (u, note) = match &l.u {
            Ok((u, From::Usual)) => (format!("{u:.2}"), "  usual, not known"),
            Ok((u, _)) => (format!("{u:.2}"), ""),
            Err(_) => ("?".into(), "  not in the sum"),
        };
        let max = match (limit(p, l), &l.u) {
            (Some(m), Ok((u, _))) if *u > m + 0.005 => format!("  over {m}"),
            (Some(m), _) => format!("  max {m}"),
            _ => String::new(),
        };
        let share = format!("{:.0} %", 100.0 * l.loss() / loss.max(1e-9));
        println!(
            "  {:<19}{:<12}{u:>8}{:>10.1}{:>9.1}{share:>7}{max}{note}",
            l.part.name(),
            l.type_name,
            l.area,
            l.loss()
        );
    }
    println!(
        "  {:<19}{:<12}{mean:>8.2}{area:>10.1}{loss:>9.1}",
        "all", ""
    );
    let counted = bimowl_heat::counted(p, &e);
    if !counted.is_empty() {
        println!("  counted in W/mK: {}", counted.join(", "));
    }
    let mut unknown: Vec<&str> = (e.lines.iter())
        .filter_map(|l| l.u.as_ref().err().map(String::as_str))
        .collect();
    unknown.sort_unstable();
    unknown.dedup();
    for w in unknown {
        println!(
            "note: nobody knows what {w} conducts\n  hint: conducts {w} 0.04 (W/mK), or `u` on the type"
        );
    }
    if let Some(l) = (e.lines.iter()).find(|l| matches!(l.u, Ok((_, From::Usual)))) {
        println!(
            "note: {} {} has no U-value of its own\n  hint: `u 1.1` on its type, as its maker says",
            l.part.name(),
            l.type_name
        );
    }
    if p.heat.is_empty() {
        println!(
            "note: no limits\n  hint: `rules tr` and the zone of the place, site climate 3; or rule heat wall max 0.4"
        );
    }
    if !e.cold.is_empty() {
        println!("note: not heated and left out: {}", e.cold.join(", "));
    }
    if e.open > 1.0 {
        println!(
            "note: {:.0} m2 of rooms have no slab over or under them",
            e.open
        );
    }
    ExitCode::SUCCESS
}
