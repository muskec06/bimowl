// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl areas`: what is built, level by level and by use (docs/RULES.md, Areas).

use crate::load;
use bimowl_areas::{Level, What, areas};
use bimowl_core::json::Json;
use bimowl_core::model::Project;
use bimowl_homes::homes;
use std::process::ExitCode;

/// m² of each use, the largest first, with how many parts it has. Homes count once however many levels they have.
fn uses(all: &[Level]) -> Vec<(&str, f64, usize)> {
    let mut out: Vec<(&str, f64, usize)> = Vec::new();
    let mut homes = Vec::new();
    for x in all.iter().flat_map(|l| &l.parts) {
        let new = match x.home {
            Some(h) if homes.contains(&h) => 0,
            Some(h) => {
                homes.push(h);
                1
            }
            None => 1,
        };
        match out.iter_mut().find(|u| u.0 == x.usage) {
            Some(u) => {
                u.1 += x.gross;
                u.2 += new;
            }
            None => out.push((&x.usage, x.gross, new)),
        }
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    out
}

/// m² of a level by kind of part, then what nobody names and what is open.
fn row(l: &Level) -> Vec<String> {
    let of = |w: What| -> f64 {
        l.parts
            .iter()
            .filter(|x| x.what == w)
            .map(|x| x.gross)
            .sum()
    };
    let mut v = vec![l.built(), l.open];
    v.extend(
        [
            What::Home,
            What::Room,
            What::Stairs,
            What::Ramp,
            What::Lift,
            What::Shaft,
        ]
        .map(of),
    );
    v.push(l.nameless());
    // the sum of nothing is -0
    v.iter().map(|a| format!("{:.1}", a + 0.0)).collect()
}

const HEADS: [&str; 9] = [
    "built", "open", "homes", "rooms", "stairs", "ramps", "lifts", "shafts", "no name",
];

fn csv(all: &[Level]) -> String {
    let mut out = String::from("level,part,name,use,gross_m2\n");
    for l in all {
        for x in &l.parts {
            let (what, name) = (x.what.word(), &x.name);
            out += &format!("{},{what},{name},{},{:.2}\n", l.name, x.usage, x.gross);
        }
        if l.nameless() != 0.0 {
            out += &format!("{},no name,,,{:.2}\n", l.name, l.nameless());
        }
        if l.open > 0.0 {
            out += &format!("{},open,,,{:.2}\n", l.name, l.open);
        }
    }
    out
}

fn json(all: &[Level]) -> String {
    let q = |s: &str| Json::str(s).to_string();
    let levels = all.iter().map(|l| {
        let parts = l.parts.iter().map(|x| {
            format!(
                "{{\"part\":\"{}\",\"name\":{},\"use\":{},\"gross_m2\":{:.2}}}",
                x.what.word(),
                q(&x.name),
                q(&x.usage),
                x.gross
            )
        });
        format!(
            "{{\"level\":{},\"built_m2\":{:.2},\"open_m2\":{:.2},\"nameless_m2\":{:.2},\"parts\":[{}]}}",
            q(&l.name),
            l.built(),
            l.open,
            l.nameless(),
            parts.collect::<Vec<_>>().join(",")
        )
    });
    format!(
        "{{\"built_m2\":{:.2},\"levels\":[{}]}}",
        all.iter().map(Level::built).sum::<f64>(),
        levels.collect::<Vec<_>>().join(",")
    )
}

/// Levels next to each other with the same figures are one row.
fn table(all: &[Level]) {
    let mut rows: Vec<(String, Vec<String>)> = Vec::new();
    let mut i = 0;
    while i < all.len() {
        let these = row(&all[i]);
        let n = all[i..].iter().take_while(|l| row(l) == these).count();
        let name = match n {
            1 => all[i].name.clone(),
            _ => format!("{}..{} each", all[i].name, all[i + n - 1].name),
        };
        rows.push((name, these));
        i += n;
    }
    // a column of nothing is left out
    let used: Vec<usize> = (0..HEADS.len())
        .filter(|k| *k == 0 || rows.iter().any(|r| r.1[*k] != "0.0"))
        .collect();
    let wide = rows.iter().map(|r| r.0.len()).max().unwrap_or(0).max(8);
    let line = |name: &str, v: Vec<&str>| {
        let cells: String = v.iter().map(|c| format!(" {c:>9}")).collect();
        println!("  {name:<wide$}{cells}");
    };
    line("level", used.iter().map(|k| HEADS[*k]).collect());
    for (name, v) in &rows {
        line(name, used.iter().map(|k| v[*k].as_str()).collect());
    }
}

fn hint(p: &Project, all: &[Level]) {
    let built: f64 = all.iter().map(Level::built).sum();
    let left: Vec<&Level> = all.iter().filter(|l| l.nameless() > 1.0).collect();
    let sum: f64 = left.iter().map(|l| l.nameless()).sum();
    if sum < 0.01 * built {
        return;
    }
    let names: Vec<&str> = left.iter().map(|l| l.name.as_str()).collect();
    println!(
        "  hint: {sum:.1} m2 on {} have no `space` and no `shaft` that names them",
        p.level_ranges(&names)
    );
}

pub fn run(path: &str, as_json: bool, to: Option<&str>) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let all = areas(p, &g, &homes(p, &g));
    if let Some(file) = to {
        if let Err(e) = std::fs::write(file, csv(&all)) {
            eprintln!("bimowl areas: cannot write {file}: {e}");
            return ExitCode::from(1);
        }
        println!("wrote {file}");
        return ExitCode::SUCCESS;
    }
    if as_json {
        println!("{}", json(&all));
        return ExitCode::SUCCESS;
    }
    let (roofed, open) = all
        .iter()
        .fold((0.0, 0.0), |s, l| (s.0 + l.roofed, s.1 + l.open));
    let levels = match all.len() {
        1 => "1 level".to_string(),
        n => format!("{n} levels"),
    };
    println!(
        "areas: {:.1} m2 built on {levels}: {roofed:.1} under a roof, {open:.1} of balconies and terraces",
        roofed + open
    );
    if all.is_empty() {
        return ExitCode::SUCCESS;
    }
    table(&all);
    let by = uses(&all);
    let by: Vec<String> = by
        .iter()
        .map(|(u, a, n)| match n {
            1 => format!("{u} {a:.1}"),
            n => format!("{u} {a:.1} ({n})"),
        })
        .collect();
    if !by.is_empty() {
        println!("  by use: {}", by.join(", "));
    }
    hint(p, &all);
    ExitCode::SUCCESS
}
