// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl light --day`: how much of the light outside comes to the rooms.

use crate::{light, load};
use bimowl_core::model::{ElementData, Point2, Project};
use bimowl_day::{Day, LIT};
use bimowl_homes::sun::Sun;
use std::process::ExitCode;

/// So many rooms of a level are told one by one.
const SHOWN: usize = 12;

const NOTE: &str = "note: percent of the light outside at the height of a table, under an overcast sky; glass lets 70 % through, ground gives back 20 %, houses 12 (bimowl's own numbers). No trees, curtains or furniture; what a room needs is for you to say";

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

const SUN_NOTE: &str = "note: a clear sky, by geometry: what stands, neighbours included, is in the way; no trees, no railings. Of a room the middle of each metre of its glass, 1.2 m up; of paving and pools the hours half of them have";

/// `12-21,03-21` in the order written.
fn dates(text: &str) -> Option<Vec<(u32, u32)>> {
    let one = |t: &str| {
        let (m, d) = t.split_once('-')?;
        let (m, d) = (m.parse().ok()?, d.parse().ok()?);
        ((1..=12).contains(&m) && (1..=31).contains(&d)).then_some((m, d))
    };
    text.split(',').map(|t| one(t.trim())).collect()
}

/// `bimowl light --sun`: hours of sun of each room, of paving and of pools.
pub fn sun(path: &str, room: Option<&str>, on: Option<&str>, as_json: bool) -> ExitCode {
    let Some(days) = on.map_or(Some(bimowl_homes::sun::DAYS.to_vec()), dates) else {
        eprintln!("bimowl light: --on takes days as month-day\n  hint: --on 03-21,06-21");
        return ExitCode::from(2);
    };
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let wanted = |i| room.is_none_or(|r| light::called(&p, i, r));
    let Some(all) = bimowl_day::sun::rooms(&p, &g, &days, wanted) else {
        println!(
            "light: the model does not say where it stands\n  hint: site latitude 41.0 longitude 29.0 zone 3"
        );
        return ExitCode::from(1);
    };
    let grounds = match room {
        None => bimowl_day::sun::grounds(&p, &g, &days).unwrap_or_default(),
        Some(_) => Vec::new(),
    };
    let called: Vec<String> = days
        .iter()
        .map(|d| format!("{:02}-{:02}", d.0, d.1))
        .collect();
    if as_json {
        let hours = |v: Vec<f64>| {
            let v = called.iter().zip(v).map(|(d, h)| format!("\"{d}\":{h:.2}"));
            v.collect::<Vec<_>>().join(",")
        };
        let rooms = all.iter().map(|(i, s)| {
            let h = hours(s.iter().map(|x| x.hours).collect());
            format!("{{\"room\":\"{}\",{h}}}", p.elements[*i].id())
        });
        let rooms: Vec<String> = rooms.collect();
        let open = grounds.iter().map(|x| {
            let h = hours(x.days.iter().map(|d| d.0).collect());
            format!("{{\"name\":\"{}\",{h}}}", x.name)
        });
        let open: Vec<String> = open.collect();
        println!(
            "{{\"rooms\":[{}],\n\"open\":[{}]}}",
            rooms.join(",\n"),
            open.join(",\n")
        );
        return ExitCode::SUCCESS;
    }
    if all.is_empty() && room.is_some() {
        println!(
            "light: no room {} with a window to the open air\n  hint: `bimowl light {path} --sun` lists those that have one",
            room.unwrap_or_default()
        );
        return ExitCode::from(1);
    }
    println!("{}: hours of sun on {}", p.name, called.join(", "));
    let hours = |v: &[f64]| {
        let v: Vec<String> = v.iter().map(|h| format!("{h:.1}")).collect();
        v.join(", ")
    };
    for l in &p.levels {
        let here = |x: &&(usize, Vec<Sun>)| p.elements[x.0].level == l.name;
        let mut here: Vec<_> = all.iter().filter(here).collect();
        if here.is_empty() {
            continue;
        }
        println!("{}", l.name);
        let n = here.len();
        let sum = |x: &(usize, Vec<Sun>)| x.1.iter().map(|s| s.hours).sum::<f64>();
        if n > SHOWN {
            here.sort_by(|a, b| sum(a).total_cmp(&sum(b)));
        }
        for (i, s) in here.into_iter().take(SHOWN) {
            let h: Vec<f64> = s.iter().map(|x| x.hours).collect();
            println!(
                "  {} ({}): {}",
                p.elements[*i].name,
                usage(&p, *i),
                hours(&h)
            );
            if room.is_some() {
                s.iter()
                    .zip(&called)
                    .for_each(|(s, d)| println!("    {d}: {}", told(s)));
            }
        }
        if n > SHOWN {
            println!("  and {} more with more sun", n - SHOWN);
        }
    }
    for x in &grounds {
        let h: Vec<f64> = x.days.iter().map(|d| d.0).collect();
        println!("{}: {}", x.name, hours(&h));
    }
    println!("{SUN_NOTE}");
    ExitCode::SUCCESS
}

/// When the sun shines in on one day, and what keeps it out longest.
fn told(s: &Sun) -> String {
    let at = |m: u32| format!("{:02}:{:02}", m / 60, m % 60);
    let when: Vec<String> = s
        .when
        .iter()
        .map(|w| format!("{} to {}", at(w.0), at(w.1)))
        .collect();
    let when = if when.is_empty() {
        "none".to_string()
    } else {
        when.join(", ")
    };
    let lost = match &s.by {
        Some(by) => format!(", mostly {by} in the way"),
        None => String::new(),
    };
    format!(
        "{when}; its windows face the sun for {:.1} h{lost}",
        s.faces
    )
}
