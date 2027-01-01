// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl light --day`: how much of the light outside comes to the rooms.

use crate::{light, load};
use bimowl_core::model::{ElementData, Point2, Project};
use bimowl_day::{Day, LIT};
use std::process::ExitCode;

/// So many rooms of a level are told one by one.
const SHOWN: usize = 12;

const NOTE: &str = "note: percent of the light outside under an overcast sky, straight from it to the height of a table; glass lets 70 % through (bimowl's own number). No light thrown back, trees, curtains or furniture; what a room needs is for you to say";

fn usage(p: &Project, i: usize) -> &str {
    match &p.elements[i].data {
        ElementData::Space(s) => &s.usage,
        _ => "",
    }
}

fn line(p: &Project, d: &Day) -> String {
    format!(
        "{} ({}): half of it has {:.1} % or more, the darkest place {:.1}; {:.0} of 100 places have {LIT:.0} %; {:.1} m2 of openings",
        p.elements[d.room].name,
        usage(p, d.room),
        d.median(),
        d.least(),
        100.0 * d.over(LIT),
        d.glass
    )
}

fn json(p: &Project, all: &[Day]) -> String {
    let one = |d: &Day| {
        let at = |x: &(Point2, f64)| format!("[{:.0},{:.0},{:.2}]", x.0.x, x.0.y, x.1);
        let at: Vec<String> = d.points.iter().map(at).collect();
        format!(
            "{{\"room\":\"{}\",\"least\":{:.2},\"median\":{:.2},\"lit\":{:.3},\"openings\":{:.2},\"step\":{:.0},\"points\":[{}]}}",
            p.elements[d.room].id(),
            d.least(),
            d.median(),
            d.over(LIT),
            d.glass,
            d.step,
            at.join(",")
        )
    };
    let all: Vec<String> = all.iter().map(one).collect();
    format!("{{\"rooms\":[{}]}}", all.join(",\n"))
}

pub fn run(path: &str, room: Option<&str>, as_json: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let all = bimowl_day::days(&p, &g, |i| room.is_none_or(|r| light::called(&p, i, r)));
    if as_json {
        println!("{}", json(&p, &all));
        return ExitCode::SUCCESS;
    }
    if all.is_empty() {
        let which = room.map_or("no room".into(), |r| format!("no room {r}"));
        println!(
            "light: {which} with a window to the open air\n  hint: `bimowl light {path} --day` lists those that have one"
        );
        return ExitCode::from(u8::from(room.is_some()));
    }
    println!("{}: daylight", p.name);
    for l in &p.levels {
        let here = |d: &&Day| p.elements[d.room].level == l.name;
        let mut here: Vec<&Day> = all.iter().filter(here).collect();
        if here.is_empty() {
            continue;
        }
        println!("{}", l.name);
        // the darkest come first where not all are told
        let n = here.len();
        if n > SHOWN {
            here.sort_by(|a, b| a.median().total_cmp(&b.median()));
        }
        for d in here.iter().take(SHOWN) {
            println!("  {}", line(&p, d));
            if room.is_some() && all.len() == 1 {
                let corner = light::corner(&p, &g, d.room);
                for row in light::map(&d.points, d.step, corner, 1) {
                    println!("  {row}");
                }
            }
        }
        if n > SHOWN {
            println!("  and {} more, all brighter", n - SHOWN);
        }
    }
    println!("{NOTE}");
    ExitCode::SUCCESS
}
