// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `ways --people`: persons of each level by the exit they take.

use crate::load;
use bimowl_lint::flow::{Floor, Out, faults, floors};
use std::process::ExitCode;

/// Writes what `python escape.py escape.json` walks with JuPedSim.
pub fn hand_over(path: &str, folder: &str) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    if p.people.is_empty() {
        return nobody();
    }
    let g = loaded.geometry(p);
    let (text, n) = bimowl_escape::levels(p, &g);
    let to = std::path::Path::new(folder);
    let wrote = std::fs::create_dir_all(to)
        .and_then(|()| std::fs::write(to.join("escape.json"), text))
        .and_then(|()| std::fs::write(to.join("escape.py"), bimowl_escape::SCRIPT));
    if let Err(e) = wrote {
        eprintln!("bimowl ways: cannot write to {folder}: {e}");
        return ExitCode::from(1);
    }
    println!(
        "wrote {folder}/escape.json: {n} levels, and escape.py\n  hint: pip install jupedsim, then python {folder}/escape.py {folder}/escape.json"
    );
    ExitCode::SUCCESS
}

fn nobody() -> ExitCode {
    eprintln!(
        "bimowl ways: no line says how many people there are\n  hint: people 10 m2 for office, people 2 for bedroom"
    );
    ExitCode::from(1)
}

pub fn run(path: &str, json: bool) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    if p.people.is_empty() {
        return nobody();
    }
    let g = loaded.geometry(p);
    let all = floors(p, &g);
    let name = |o: &Out| p.elements[o.element].name.clone();
    if json {
        let one = |f: &Floor| {
            let outs = f.outs.iter().enumerate().map(|(k, o)| {
                format!(
                    "{{\"exit\":\"{}\",\"width\":{},\"takes\":{:.1},\"carries\":{},\"others_without\":{}}}",
                    p.elements[o.element].id(),
                    o.width,
                    o.takes,
                    o.carries.map_or("null".into(), |c| format!("{c:.1}")),
                    f.without.get(k).map_or("null".into(), |c| format!("{c:.1}"))
                )
            });
            let outs: Vec<String> = outs.collect();
            let apart = f
                .apart
                .map_or("null".into(), |(a, b)| format!("[{a:.0},{b:.0}]"));
            let faults: Vec<String> = faults(p, f)
                .iter()
                .map(|x| format!("\"{}\"", x.0.replace('"', "'")))
                .collect();
            format!(
                "{{\"level\":\"{}\",\"persons\":{:.1},\"lost\":{:.1},\"exits\":[{}],\"apart\":{apart},\"faults\":[{}]}}",
                f.level,
                f.persons,
                f.lost,
                outs.join(","),
                faults.join(",")
            )
        };
        let rows: Vec<String> = all.iter().map(one).collect();
        println!("[{}]", rows.join(","));
        return ExitCode::SUCCESS;
    }
    let mut lines: Vec<(&str, &str, String)> = Vec::new();
    for f in all.iter().filter(|f| f.persons > 0.0) {
        let one = |(k, o): (usize, &Out)| {
            let carries = o.carries.map_or(String::new(), |c| format!(" of {c:.0}"));
            let without = f.without.get(k);
            let without =
                without.map_or(String::new(), |c| format!(" (lost: another takes {c:.0})"));
            format!(
                "{} {:.0} mm takes {:.0}{carries}{without}",
                name(o),
                o.width,
                o.takes
            )
        };
        let outs: Vec<String> = f.outs.iter().enumerate().map(one).collect();
        let n = f.outs.len();
        let what = if f.ground { "door" } else { "stair" };
        let plural = if n == 1 { "" } else { "s" };
        let mut text = format!("{:.0} persons, {n} {what}{plural}", f.persons);
        if !outs.is_empty() {
            text += &format!(": {}", outs.join(", "));
        }
        if let Some((far, wide)) = f.apart {
            text += &format!("; {:.1} m apart, diagonal {:.1} m", far / 1e3, wide / 1e3);
        }
        if let Some((far, _, room)) = f.dead {
            let room = &p.elements[room].name;
            text += &format!("; dead end {:.1} m in {room}", far / 1e3);
        }
        if f.lost > 0.0 {
            text += &format!("; no way out for {:.0}", f.lost);
        }
        for (msg, _) in faults(p, f) {
            text += &format!("\n  {msg}");
        }
        match lines.last_mut() {
            Some((_, last, t)) if *t == text => *last = &f.level,
            _ => lines.push((&f.level, &f.level, text)),
        }
    }
    for (a, b, t) in lines {
        match a == b {
            true => println!("{a}: {t}"),
            false => println!("{a}..{b}: {t}"),
        }
    }
    let mut uses: Vec<&String> = all.iter().flat_map(|f| &f.uncounted).collect();
    uses.sort();
    uses.dedup();
    if !uses.is_empty() {
        let uses: Vec<&str> = uses.iter().map(|u| u.as_str()).collect();
        println!("not counted: {}", uses.join(", "));
    }
    println!(
        "spread over their rooms, each to the nearest exit; widths of door types and stairs; no smoke; protected stairs: `rule exit protected` (docs/LANGUAGE.md)"
    );
    ExitCode::SUCCESS
}
